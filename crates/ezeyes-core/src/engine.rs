use crate::clock::Clock;
use crate::gamma::{Error, Gamma, Ramp};
use crate::preset::Tone;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

/// Outcome of processing a target through [`Engine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyOutcome {
    /// No pending target was queued or the generation was stale.
    Idle,
    /// Target matched the confirmed tone; no backend writes were performed.
    Unchanged,
    /// Target was applied to all connected displays.
    Applied { generation: u64, displays: usize },
}

/// Typed errors returned by [`Engine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// Backend error outside a partial multi-display apply.
    Backend { display: Option<u32>, source: Error },
    /// Multi-display apply failed partway through; rollback was attempted.
    PartialApply {
        failed_display: u32,
        source: Error,
        rollback_failures: Vec<(u32, Error)>,
    },
    /// Restoration failed for one or more displays, which remain tracked for retry.
    RestoreFailed { failures: Vec<(u32, Error)> },
    /// Engine has already been shut down.
    ShutDown,
}

/// Single-writer gamma engine owning the backend, clock, replaceable pending target,
/// and RAII restoration guard state.
pub struct Engine<G: Gamma, C: Clock> {
    backend: G,
    clock: C,
    default_len: usize,
    display_lens: BTreeMap<u32, usize>,
    generation: u64,
    pending: Option<(u64, Tone)>,
    confirmed: Option<Tone>,
    last_applied_at: Option<Duration>,
    pending_restore: BTreeSet<u32>,
    shut_down: bool,
}

impl<G: Gamma, C: Clock> Engine<G, C> {
    /// Creates a new engine with a validated default ramp length (`>= 2`).
    ///
    /// # Errors
    /// Returns [`Error::BadRamp`] if `default_len < 2`.
    pub fn new(backend: G, clock: C, default_len: usize) -> Result<Self, Error> {
        if default_len < 2 {
            return Err(Error::BadRamp);
        }
        Ok(Self {
            backend,
            clock,
            default_len,
            display_lens: BTreeMap::new(),
            generation: 0,
            pending: None,
            confirmed: None,
            last_applied_at: None,
            pending_restore: BTreeSet::new(),
            shut_down: false,
        })
    }

    /// Configures a per-display ramp length override (`>= 2`).
    ///
    /// # Errors
    /// Returns [`Error::BadRamp`] if `len < 2`.
    pub fn set_display_len(&mut self, id: u32, len: usize) -> Result<(), Error> {
        if len < 2 {
            return Err(Error::BadRamp);
        }
        self.display_lens.insert(id, len);
        Ok(())
    }

    /// Queues a target tone, replacing any previously pending target (latest-wins).
    ///
    /// # Errors
    /// Returns [`EngineError::ShutDown`] after [`Engine::shutdown`].
    pub fn submit(&mut self, tone: Tone) -> Result<u64, EngineError> {
        if self.shut_down {
            return Err(EngineError::ShutDown);
        }
        self.generation = self.generation.saturating_add(1);
        self.pending = Some((self.generation, tone));
        Ok(self.generation)
    }

    /// Cancels any pending target and advances the generation so stale events are discarded.
    pub fn cancel(&mut self) {
        self.pending = None;
        self.generation = self.generation.saturating_add(1);
    }

    /// Applies the currently pending target, if any.
    ///
    /// # Errors
    /// Returns [`EngineError::ShutDown`] if shut down, or a typed backend/rollback error.
    pub fn flush(&mut self) -> Result<ApplyOutcome, EngineError> {
        if self.shut_down {
            return Err(EngineError::ShutDown);
        }
        let Some((generation, tone)) = self.pending.take() else {
            return Ok(ApplyOutcome::Idle);
        };
        if generation != self.generation {
            return Ok(ApplyOutcome::Idle);
        }
        self.apply_target(generation, tone)
    }

    /// Applies `tone` only if `generation` is not older than the engine's current generation.
    ///
    /// # Errors
    /// Returns [`EngineError::ShutDown`] if shut down, or a typed backend/rollback error.
    pub fn apply_if_current(
        &mut self,
        generation: u64,
        tone: Tone,
    ) -> Result<ApplyOutcome, EngineError> {
        if self.shut_down {
            return Err(EngineError::ShutDown);
        }
        if generation < self.generation {
            return Ok(ApplyOutcome::Idle);
        }
        self.generation = generation;
        self.pending = None;
        self.apply_target(generation, tone)
    }

