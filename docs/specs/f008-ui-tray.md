# f008: Windows Iced daemon UI, system tray, single instance, and safe shutdown

Feature: [F008](../features.json) · Status: draft

## User stories

- **US1.** As a Windows user, I want a lightweight background app (`iced::daemon` with `tiny-skia`) and a system tray icon with menu items for presets, pause/resume, open settings, and quit, so that I can control the filter with minimal idle memory and without keeping a window open.
- **US2.** As a Windows user, I want a small settings window with Day/Evening/Night/Late night buttons, custom Kelvin (`1000..=6500 K`) and brightness (`0.15..=1.00`) sliders, and an on/off toggle, so that I can tune the screen quickly and comfortably.
- **US3.** As a Windows user, I want slider drags debounced and backpressured with latest-wins semantics while preset, toggle, release, and quit intents use a reliable non-starvable path, so that dragging feels responsive and never queues stale writes or blocks shutdown.
- **US4.** As a Windows user, I want the UI to show the **confirmed applied state** (active tone/preset, enabled/paused, pending status, and readable errors), so that I always know what is actually applied to my displays.
- **US5.** As a Windows user, I want only one instance of `ezeyes` to run at a time, and I want both normal quit and panics to restore my original gamma calibration cleanly, so that conflicting writers never fight and my screen is never left tinted.
- **US6.** As a maintainer, I want a minimal Elm-style seam so the parallel F007 config and schedule feature can feed initial/scheduled intents later without refactoring views or introducing speculative traits.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US2 | Pure `State::new(initial)` with `enabled = true` and `Preset::Day` | `update(state, Msg::SelectPreset(preset))` runs for each of `Day`, `Evening`, `Night`, `LateNight` | Updates pending target to `preset.tone()`, keeps `confirmed` unchanged until writer confirms, sets `enabled = true`, and emits `Cmd::Apply { tone, preview: false }` | `ezeyes::ui::tests::preset_selection_emits_committed_apply` |
| AC2 | US2 | Valid custom Kelvin (`1000..=6500`) and brightness (`0.15..=1.00`) | `update` receives `Msg::KelvinChanged(k)` or `Msg::BrightnessChanged(b)` | Clamps/validates via `Tone::new`, updates draft controls, sets `Preset::Custom`, and emits `Cmd::SchedulePreview` (debounced ~40 ms) without blocking or writing immediately | `ezeyes::ui::tests::slider_drag_updates_draft_and_schedules_preview` |
| AC3 | US2 | Invalid slider input (out-of-range Kelvin or non-finite/out-of-range brightness) | `update` receives `Msg::KelvinChanged` or `Msg::BrightnessChanged` | Never panics, preserves last valid draft or clamps safely via `Tone::new`, and never emits an invalid `Tone` | `ezeyes::ui::tests::slider_rejects_invalid_values` |
| AC4 | US3 | A rapid burst of slider changes before the debounce deadline elapses | `Msg::KelvinChanged` fires multiple times, then `Msg::DebounceFired` fires once (controlled clock / sequence, no sleeps) | Only the latest draft `Tone` is emitted as `Cmd::Apply { tone, preview: true }`; obsolete drafts are coalesced | `ezeyes::ui::tests::slider_burst_coalesces_to_latest_on_debounce` |
| AC5 | US3 | An active draft change awaiting debounce | `Msg::SliderReleased` arrives | Cancels pending debounce and immediately emits `Cmd::Apply { tone, preview: false }` on the reliable committed path | `ezeyes::ui::tests::slider_release_commits_immediately` |
| AC6 | US2 | `State` with `enabled = true` and applied `Preset::Night` | `update` receives `Msg::SetEnabled(false)`, then `Msg::SetEnabled(true)` | Disabling emits `Cmd::Restore` and keeps selected preset intact; re-enabling emits `Cmd::Apply { tone: night, preview: false }` | `ezeyes::ui::tests::toggle_pause_and_resume_preserves_preset` |
| AC7 | US4 | `State` with a pending `Preset::Evening` apply | `update` receives `Msg::WriterApplied { tone, generation }`, then a stale `Msg::WriterApplied` with an older generation | First updates `confirmed = Some(tone)`, clears pending, clears last error; stale confirmation is ignored and leaves `confirmed` unchanged | `ezeyes::ui::tests::confirmed_state_updates_and_ignores_stale_generation` |
| AC8 | US4 | `State` with `confirmed = Some(Preset::Day.tone())` | `update` receives `Msg::WriterFailed { message }` | Keeps `confirmed` at the last known applied tone (never fakes success), clears pending, and exposes a user-readable error string in the view model | `ezeyes::ui::tests::writer_failure_preserves_confirmed_and_shows_error` |
| AC9 | US1 | Pure `State` with settings window closed (`window_open = false`) | `update` receives `Msg::TrayOpenSettings`, then `Msg::WindowClosed` | Open emits `Cmd::OpenWindow` and marks open; close emits `Cmd::CloseWindow` (destroying window framebuffer) without emitting `Cmd::Quit` | `ezeyes::ui::tests::settings_window_opens_and_closes_without_quitting` |
| AC10 | US1 | Pure `State` and tray menu intents | `update` receives `Msg::TrayPreset(p)`, `Msg::TrayTogglePause`, `Msg::TrayQuit` | Emits the exact same committed `Cmd` variants as UI buttons; `Msg::TrayQuit` emits `Cmd::Quit` | `ezeyes::ui::tests::tray_intents_match_ui_commands` |
| AC11 | US4 | Representative UI states (`pending`, `applied`, `paused`, `unavailable`, `failed`) | Calling `view_model(&state)` and comparing against `insta` snapshots | Normalized view-model snapshots match checked-in expectations with zero handles, paths, wall-clock values, or pixels | `ezeyes::ui::tests::view_model_snapshots` |
| AC12 | US3 | Single-writer worker (`worker::run` generic over `Gamma` + `Clock`) with `FakeGamma` and `FakeClock` | Flooding the preview slot while sending a committed preset and then `Shutdown` | Bounded channels never block unboundedly; previews coalesce to latest-wins; committed apply and `Shutdown` are never starved; worker restores all displays and exits cleanly | `ezeyes::worker::tests::preview_flood_does_not_starve_commit_or_shutdown` |
| AC13 | US5 | Single-writer worker owning `Engine<FakeGamma, FakeClock>` with modified displays | `Shutdown` command is sent, or writer scope unwinds during a test panic (`catch_unwind`) | Explicit `Shutdown` cancels pending work, calls `engine.shutdown()`, and restores original ramps; unwind restores via `Engine::drop` without panicking | `ezeyes::worker::tests::shutdown_and_unwind_restore_original_gamma` |
| AC14 | US5 | Process startup with single-instance lock already held | Second `ezeyes` process starts | Detects existing instance via `single-instance`, logs/returns cleanly without touching gamma or opening a second writer | `ezeyes::smoke::single_instance_blocks_second_process` (`#[ignore = "needs display"]` if GUI loop interferes; otherwise automated) |
| AC15 | US5 | Compiled Windows release/debug `ezeyes` binary | Launched interactively on Windows with a connected SDR display | Daemon starts with no startup window, shows tray icon with menu (presets, pause/resume, open settings, quit), opens/closes settings window, previews/applies slider changes, and restores gamma on Quit | Manual/opt-in `app/tests/smoke.rs` (`#[ignore = "needs display"]`) |
| AC16 | US6 | External caller (future F007 scheduler/config) providing an initial `Tone` + `enabled` state and an external `Msg::ExternalTone(tone)` intent | Passed to `State::new` and `update` | Applies via the same committed `Cmd::Apply` path without adding TOML, schedule logic, or speculative traits to F008 | `ezeyes::ui::tests::external_tone_seam_applies_via_committed_path` |
| AC17 | US1 | Workspace build and lint gates | `just check-all` (fmt, clippy `-D warnings`, deterministic tests, file-size, architecture) | Exits 0 with zero `unwrap`/`expect`/`panic`/`indexing_slicing` in production code and every `.rs` file ≤ 300 lines | `just check-all` |

