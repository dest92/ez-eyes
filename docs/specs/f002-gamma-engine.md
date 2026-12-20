# F002: Single-writer gamma engine with cancellation, rollback, and RAII restoration

Feature: [F002](../features.json) · Status: approved

## User stories

- **US1.** As a desktop user, I want a single gamma engine to apply a target `Tone` consistently across all connected displays (including displays with different ramp lengths), so that my whole workspace transitions cleanly without conflicting writers.
- **US2.** As a desktop user, I want rapid tone changes (such as slider drags) to coalesce to the latest target and obsolete requests to be cancelled with zero unbounded queuing, so that the filter stays responsive and never replays stale updates.
- **US3.** As a desktop user, I want failed captures or partial multi-display failures to leave my screens consistent and keep any un-restored displays tracked for retry, so that a failing monitor never leaves the rest stuck half-tinted.
- **US4.** As a desktop user, I want guaranteed restoration of every display's original calibration on explicit shutdown, restore retry, and unwinding via an RAII guard, so that exiting or crashing cleanly never leaves my display colors altered.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | A `FakeGamma` with two displays (`[1, 2]`, length `256`) and an `Engine` at `FakeClock::at(0)` | Submitting `Tone` for `Preset::Evening` and calling `flush()` | `displays()` is queried, both displays receive `Ramp::from_tone(evening, 256)` in sorted id order, `confirmed()` equals `Some(evening)`, and both ids are tracked as pending restore | `ezeyes_core::engine_applies_tone_to_all_displays` |
| AC2 | US1 | A `FakeGamma` with heterogeneous displays (display `1` length `256`, display `2` length `1024`) configured on `Engine` | Submitting `Preset::Night.tone()` and calling `flush()` | Display `1` receives a `256`-entry ramp and display `2` receives a `1024`-entry ramp matching `Night` | `ezeyes_core::engine_supports_mixed_ramp_sizes` |
| AC3 | US1 | An `Engine` whose confirmed tone is already `Preset::Evening.tone()` | Submitting the same `Preset::Evening.tone()` again and calling `flush()` | Returns `Ok(ApplyOutcome::Unchanged)` and performs zero additional `Gamma::apply` calls | `ezeyes_core::engine_skips_identical_confirmed_tone` |
| AC4 | US1 | A `FakeGamma` seeded with non-linear original ramps via `FakeGamma::with_ramps` | Calling `submit(tone)`, `flush()`, then `restore_all()` | Each display returns to its exact original non-linear calibration (not a hardcoded linear identity ramp) | `ezeyes_core::engine_restores_exact_non_linear_baseline` |
| AC5 | US2 | An `Engine` with no applied changes | Submitting three tones in sequence (`Evening`, `Night`, `LateNight`) before calling `flush()` | Only the latest pending target (`LateNight`) is kept (single replaceable slot, no unbounded queue); `flush()` writes only `LateNight` once per display | `ezeyes_core::engine_coalesces_pending_targets_latest_wins` |
| AC6 | US2 | An `Engine` with a pending target submitted at generation `g1` | Calling `cancel()` before `flush()` | Pending target is discarded, generation advances past `g1`, `flush()` returns `Ok(ApplyOutcome::Idle)`, and zero `Gamma::apply` calls occur | `ezeyes_core::engine_cancel_discards_pending_target` |
| AC7 | US2 | An `Engine` with a target applied at generation `g1` and a stale generation `g0 < g1` | Checking/processing the stale event via `apply_if_current(g0, tone)` (or superseded generation) | The stale target is ignored with zero `Gamma::apply` calls and confirmed state remains unchanged | `ezeyes_core::engine_discards_stale_generation` |
| AC8 | US3 | A `Gamma` backend whose `displays()` returns `Err(Error::Unsupported)` | Submitting a tone and calling `flush()` | Returns `Err(EngineError::Backend { display: None, source: Error::Unsupported })`, performs zero `apply` calls, and keeps `confirmed() == None` | `ezeyes_core::engine_handles_displays_failure` |
| AC9 | US3 | A `Gamma` backend whose `apply` fails on the first display (capture/initial write failure) | Submitting a tone and calling `flush()` | Returns an error, performs no write to that failed display as modified, does not add it to `pending_restore`, and leaves `confirmed() == None` | `ezeyes_core::engine_skips_unmodified_display_on_first_failure` |
| AC10 | US3 | A `Gamma` backend with displays `[1, 2]` where `apply(1)` succeeds and `apply(2)` fails with `Error::BadRamp` | Submitting a tone and calling `flush()` | Engine rolls back display `1` by calling `restore(1)`, clears display `1` from `pending_restore`, leaves `confirmed() == None`, and returns `Err(EngineError::PartialApply { failed_display: 2, source: Error::BadRamp, rollback_failures })` with empty `rollback_failures` | `ezeyes_core::engine_rolls_back_on_partial_failure` |
| AC11 | US3 | A `Gamma` backend with displays `[1, 2]` where `apply(1)` succeeds, `apply(2)` fails, and rollback `restore(1)` fails once then succeeds on retry | Calling `flush()`, then calling `restore_all()` | `flush()` reports `rollback_failures` containing display `1` and keeps `1` in `pending_restore`; subsequent `restore_all()` retries `restore(1)`, succeeds, and clears `pending_restore` | `ezeyes_core::engine_retains_snapshot_after_rollback_failure` |
| AC12 | US3 | An `Engine` with two modified displays where `restore(1)` fails and `restore(2)` succeeds | Calling `restore_all()`, then clearing the fault and calling `restore_all()` again | First call returns `Err(EngineError::RestoreFailed { failures })` with display `1` still in `pending_restore` and `2` cleared; retry restores only display `1` and clears `pending_restore` | `ezeyes_core::engine_retries_failed_restore` |
| AC13 | US4 | An `Engine` with modified displays and a newly submitted pending target | Calling `shutdown()` | Cancels the pending target (zero `apply` calls), restores all modified displays, returns `Ok(())`, marks engine shut down so subsequent `submit`/`flush` return `Err(EngineError::ShutDown)` | `ezeyes_core::engine_shutdown_cancels_and_restores` |
| AC14 | US4 | An `Engine` whose displays were already explicitly restored via `shutdown()` or `restore_all()` | Dropping the `Engine` | `Drop` is idempotent and performs zero redundant `Gamma::restore` calls | `ezeyes_core::engine_drop_is_idempotent_after_restore` |
| AC15 | US4 | An `Engine` with modified displays (without calling `shutdown()` or `restore_all()`) | Dropping the `Engine` normally or during an unwindable panic (`std::panic::catch_unwind`) | `Drop` automatically calls `Gamma::restore` for every modified display without panicking, restoring original calibration | `ezeyes_core::engine_drop_restores_on_scope_exit_and_unwind` |
| AC16 | US1 | An `Engine` constructed with `FakeClock` and `FakeGamma` | Advancing `FakeClock` between `submit`/`flush`/`shutdown` | Records the `Clock::now()` Unix-epoch `Duration` without threads or sleeps; `last_applied_at()` reflects the clock instant of the last confirmed apply | `ezeyes_core::engine_records_clock_timestamp_deterministically` |
| AC17 | US3 | Constructing an `Engine` with invalid `ramp_len < 2` or setting a display length `< 2` | Calling `Engine::new(..., len)` or `set_display_len(id, len)` | Returns `Err(Error::BadRamp)` | `ezeyes_core::engine_rejects_invalid_ramp_length` |

