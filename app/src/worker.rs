//! Single-writer gamma worker with capacity-1 replaceable preview slot,
//! bounded reliable command channel, and priority shutdown signaling.

use ezeyes_core::{ApplyOutcome, Clock, Engine, EngineError, Gamma, Tone};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Condvar, Mutex};

/// Capacity of the reliable command queue (committed applies, restore, shutdown).
pub const CMD_CAPACITY: usize = 16;

/// Reliable commands sent to the single gamma writer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WriterCmd {
    Apply { generation: u64, tone: Tone },
    Restore,
    Shutdown,
}

/// Confirmed events emitted by the single gamma writer.
#[derive(Debug, Clone, PartialEq)]
pub enum WriterEvent {
    Applied { tone: Tone, generation: u64 },
    Restored,
    Failed { message: String },
}

#[derive(Default)]
struct SlotInner {
    pending: Option<(u64, Tone)>,
    dirty: bool,
}

#[derive(Default)]
struct PreviewSlot {
    inner: Mutex<SlotInner>,
    wake: Condvar,
}

impl PreviewSlot {
    fn replace(&self, generation: u64, tone: Tone) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.pending = Some((generation, tone));
            guard.dirty = true;
        }
        self.wake.notify_one();
    }

    fn take(&self) -> Option<(u64, Tone)> {
        self.inner
            .lock()
            .ok()
            .and_then(|mut guard| guard.pending.take())
    }

    fn mark_dirty_and_notify(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.dirty = true;
        }
        self.wake.notify_one();
    }

    fn notify_lock_free(&self) {
        self.wake.notify_one();
    }

    fn wait_for_work(&self, shutdown: &AtomicBool) -> bool {
        if shutdown.load(Ordering::Acquire) {
            return false;
        }
        let Ok(mut guard) = self.inner.lock() else {
            return false;
        };
        while !guard.dirty && guard.pending.is_none() && !shutdown.load(Ordering::Acquire) {
            guard = match self.wake.wait(guard) {
                Ok(g) => g,
                Err(_) => return false,
            };
        }
        guard.dirty = false;
        !shutdown.load(Ordering::Acquire)
    }
}

/// Cheaply cloneable sender handle for UI, tray, scheduler, and panic hook.
#[derive(Clone)]
pub struct WriterHandle {
    cmd_tx: SyncSender<WriterCmd>,
    preview: Arc<PreviewSlot>,
    shutdown: Arc<AtomicBool>,
}

/// Receiver bundle owned exclusively by the single writer thread.
pub struct WriterRx {
    cmd_rx: Receiver<WriterCmd>,
    preview: Arc<PreviewSlot>,
    shutdown: Arc<AtomicBool>,
}

impl WriterHandle {
    /// Creates a bounded reliable channel paired with a capacity-1 latest-wins preview slot.
    #[must_use]
    pub fn new() -> (Self, WriterRx) {
        let (cmd_tx, cmd_rx) = mpsc::sync_channel(CMD_CAPACITY);
        let preview = Arc::new(PreviewSlot::default());
        let shutdown = Arc::new(AtomicBool::new(false));
        (
            Self {
                cmd_tx,
                preview: Arc::clone(&preview),
                shutdown: Arc::clone(&shutdown),
            },
            WriterRx {
                cmd_rx,
                preview,
                shutdown,
            },
        )
    }

    /// Replaces any pending preview target (latest-wins, never queues unboundedly).
    pub fn send_preview(&self, generation: u64, tone: Tone) {
        if self.shutdown.load(Ordering::Acquire) {
            return;
        }
        self.preview.replace(generation, tone);
    }

    /// Sends a committed apply on the reliable channel. Returns `false` if full or closed.
    #[must_use]
    pub fn send_apply(&self, generation: u64, tone: Tone) -> bool {
        self.send_reliable(WriterCmd::Apply { generation, tone })
    }

    /// Sends an explicit restore on the reliable channel.
    #[must_use]
    pub fn send_restore(&self) -> bool {
        self.send_reliable(WriterCmd::Restore)
    }

    /// Requests priority shutdown and wakes the writer immediately.
    #[must_use]
    pub fn send_shutdown(&self) -> bool {
        self.shutdown.store(true, Ordering::Release);
        let sent = matches!(
            self.cmd_tx.try_send(WriterCmd::Shutdown),
            Ok(()) | Err(TrySendError::Full(_))
        );
        self.preview.mark_dirty_and_notify();
        sent
    }

