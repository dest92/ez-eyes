# F007: Schedule transitions and configuration persistence

Feature: [F007](../features.json) · Status: approved

## User stories

- **US1.** As a desktop user, I want to configure fixed local time-of-day entries for presets with smooth mired transitions, so that my screen shifts gradually from Day to Evening, Night, and Late night without jarring jumps.
- **US2.** As a desktop user, I want active transitions to be driven by the injected `Clock`, handle wrap-around midnight and clock jumps cleanly, and be cancellable with monotonic generations, so that manual overrides and F002 `Engine` updates never race with stale ticks.
- **US3.** As a desktop user, I want my schedule, custom tone, and enabled flag persisted to a standard per-OS TOML config file with safe defaults on first launch, so that my preferences survive restarts.
- **US4.** As a desktop user, I want corrupt or invalid config files to never panic and to fall back to defaults with a clear typed error report, so that a bad file never breaks startup.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | Invalid `TimeOfDay` (`hour >= 24` or `minute >= 60`), empty entry list, duplicate start times, or transition duration `> 180` minutes | Constructing `TimeOfDay::new` or `Schedule::new` | Returns typed `Err(ScheduleError::...)` (`InvalidTime`, `EmptySchedule`, `DuplicateStartTime`, `InvalidTransitionMinutes`) with no panics | `ezeyes_core::schedule_rejects_invalid_inputs` |
| AC2 | US1 | Default schedule (`07:00 Day`, `18:00 Evening`, `21:00 Night`, `23:00 LateNight`, `45 min` transition) | Querying `tone_at` well inside each window (`12:00`, `19:00`, `22:00`, `02:00`) | Returns exact `Tone::DAY`, `Tone::EVENING`, `Tone::NIGHT`, and `Tone::LATE_NIGHT` respectively, wrapping midnight cleanly (`02:00` maps to `LateNight`) | `ezeyes_core::schedule_maps_steady_state_and_midnight_wrap` |
| AC3 | US1 | A schedule with unsorted input entries (e.g., `23:00`, `07:00`, `18:00`) | Calling `Schedule::new` | Entries are stored sorted by start time and `tone_at` produces the same result regardless of input order | `ezeyes_core::schedule_sorts_entries` |
| AC4 | US1 | A schedule entry starting at `18:00` (`Day` → `Evening`) with a `60 min` transition window | Querying `tone_at` at `18:00`, `18:30`, and `19:00` (and sub-minute via `tone_at_secs`) | `18:00` equals `Tone::DAY`, `18:30` equals `Tone::interpolate(DAY, EVENING, 0.5)` (mired + smoothstep), and `19:00` equals `Tone::EVENING` | `ezeyes_core::schedule_interpolates_transition_window` |
| AC5 | US1 | A schedule with `transition_minutes == 0` | Querying `tone_at` at `17:59` and `18:00` | `17:59` equals `Tone::DAY` and `18:00` jumps immediately to `Tone::EVENING` | `ezeyes_core::schedule_zero_transition_switches_immediately` |
| AC6 | US1 | A schedule whose transition window is longer than the gap between two consecutive entries | Querying `tone_at` across the gap and past the second entry's start | Progress stays clamped to `[0.0, 1.0]`, all tones remain valid, and the second entry takes over at its start time | `ezeyes_core::schedule_clamps_overlapping_transition_window` |
| AC7 | US2 | A `ScheduleRunner` driven by `FakeClock` and a `utc_offset_secs` | Advancing `FakeClock` through epoch timestamps covering UTC midnight and negative/positive offsets | Local seconds-of-day wraps via Euclidean remainder (`0..86_400`) and emits the expected target `Tone` for the F002 `Engine` | `ezeyes_core::scheduler_converts_clock_with_utc_offset` |
| AC8 | US2 | A `ScheduleRunner` with an active manual/scheduled transition started at `t0` with duration `30 s` and generation `g1` | Polling via `poll(&clock)` at `t0`, `t0 + 15 s`, and `t0 + 30 s` | Returns `Some((g1, target))` matching `Tone::interpolate(from, to, progress)`; after completion, subsequent polls return `None` for that transition | `ezeyes_core::scheduler_emits_cancellable_transition_steps` |
| AC9 | US2 | An active transition at generation `g1` on `ScheduleRunner` | Calling `cancel()` and advancing `FakeClock`, then feeding any stale `(g1, tone)` to F002 `Engine::apply_if_current` | Runner emits no further steps for `g1`, generation advances to `g2 > g1`, and `Engine` discards stale `g1` with zero `Gamma::apply` calls | `ezeyes_core::scheduler_cancel_advances_generation_for_engine` |
| AC10 | US2 | An active transition started at `t0` on `ScheduleRunner` | Jumping `FakeClock` forward past completion (suspend/wake) or backward before `t0` (clock jump) | Forward jump completes cleanly at `to` without overshoot; backward jump never underflows or panics and resets/re-anchors cleanly | `ezeyes_core::scheduler_handles_clock_jumps_without_panic` |
| AC11 | US3 | A non-empty `Config` with `enabled: false`, custom `Tone::new(3200, 0.55)`, and a custom `Schedule` | Calling `config::save(&path, &cfg)` then `config::load(&path)` in an isolated temp dir | Round-tripped `Config` equals the original exactly, including preset kinds, custom tone, transition minutes, and `enabled` flag | `ezeyes::config_roundtrips_toml` |
| AC12 | US3 | A path to a config file that does not exist | Calling `config::load_or_default(&path)` | Returns `(Config::default(), None)` with no error and creates no files on disk | `ezeyes::config_missing_file_returns_defaults` |
| AC13 | US3 | Default environment | Calling `config::default_path()` | Returns `Ok(path)` ending in `config.toml` derived from `directories::ProjectDirs` (not hardcoded to a single OS) | `ezeyes::config_default_path_uses_directories` |
| AC14 | US4 | A file containing malformed TOML syntax (e.g., `enabled = [broken`) | Calling `config::load(&path)` and `config::load_or_default(&path)` | `load` returns `Err(ConfigError::Parse { path, .. })`; `load_or_default` returns `(Config::default(), Some(ConfigError::Parse { .. }))` without panicking | `ezeyes::config_corrupt_toml_falls_back_with_typed_error` |
| AC15 | US4 | Valid TOML syntax containing out-of-range domain values (Kelvin `9000`, brightness `0.05`, hour `25`, duplicate start time, or empty schedule) | Calling `config::load(&path)` and `config::load_or_default(&path)` | `load` returns typed `Err(ConfigError::InvalidTone { .. })` or `Err(ConfigError::InvalidSchedule { .. })`; `load_or_default` falls back to defaults and reports the error | `ezeyes::config_invalid_values_fall_back_with_typed_error` |