## Out of scope

- Config persistence (`TOML`, `directories`, `serde`), schedule calculation, solar elevation, and DST/timezone handling (F007, implemented in parallel).
- Autostart registration (`auto-launch`).
- Linux (X11/Wayland) and macOS tray/window smoke verification and native gamma wiring (F004–F006).
- HDR / `MHC2` ICC profiles and `GdiIccGammaRange` registry reads/writes (never modify `HKLM` automatically).
- IPC from a second launched instance to focus the existing instance's settings window.
- `--reset` CLI recovery flag (follow-up if needed after F008).
- Pixel-level screenshot tests.

## Notes

- **Windows first, minimal wiring:** On `#[cfg(target_os = "windows")]`, `main.rs` selects `ezeyes_platform::WindowsGamma`. On non-Windows targets, `main.rs` compiles cleanly with a minimal unsupported-backend stub or error message until F004–F006 land (keeping cross-platform CI green).
- **Dependencies in `app/Cargo.toml` (per [platform-apis.md](../research/platform-apis.md)):**
  - `iced = { version = "0.14", default-features = false, features = ["tiny-skia"] }` (add only the exact minimal feature flags required by `daemon`, `slider`, `button`, `toggler`, `text`, `column`, `row`, `subscription`, and `window`).
  - `tray-icon = "0.28"` (re-exports `muda` or pair with `muda = "0.22"`).
  - `single-instance = "0.3"`.
  - Verify licenses against `deny.toml` (`cargo deny check`); document the expected transitive `windows-sys` duplicate-version warning if triggered by `tray-icon`/`muda` alongside `windows`.
