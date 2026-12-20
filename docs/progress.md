# Progress and continuity

## 2026-12-20 — F007 implemented (pending QA verification)

- Branch: `feat/f007-schedule`. Spec approved in [review-0016](qa/review-0016-f007-spec.md) (applied nits `F7-01` overwrite test, `F7-02` `schema_version`, `F7-03` minimal `app/src/lib.rs`); spec at [f007-schedule-config.md](specs/f007-schedule-config.md).
- Added [schedule.rs](../crates/ezeyes-core/src/schedule.rs) (`TimeOfDay`, `ScheduleEntry`, `Schedule`, `ScheduleError`, `local_secs_of_day`, `ScheduleRunner`) re-exported from `crates/ezeyes-core/src/lib.rs` with zero new dependencies in `ezeyes-core`. Default schedule: `07:00 Day`, `18:00 Evening`, `21:00 Night`, `23:00 LateNight`, `45 min` transition window reusing F001 `Tone::interpolate` (mired + smoothstep) and producing `(generation, Tone)` compatible with F002 `Engine::apply_if_current`.
- Added [config.rs](../app/src/config.rs) (exposed via [lib.rs](../app/src/lib.rs)) with `serde`, `toml`, `directories`, and `thiserror` scoped to `app/Cargo.toml` only. Uses private TOML DTOs with `schema_version: 1` and `TryFrom` validation into domain types, atomic temp-file + rename `save`, `default_path` via `directories::ProjectDirs`, defaults on missing file, and typed `ConfigError` fallback on corrupt/invalid files.
- Tests written first (TDD commit `50f24a2`): [schedule.rs](../crates/ezeyes-core/tests/schedule.rs) (10 tests) and [config.rs](../app/tests/config.rs) (5 tests) covering AC1–AC15 with `FakeClock`, `FakeGamma`, and isolated temp directories (no sleeps or threads).
- Local verification (Windows x86_64 MSVC): `cargo fmt --all -- --check` (pass), `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` (pass), `cargo test --locked --workspace --all-features` (60 passed, 0 failed, 2 ignored hardware tests), `python scripts/check.py` `file-size`/`architecture`/`just-recipes`/`line-endings`/`spec-names` (all OK).
- State: `F007` set to `active`; QA to verify and flip to `passing`.

## 2026-12-20 — F002 implemented (pending QA verification)

- Branch: `feat/f002-engine`. Spec approved in [review-0009](qa/review-0009-f002-spec.md) (applied nit `F2-01` wording on `Clock::now()`); spec at [f002-gamma-engine.md](specs/f002-gamma-engine.md).
- Added [engine.rs](../crates/ezeyes-core/src/engine.rs) (`Engine<G, C>`, `ApplyOutcome`, `EngineError`) re-exported from `crates/ezeyes-core/src/lib.rs`. Single-writer engine owns the `Gamma` backend and `Clock`, uses a capacity-1 replaceable pending slot (latest-wins, no unbounded queues), monotonic `generation` cancellation, per-display ramp length overrides, partial-failure rollback with snapshot retention on rollback/restore failure, explicit `restore_all()` / `shutdown()`, and idempotent unwind-safe RAII `Drop`. Existing `Gamma` trait unchanged.
- Tests written first (TDD commit `1d79ffb`): [engine.rs](../crates/ezeyes-core/tests/engine.rs) (9 tests) and [engine_failures.rs](../crates/ezeyes-core/tests/engine_failures.rs) (8 tests) covering AC1–AC17 with `FakeGamma`, `FakeClock`, and a local single-threaded `FaultGamma` wrapper (no threads or sleeps).
- Local verification (Windows x86_64 MSVC): `cargo fmt --all -- --check` (pass), `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` (pass), `cargo test --locked --workspace --all-features` (40 passed: 5 regressions, 1 smoke, 9 engine, 8 engine_failures, 12 presets, 1 q0004, 4 ramp; 0 failed), `python scripts/check.py` `file-size`/`architecture`/`just-recipes`/`line-endings` (all OK).
- State: `F002` set to `active`; QA to verify and flip to `passing`.

## 2026-12-20 — F001 implemented (pending QA verification)