## Out of scope

- Changing the existing `Gamma` trait signature (see Notes).
- Wiring the engine into the `app` binary, Iced UI, tray menu, panic hook registration, OS signals, or dedicated writer thread (F008).
- Native OS backends for Windows, Linux X11, Linux Wayland, and macOS (F003–F006).
- Configuration persistence and solar/civil scheduling (F007).
- Threads, `sleep`, timers, or async runtimes in `ezeyes-core` or its tests.
- Bounded cross-thread channels and slider debounce timer (F008; this spec implements the single-writer engine state machine and replaceable pending target slot).

## Notes

- **Existing `Gamma` trait preserved:** `Gamma` currently exposes `displays(&mut self)`, `apply(&mut self, id, ramp)`, and `restore(&mut self, id)`. Per its contract, the first `apply` on a display captures the original ramp inside the backend. `Engine<G, C>` tracks the sorted set of modified display ids (`pending_restore: BTreeSet<u32>`) so rollback, explicit restore, retry, and `Drop` only target displays that may have been modified. Because `Gamma` does not yet expose a per-display length query, `Engine` accepts a validated default `ramp_len` (e.g., `256`) plus optional per-display overrides via `set_display_len(id, len)`. If native backends (F003–F006) later require dynamic length/readback on `Gamma`, that should be added via a small ADR.
- **Minimal module layout:** One new cohesive module `crates/ezeyes-core/src/engine.rs` (re-exported from `lib.rs`), staying well under 300 lines with functions ~50 lines or less, zero new dependencies, no `unwrap`/`expect`/`panic`/`indexing_slicing`.
- **Single-writer & backpressure (`docs/concurrency.md`):** `Engine` owns `backend: G` and `clock: C` directly with no interior locks or global state. The pending slot is `Option<(u64, Tone)>` (capacity 1, latest-wins, zero unbounded queues). `generation: u64` monotonically increases on every `submit` and `cancel`.
- **Error types (`docs/error-handling.md`):** `EngineError` is a small typed enum (`Backend`, `PartialApply`, `RestoreFailed`, `ShutDown`) without `Box<dyn Error>` or IO types. `Drop` never panics and ignores restore errors after attempting every remaining display.
- **Testing:** Deterministic integration tests live in `crates/ezeyes-core/tests/engine.rs` using `FakeGamma`, `FakeClock`, and a tiny local fault-injecting wrapper around `FakeGamma` for failure/rollback/retry scenarios. No threads, sleeps, or globals.