    /// Lock-free shutdown trigger safe to call from the chained panic hook.
    pub fn trigger_panic_shutdown(&self) {
        self.shutdown.store(true, Ordering::Release);
        self.preview.notify_lock_free();
    }

    fn send_reliable(&self, cmd: WriterCmd) -> bool {
        if self.shutdown.load(Ordering::Acquire) {
            return false;
        }
        let ok = self.cmd_tx.try_send(cmd).is_ok();
        if ok {
            self.preview.mark_dirty_and_notify();
        }
        ok
    }
}

/// Runs the single-writer event loop until explicit shutdown or disconnected producers.
/// On exit, restores all modified displays via [`Engine::shutdown`].
#[expect(
    clippy::needless_pass_by_value,
    reason = "consumes channels so evt_rx closes when the writer exits"
)]
pub fn run<G: Gamma, C: Clock>(
    mut engine: Engine<G, C>,
    rx: WriterRx,
    evt_tx: SyncSender<WriterEvent>,
) {
    let mut disconnected = false;
    loop {
        // 1. Always drain reliable commands first so commits/shutdown are never starved.
        loop {
            match rx.cmd_rx.try_recv() {
                Ok(WriterCmd::Apply { generation, tone }) => {
                    apply_and_report(&mut engine, generation, tone, &evt_tx);
                }
                Ok(WriterCmd::Restore) => {
                    restore_and_report(&mut engine, &evt_tx);
                }
                Ok(WriterCmd::Shutdown) => {
                    shutdown_and_report(&mut engine, &evt_tx);
                    return;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }

        // 2. Check priority shutdown flag before touching previews.
        if rx.shutdown.load(Ordering::Acquire) || disconnected {
            shutdown_and_report(&mut engine, &evt_tx);
            return;
        }

        // 3. Process at most one coalesced latest-wins preview.
        if let Some((generation, tone)) = rx.preview.take() {
            apply_and_report(&mut engine, generation, tone, &evt_tx);
            continue;
        }

        // 4. Park until a preview, reliable command, or shutdown wakes us.
        if !rx.preview.wait_for_work(&rx.shutdown) {
            shutdown_and_report(&mut engine, &evt_tx);
            return;
        }
    }
}

fn apply_and_report<G: Gamma, C: Clock>(
    engine: &mut Engine<G, C>,
    generation: u64,
    tone: Tone,
    evt_tx: &SyncSender<WriterEvent>,
) {
    match engine.apply_if_current(generation, tone) {
        Ok(ApplyOutcome::Applied { generation, .. }) => {
            let _ = evt_tx.try_send(WriterEvent::Applied { tone, generation });
        }
        Ok(ApplyOutcome::Unchanged) => {
            let _ = evt_tx.try_send(WriterEvent::Applied { tone, generation });
        }
        Ok(ApplyOutcome::Idle) => {}
        Err(err) => {
            let _ = evt_tx.try_send(WriterEvent::Failed {
                message: format_engine_error(&err),
            });
        }
    }
}

fn restore_and_report<G: Gamma, C: Clock>(
    engine: &mut Engine<G, C>,
    evt_tx: &SyncSender<WriterEvent>,
) {
    match engine.restore_all() {
        Ok(()) => {
            let _ = evt_tx.try_send(WriterEvent::Restored);
        }
        Err(err) => {
            let _ = evt_tx.try_send(WriterEvent::Failed {
                message: format_engine_error(&err),
            });
        }
    }
}

fn shutdown_and_report<G: Gamma, C: Clock>(
    engine: &mut Engine<G, C>,
    evt_tx: &SyncSender<WriterEvent>,
) {
    match engine.shutdown() {
        Ok(()) => {
            let _ = evt_tx.try_send(WriterEvent::Restored);
        }
        Err(err) => {
            let _ = evt_tx.try_send(WriterEvent::Failed {
                message: format_engine_error(&err),
            });
        }
    }
}

fn format_engine_error(err: &EngineError) -> String {
    match err {
        EngineError::Backend { source, .. } => format!("Display error: {source:?}"),
        EngineError::PartialApply {
            failed_display,
            source,
            ..
        } => format!("Display {failed_display} failed: {source:?}"),
        EngineError::RestoreFailed { failures } => {
            format!("Restore failed on {} display(s)", failures.len())
        }
        EngineError::ShutDown => "Gamma engine is shut down".to_string(),
    }
}