- **Single-writer & backpressure ([concurrency.md](../concurrency.md)):**
  - One dedicated writer thread owns `Engine<G, C>`. No direct gamma writes from Iced callbacks, tray callbacks, or the panic hook.
  - Replaceable preview slot: `Arc<(Mutex<Option<(u64, Tone)>>, Condvar)>` (capacity 1, latest-wins) or a bounded-1 slot so dragging cannot saturate or block the UI.
  - Reliable command channel: bounded `std::sync::mpsc::sync_channel` (e.g., capacity 16) for committed `Apply`, `Restore`, and `Shutdown`, paired with an `AtomicBool` shutdown flag so `Shutdown` is checked with priority before any preview.
  - Debounce interval: **40 ms** initial default (`const DEBOUNCE: Duration = Duration::from_millis(40)`), driven via Iced subscription/timer (no busy loops, no `sleep` in `update`).
- **Restoration & panic hook ([error-handling.md](../error-handling.md#restoration-protocol)):**
  - `main.rs` installs a chained `std::panic::set_hook` that sets the shared shutdown flag, wakes the writer condvar, logs the panic to stderr, and invokes the previous hook — zero reentrant locks or direct gamma calls inside the hook.
  - Writer thread restores via `engine.shutdown()` on explicit quit/signal and via `Engine::drop` during unwinding (`panic = "unwind"`).
  - Release builds may use `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`.
- **Minimal module layout in `app/src/` (each ≤ 300 lines, ~50 lines/fn):**
  - `main.rs` — composition root: `single-instance`, panic hook, worker spawn, `iced::daemon` entry, orderly shutdown + join.
  - `ui.rs` — pure Elm `State`, `Msg`, `Cmd`, `ViewModel`, `update`, `view_model`, and deterministic unit/snapshot tests.
  - `view.rs` — declarative Iced `view` widgets (no business logic) and window/debounce subscriptions.
  - `tray.rs` — `tray-icon`/`muda` menu construction and event bridge into `Msg` (no polling timer).
  - `worker.rs` — single-writer thread loop generic over `Gamma` + `Clock`, replaceable preview slot, bounded reliable channel, shutdown confirmation, and deterministic unit tests.
- **Minimal F007 seam:** `State::new(initial_tone: Tone, enabled: bool)` and `Msg::ExternalTone(Tone)` let F007 load persisted config and send scheduled transitions through the exact same `update` -> `Cmd::Apply` flow later. No config/schedule types or traits are introduced in F008.
- **Links:** [architecture.md](../architecture.md), [concurrency.md](../concurrency.md), [error-handling.md](../error-handling.md), [testing.md](../testing.md), [platform-apis.md](../research/platform-apis.md), [f001-presets.md](f001-presets.md), [f002-gamma-engine.md](f002-gamma-engine.md), [f003-windows-gamma.md](f003-windows-gamma.md).
