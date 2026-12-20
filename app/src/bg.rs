//! Lightweight background bridges for debounce, writer events, and schedule ticks.

use ezeyes::startup::{FOCUS_MIN_INTERVAL, should_emit_focus};
use ezeyes::ui::{DEBOUNCE, Msg, local_secs_at};
use ezeyes::worker::{self, WriterEvent};
use ezeyes_core::{Clock, Engine};
use iced::Executor;
use iced::futures::channel::mpsc as async_mpsc;
use iced::futures::executor::{self, ThreadPool, ThreadPoolBuilder};
use iced::futures::{Stream, stream};
use std::future::Future;
use std::hash::{Hash, Hasher};
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::task::Poll;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Shared receiver for the Iced message bridge subscription.
/// Never `.take()`n, so restarting the subscription never drops future messages.
#[derive(Clone)]
pub struct MsgBridge(pub Arc<Mutex<async_mpsc::Receiver<Msg>>>);

impl MsgBridge {
    /// Returns a stream polling the shared receiver without consuming it.
    pub fn stream(&self) -> impl Stream<Item = Msg> + use<> {
        let rx = Arc::clone(&self.0);
        stream::unfold(rx, |rx| async move {
            let msg = iced::futures::future::poll_fn(|cx| {
                let Ok(mut guard) = rx.lock() else {
                    return Poll::Ready(None);
                };
                Pin::new(&mut *guard).as_mut().poll_next(cx)
            })
            .await?;
            Some((msg, rx))
        })
    }
}

impl Hash for MsgBridge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        0_u8.hash(state);
    }
}

/// Stack size for lightweight background and executor threads (128 KiB).
pub const BG_STACK_SIZE: usize = 128 * 1024;
/// Stack size for minimal condvar/channel bridge threads (64 KiB).
const TINY_STACK_SIZE: usize = 64 * 1024;
/// Interval between automatic schedule checks while idle.
const SCHEDULE_INTERVAL: Duration = Duration::from_secs(30);

/// Installs a chained panic hook that signals priority gamma restoration.
pub fn install_panic_hook(writer: worker::WriterHandle) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        writer.trigger_panic_shutdown();
        eprintln!("ezeyes panic (gamma restore signaled): {info}");
        prev(info);
    }));
}

/// Single-thread Iced executor replacing the default per-CPU thread pool.
pub struct SmallExecutor(ThreadPool);

impl Executor for SmallExecutor {
    fn new() -> Result<Self, io::Error> {
        ThreadPoolBuilder::new()
            .pool_size(1)
            .stack_size(BG_STACK_SIZE)
            .create()
            .map(Self)
    }

    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        self.0.spawn_ok(future);
    }

    fn block_on<T>(&self, future: impl Future<Output = T>) -> T {
        executor::block_on(future)
    }
}

/// Wall-clock time source backed by `SystemTime`.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
    }
}

/// Returns current local seconds of day using the OS local UTC offset.
#[must_use]
pub fn current_local_secs() -> u32 {
    local_secs_at(&SystemClock, ezeyes_platform::local_utc_offset_secs)
}

#[derive(Default)]
struct DebounceInner {
    armed: bool,
    stop: bool,
}

/// Zero-idle-wakeup condvar debouncer for slider previews.
pub struct Debouncer {
    inner: Mutex<DebounceInner>,
    wake: Condvar,
}

impl Debouncer {
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(DebounceInner::default()),
            wake: Condvar::new(),
        })
    }

    pub fn arm(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.armed = true;
        }
        self.wake.notify_one();
    }

    pub fn cancel(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.armed = false;
        }
        self.wake.notify_one();
    }

    pub fn stop(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.armed = false;
            g.stop = true;
        }
        self.wake.notify_one();
    }
}

/// Forwards confirmed writer events into the Iced message channel.
pub fn spawn_writer_bridge(evt_rx: mpsc::Receiver<WriterEvent>, mut tx: async_mpsc::Sender<Msg>) {
    let _ = thread::Builder::new()
        .name("ezeyes-bridge".into())
        .stack_size(TINY_STACK_SIZE)
        .spawn(move || {
            while let Ok(evt) = evt_rx.recv() {
                let msg = match evt {
                    WriterEvent::Applied {
                        tone,
                        generation,
                        limited,
                    } => Msg::WriterApplied {
                        tone,
                        generation,
                        limited,
                    },
                    WriterEvent::Restored => Msg::WriterRestored,
                    WriterEvent::Failed { message } => Msg::WriterFailed { message },
                };
                if tx.try_send(msg).is_err() {
                    break;
                }
            }
        });
}

