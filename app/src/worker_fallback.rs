//! Graceful gamma-range degradation (binary search) and human error messages.

use crate::messages::{self, Notice};
use crate::worker::WriterEvent;
use ezeyes_core::{ApplyOutcome, Clock, Engine, EngineError, Error, Gamma, Tone};
use std::sync::mpsc::SyncSender;

const FALLBACK_STEPS: usize = 6;

pub(crate) fn apply_and_report<G: Gamma, C: Clock>(
    engine: &mut Engine<G, C>,
    generation: u64,
    tone: Tone,
    evt_tx: &SyncSender<WriterEvent>,
) {
    match engine.apply_if_current(generation, tone) {
        Ok(ApplyOutcome::Applied { generation, .. }) => {
            let _ = evt_tx.try_send(WriterEvent::Applied {
                tone,
                generation,
                limited: false,
            });
        }
        Ok(ApplyOutcome::Unchanged) => {
            let _ = evt_tx.try_send(WriterEvent::Applied {
                tone,
                generation,
                limited: false,
            });
        }
        Ok(ApplyOutcome::Idle) => {}
        Err(err) if is_unsupported(&err) && tone != Tone::DAY => {
            apply_degraded(engine, generation, tone, evt_tx);
        }
        Err(err) => {
            let _ = evt_tx.try_send(WriterEvent::Failed {
                message: format_engine_error(&err),
            });
        }
    }
}

pub(crate) fn format_engine_error(err: &EngineError) -> String {
    messages::from_engine_error(err).text().to_string()
}

fn is_unsupported(err: &EngineError) -> bool {
    matches!(
        err,
        EngineError::Backend {
            source: Error::Unsupported,
            ..
        } | EngineError::PartialApply {
            source: Error::Unsupported,
            ..
        }
    )
}

fn apply_degraded<G: Gamma, C: Clock>(
    engine: &mut Engine<G, C>,
    generation: u64,
    target: Tone,
    evt_tx: &SyncSender<WriterEvent>,
) {
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    let mut best: Option<Tone> = None;
    for _ in 0..FALLBACK_STEPS {
        let mid = f32::midpoint(lo, hi);
        let candidate = Tone::interpolate(Tone::DAY, target, mid);
        match engine.apply_if_current(generation, candidate) {
            Ok(ApplyOutcome::Applied { .. } | ApplyOutcome::Unchanged) => {
                best = Some(candidate);
                lo = mid;
            }
            Ok(ApplyOutcome::Idle) => return,
            Err(err) if is_unsupported(&err) => hi = mid,
            Err(err) => {
                let _ = evt_tx.try_send(WriterEvent::Failed {
                    message: format_engine_error(&err),
                });
                return;
            }
        }
    }
    if let Some(tone) = best {
        let _ = evt_tx.try_send(WriterEvent::Applied {
            tone,
            generation,
            limited: true,
        });
    } else {
        let _ = evt_tx.try_send(WriterEvent::Failed {
            message: Notice::DisplayUnsupported.text().to_string(),
        });
    }
}