## Out of scope

- Sunrise/sunset calculation by latitude/longitude or geolocation lookup (user-set fixed local times per preset only).
- OS timezone database / DST transition auto-detection (`ezeyes-core` takes `utc_offset_secs: i32` or local `TimeOfDay`; `app` supplies it).
- Iced UI, tray controls, quick-pause shortcut, and background scheduler thread wiring (F008).
- Native display gamma backends (F003–F006).
- Adding `serde` or `toml` dependencies to `ezeyes-core` (serialization lives strictly in `app::config`).
- Threads, `sleep`, polling loops, or async runtimes in core or tests.

## Notes

- **Sources:** Transition window recommendation (**45–60 minutes** for automatic scheduled transitions) and **mired + smoothstep interpolation** follow [blue-light-science.md](../research/blue-light-science.md) §5.2. F001 already provides `Tone::interpolate` with mired math and smoothstep easing; F007 reuses it directly.
- **Core module (`crates/ezeyes-core/src/schedule.rs`, zero new deps):**
  - `DEFAULT_TRANSITION_MINUTES: u16 = 45` (within the 45–60 min research range), `MAX_TRANSITION_MINUTES: u16 = 180`.
  - `TimeOfDay { hour: u8, minute: u8 }`, `ScheduleEntry { start: TimeOfDay, preset: Preset }`, `Schedule`, `ScheduleError`, and `ScheduleRunner` (pure, deterministic, holds `generation: u64` and optional active `Transition`).
  - Default schedule: `07:00 Day`, `18:00 Evening`, `21:00 Night`, `23:00 LateNight`.
  - `ScheduleRunner::poll(&mut self, clock: &impl Clock)` emits `Option<(u64, Tone)>` suitable for F002 `Engine::apply_if_current(generation, tone)`.
  - Stays under 300 lines with functions ~50 lines or less, no `unwrap`/`expect`/`panic`/`indexing_slicing`.
- **App module (`app/src/config.rs`, re-exported for tests via `app/src/lib.rs`):**
  - New dependencies scoped to `app/Cargo.toml` only: `serde` (derive), `toml`, `directories`, `thiserror`.
  - Uses private TOML DTO structs (`RawConfig`, `RawSchedule`, `RawEntry`, `RawTone`) with `TryFrom` validation into core `Tone`, `Preset`, and `Schedule` types so `ezeyes-core` stays dependency-free and all invariants are enforced on load.
  - `Config { enabled: bool, custom_tone: Tone, schedule: Schedule }`, `Config::default()` has `enabled: true`, `custom_tone: Tone::DAY`, `schedule: Schedule::default()`.
  - `ConfigError` typed enum (`NoConfigDir`, `Io`, `Parse`, `Serialize`, `InvalidTone`, `InvalidSchedule`).
  - `load(path)`, `load_or_default(path) -> (Config, Option<ConfigError>)`, `save(path, config)`, `default_path()`.
  - `save` creates missing parent directories and writes cleanly (temp file + rename in the same directory to avoid partial writes).
- **Determinism (`docs/testing.md`):** Schedule tests use `FakeClock` and explicit `TimeOfDay`/offset fixtures with no sleeps. Config tests use isolated per-test temp directories.