/// Runs both slider debounce and periodic schedule checks on a single condvar thread.
/// Wakes only on arm/cancel/stop or the next deadline (zero idle CPU).
pub fn spawn_timer(debouncer: Arc<Debouncer>, mut tx: async_mpsc::Sender<Msg>) {
    let _ = thread::Builder::new()
        .name("ezeyes-timer".into())
        .stack_size(TINY_STACK_SIZE)
        .spawn(move || {
            loop {
                let Ok(mut guard) = debouncer.inner.lock() else {
                    break;
                };
                if guard.stop {
                    break;
                }
                let (wait_dur, was_debounce) = if guard.armed {
                    guard.armed = false;
                    (DEBOUNCE, true)
                } else {
                    (SCHEDULE_INTERVAL, false)
                };
                let Ok((g, timeout)) = debouncer.wake.wait_timeout(guard, wait_dur) else {
                    return;
                };
                if g.stop {
                    break;
                }
                if !timeout.timed_out() || g.armed {
                    continue;
                }
                drop(g);
                let msg = if was_debounce {
                    Msg::DebounceFired
                } else {
                    Msg::ScheduleTick {
                        local_secs: current_local_secs(),
                    }
                };
                if tx.try_send(msg).is_err() {
                    break;
                }
            }
        });
}

/// Waits on the OS focus event (zero idle CPU) and emits `Msg::TrayOpenSettings`,
/// rate-limited by [`FOCUS_MIN_INTERVAL`].
pub fn spawn_focus_listener(stop: Arc<AtomicBool>, mut tx: async_mpsc::Sender<Msg>) {
    let Some(event) = ezeyes_platform::FocusEvent::create() else {
        return;
    };
    let _ = thread::Builder::new()
        .name("ezeyes-focus".into())
        .stack_size(TINY_STACK_SIZE)
        .spawn(move || {
            let origin = Instant::now();
            let mut last_emit: Option<Duration> = None;
            while !stop.load(Ordering::Acquire) {
                if !event.wait() || stop.load(Ordering::Acquire) {
                    break;
                }
                let now = origin.elapsed();
                if !should_emit_focus(last_emit, now, FOCUS_MIN_INTERVAL) {
                    continue;
                }
                last_emit = Some(now);
                if tx.try_send(Msg::TrayOpenSettings).is_err() {
                    break;
                }
            }
        });
}

#[cfg(target_os = "windows")]
pub fn spawn_writer(
    rx: worker::WriterRx,
    evt_tx: mpsc::SyncSender<WriterEvent>,
) -> Option<JoinHandle<()>> {
    let backend = ezeyes_platform::WindowsGamma::new();
    let engine = Engine::new(backend, SystemClock, 256).ok()?;
    thread::Builder::new()
        .name("ezeyes-writer".into())
        .stack_size(BG_STACK_SIZE)
        .spawn(move || worker::run(engine, rx, evt_tx))
        .ok()
}

#[cfg(not(target_os = "windows"))]
pub fn spawn_writer(
    rx: worker::WriterRx,
    evt_tx: mpsc::SyncSender<WriterEvent>,
) -> Option<JoinHandle<()>> {
    struct Unsupported;
    impl ezeyes_core::Gamma for Unsupported {
        fn displays(&mut self) -> Result<Vec<u32>, ezeyes_core::Error> {
            Err(ezeyes_core::Error::Unsupported)
        }
        fn apply(&mut self, _id: u32, _ramp: &ezeyes_core::Ramp) -> Result<(), ezeyes_core::Error> {
            Err(ezeyes_core::Error::Unsupported)
        }
        fn restore(&mut self, _id: u32) -> Result<(), ezeyes_core::Error> {
            Err(ezeyes_core::Error::Unsupported)
        }
    }
    let engine = Engine::new(Unsupported, SystemClock, 256).ok()?;
    Some(thread::spawn(move || worker::run(engine, rx, evt_tx)))
}
