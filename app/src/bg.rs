//! Lightweight background bridges for debounce, writer events, and schedule ticks.

use ezeyes::ui::{DEBOUNCE, Msg, local_secs_at};
use ezeyes::worker::WriterEvent;
use ezeyes_core::Clock;
use iced::futures::channel::mpsc as async_mpsc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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
    let _ = thread::spawn(move || {
        while let Ok(evt) = evt_rx.recv() {
            let msg = match evt {
                WriterEvent::Applied { tone, generation } => {
                    Msg::WriterApplied { tone, generation }
                }
                WriterEvent::Restored => Msg::WriterRestored,
                WriterEvent::Failed { message } => Msg::WriterFailed { message },
            };
            if tx.try_send(msg).is_err() {
                break;
            }
        }
    });
}

/// Parks until armed, waits [`DEBOUNCE`], then fires `Msg::DebounceFired`.
pub fn spawn_debouncer(debouncer: Arc<Debouncer>, mut tx: async_mpsc::Sender<Msg>) {
    let _ = thread::spawn(move || {
        loop {
            let Ok(mut guard) = debouncer.inner.lock() else {
                break;
            };
            while !guard.armed && !guard.stop {
                guard = match debouncer.wake.wait(guard) {
                    Ok(g) => g,
                    Err(_) => return,
                };
            }
            if guard.stop {
                break;
            }
            guard.armed = false;
            let Ok((g, timeout)) = debouncer.wake.wait_timeout(guard, DEBOUNCE) else {
                return;
            };
            if g.stop {
                break;
            }
            if timeout.timed_out() && !g.armed {
                drop(g);
                if tx.try_send(Msg::DebounceFired).is_err() {
                    break;
                }
            }
        }
    });
}

/// Emits `Msg::ScheduleTick` every 30 seconds until `stop` is set.
pub fn spawn_schedule_ticker(stop: Arc<AtomicBool>, mut tx: async_mpsc::Sender<Msg>) {
    let _ = thread::spawn(move || {
        while !stop.load(Ordering::Acquire) {
            thread::sleep(Duration::from_secs(30));
            if stop.load(Ordering::Acquire) {
                break;
            }
            let local_secs = current_local_secs();
            if tx.try_send(Msg::ScheduleTick { local_secs }).is_err() {
                break;
            }
        }
    });
}