    /// Explicitly restores all displays that may have been modified.
    /// Displays whose restore fails remain tracked for retry.
    ///
    /// # Errors
    /// Returns [`EngineError::RestoreFailed`] if any display fails to restore.
    pub fn restore_all(&mut self) -> Result<(), EngineError> {
        let ids: Vec<u32> = self.pending_restore.iter().copied().collect();
        let mut failures = Vec::new();
        for id in ids {
            match self.backend.restore(id) {
                Ok(()) => {
                    self.pending_restore.remove(&id);
                }
                Err(source) => {
                    failures.push((id, source));
                }
            }
        }
        if self.pending_restore.is_empty() {
            self.confirmed = None;
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(EngineError::RestoreFailed { failures })
        }
    }

    /// Cancels pending work, marks the engine shut down, and restores all modified displays.
    ///
    /// # Errors
    /// Returns [`EngineError::RestoreFailed`] if any display fails to restore.
    pub fn shutdown(&mut self) -> Result<(), EngineError> {
        self.cancel();
        self.shut_down = true;
        self.restore_all()
    }

    #[must_use]
    pub fn confirmed(&self) -> Option<Tone> {
        self.confirmed
    }

    #[must_use]
    pub fn last_applied_at(&self) -> Option<Duration> {
        self.last_applied_at
    }

    #[must_use]
    pub fn pending_restore_ids(&self) -> Vec<u32> {
        self.pending_restore.iter().copied().collect()
    }

    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    #[must_use]
    pub fn is_shut_down(&self) -> bool {
        self.shut_down
    }

    #[must_use]
    pub fn backend(&self) -> &G {
        &self.backend
    }

    #[must_use]
    pub fn clock(&self) -> &C {
        &self.clock
    }

    fn apply_target(&mut self, generation: u64, tone: Tone) -> Result<ApplyOutcome, EngineError> {
        if self.confirmed == Some(tone) {
            return Ok(ApplyOutcome::Unchanged);
        }
        let mut ids = self
            .backend
            .displays()
            .map_err(|source| EngineError::Backend {
                display: None,
                source,
            })?;
        ids.sort_unstable();
        ids.dedup();

        let mut ramps = Vec::with_capacity(ids.len());
        for &id in &ids {
            let len = self
                .display_lens
                .get(&id)
                .copied()
                .unwrap_or(self.default_len);
            let ramp = Ramp::from_tone(tone, len).map_err(|source| EngineError::Backend {
                display: Some(id),
                source,
            })?;
            ramps.push((id, ramp));
        }

        let mut written = Vec::with_capacity(ramps.len());
        for (id, ramp) in &ramps {
            match self.backend.apply(*id, ramp) {
                Ok(()) => {
                    self.pending_restore.insert(*id);
                    written.push(*id);
                }
                Err(source) => {
                    let rollback_failures = self.rollback(&written);
                    self.confirmed = None;
                    return Err(EngineError::PartialApply {
                        failed_display: *id,
                        source,
                        rollback_failures,
                    });
                }
            }
        }

        self.confirmed = Some(tone);
        self.last_applied_at = Some(self.clock.now());
        Ok(ApplyOutcome::Applied {
            generation,
            displays: ramps.len(),
        })
    }

    fn rollback(&mut self, written: &[u32]) -> Vec<(u32, Error)> {
        let mut failures = Vec::new();
        for &id in written.iter().rev() {
            match self.backend.restore(id) {
                Ok(()) => {
                    self.pending_restore.remove(&id);
                }
                Err(source) => {
                    failures.push((id, source));
                }
            }
        }
        failures
    }
}

impl<G: Gamma, C: Clock> Drop for Engine<G, C> {
    fn drop(&mut self) {
        let ids: Vec<u32> = self.pending_restore.iter().copied().collect();
        for id in ids {
            if self.backend.restore(id).is_ok() {
                self.pending_restore.remove(&id);
            }
        }
    }
}