- Branch: `feat/f001-presets`. Spec approved in [review-0004](qa/review-0004-f001-spec.md); spec at [f001-presets.md](specs/f001-presets.md).
- Added `color.rs` (56-entry Ingo Thies / `jonls/redshift` `src/colorramp.c` CIE 1931 LUT `1000..=6500 K` with linear interpolation and exact D65 identity), `preset.rs` (`Tone`, `ToneError`, `Preset`, validation `1000..=6500 K` / `[0.15, 1.00]`, smoothstep mired interpolation), and encapsulated `Ramp` (`Ramp::new`, `Ramp::from_tone`, private `r/g/b`, `r()/g()/b()` accessors, `from_raw_for_test` behind `testing`). `Ramp::identity` keeps clamping `len < 2` to `2`.
- Resolved deferred QA R04 with regression eval [q0004_ramp_rejects_ragged_channels.rs](../crates/ezeyes-core/tests/q0004_ramp_rejects_ragged_channels.rs) and updated `testing.rs`, `q0003`, and `t0000` callsites.
- **Note for Research/QA:** Upstream `jonls/redshift` `src/colorramp.c` (Ingo Thies, 2013) differs slightly from the summary table in `docs/research/blue-light-science.md` §6.2 at `3500 K` (`0.7799, 0.5464` vs `0.7726, 0.5516`), `4500 K` (`0.8686, 0.7369` vs `0.8524, 0.7227`), and `5000 K` (`0.9020, 0.8147` vs `0.8809, 0.7904`). `color.rs` uses the verbatim upstream `jonls/redshift` table.
- Local verification (Windows x86_64 MSVC, stable Rust 1.98.1): `cargo fmt --all -- --check` (pass), `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` (pass), `cargo test --locked --workspace --all-features` (23 passed: 5 regressions, 1 smoke, 12 presets, 1 q0004, 4 ramp; 0 failed), `cargo test --locked -p ezeyes-core` (15 passed, default features), `python scripts/check.py` `file-size`/`architecture`/`just-recipes`/`line-endings` (all OK).
- State: `F001` set to `active`; QA to verify and flip to `passing`.

## 2026-12-20 — Harness initialization

- Harness and compilable scaffolding are in place. Product capabilities remain unimplemented. See [architecture](architecture.md), [ADR-0001](adr/0001-stack.md) and [file ownership](team.md). Initial branch `main` has no commits; initialization and QA fixes are requested without a commit.
- [QA review 0001](qa/review-0001.md) identified harness, documentation and contract gaps. Architecture addressed R06 (documentation), R08, R09 and the assigned redundancies. Independent integration review remains pending.
- Local Windows x86_64 MSVC (stable Rust 1.98.1) verification after QA fixes:

| Command | Result |
| --- | --- |
| `cargo fmt --check` | Pass (exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass (exit 0) |
| `cargo test --workspace` | 10 passed (5 regression, 4 core, 1 smoke), 0 failed, 0 ignored |
| `cargo test --locked --workspace --all-features` | 10 passed, 0 failed, 0 ignored |
| `cargo test --locked -p ezeyes-core` | 2 passed, 0 failed (default features) |

Earlier `just check-all` including cargo-deny passed using temporary tool directories (just 1.60.0, cargo-deny 0.22.3). These commands are still absent from the standard PATH; setup instructions are in [AGENTS.md](../AGENTS.md#commands). The final full integration gate and remote Windows/Linux/macOS matrix require fresh evidence. Native gamma tests await implementation.

## Handoff and next feature

- Retain `ezeyes-core/testing` as a test-support feature and leave it disabled in normal release builds. The app regression target uses `tests/regressions/main.rs`. See [testing](testing.md) for the dev-dependencies, deterministic commands and snapshot policy. Native adapters use the shared contract through a platform dev-dependency when needed.
- Before implementing native contracts, establish how to obtain per-display ramp length and observable baseline/restoration (including Wayland protocol confirmation). Define civil and monotonic time inputs for clock/scheduler work.
- Next: [F001](features.json). QA R04 is explicitly deferred to F001: validate `Ramp` construction or document its raw DTO boundary and validate there. Add `q0004_ramp_rejects_ragged_channels` with invalid-length coverage when fixing it. R04 remains open until that eval passes.

## Future handoffs

- Issue/feature, date, agent and worktree/branch or commit.
- Scope, exclusions, owner, inputs, changed files, acceptance criteria and ADR references.
- Exact commands, results, environment, independent evidence, pending checks and regression eval IDs.
- Blocker (if any), work state and next owner/action.
