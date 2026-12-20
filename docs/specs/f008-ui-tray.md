# f008: Windows Iced daemon UI, system tray, single instance, and safe shutdown

Feature: [F008](../features.json) · Status: approved

## User stories

- **US1.** As a Windows user, I want a lightweight background app (`iced::daemon` with `tiny-skia`) and a system tray icon with menu items for presets, pause/resume, open settings, and quit, so that I can control the filter with minimal idle memory and without keeping a window open.
- **US2.** As a Windows user, I want a small settings window with Day/Evening/Night/Late night buttons, custom Kelvin (`1000..=6500 K`) and brightness (`0.15..=1.00`) sliders, and an on/off toggle, so that I can tune the screen quickly and comfortably.
- **US3.** As a Windows user, I want slider drags debounced and backpressured with latest-wins semantics while preset, toggle, release, and quit intents use a reliable non-starvable path, so that dragging feels responsive and never queues stale writes or blocks shutdown.
- **US4.** As a Windows user, I want the UI to show the **confirmed applied state** (active tone/preset, enabled/paused, pending status, and readable errors), so that I always know what is actually applied to my displays.
- **US5.** As a Windows user, I want only one instance of `ezeyes` to run at a time, and I want both normal quit and panics to restore my original gamma calibration cleanly, so that conflicting writers never fight and my screen is never left tinted.
- **US6.** As a Windows user, I want my persisted F007 `Config` loaded at startup, the `Schedule` to drive automatic tone when enabled, and changes saved automatically, so that my preferences persist across restarts.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US2 | Pure `State::new(config)` with `enabled = true` and `Preset::Day` | `update(state, Msg::SelectPreset(preset))` runs for each of `Day`, `Evening`, `Night`, `LateNight` | Updates pending target to `preset.tone()`, keeps `confirmed` unchanged until writer confirms, sets `enabled = true`, and emits `Cmd::Apply { tone, preview: false }` and `Cmd::SaveConfig` | `ezeyes::ui::tests::preset_selection_emits_committed_apply` |
| AC2 | US2 | Valid or invalid custom Kelvin (`1000..=6500`) and brightness (`0.15..=1.00`, non-finite, out-of-range) | `update` receives `Msg::KelvinChanged(k)` or `Msg::BrightnessChanged(b)` | Valid input updates draft controls via `Tone::new`, sets `Preset::Custom`, and emits `Cmd::SchedulePreview` (~40 ms debounce); invalid input never panics, preserves last valid draft, and never emits an invalid `Tone` | `ezeyes::ui::tests::slider_bounds_and_debounce_schedule` |
| AC3 | US3 | A rapid burst of slider changes before the debounce deadline elapses | `Msg::KelvinChanged` fires multiple times, then `Msg::DebounceFired` fires once (controlled sequence, no sleeps) | Only the latest draft `Tone` is emitted as `Cmd::Apply { tone, preview: true }`; obsolete drafts are coalesced | `ezeyes::ui::tests::slider_burst_coalesces_to_latest_on_debounce` |
| AC4 | US3 | An active draft change awaiting debounce | `Msg::SliderReleased` arrives | Cancels pending debounce and immediately emits `Cmd::Apply { tone, preview: false }` and `Cmd::SaveConfig` on the reliable committed path | `ezeyes::ui::tests::slider_release_commits_immediately` |
| AC5 | US2 | `State` with `enabled = true` and applied `Preset::Night` | `update` receives `Msg::SetEnabled(false)`, then `Msg::SetEnabled(true)` | Disabling emits `Cmd::Restore` and `Cmd::SaveConfig` keeping selected preset intact; re-enabling emits `Cmd::Apply { tone: night, preview: false }` and `Cmd::SaveConfig` | `ezeyes::ui::tests::toggle_pause_and_resume_preserves_preset` |
| AC6 | US4 | `State` with a pending `Preset::Evening` apply | `update` receives `Msg::WriterApplied { tone, generation }`, then a stale `Msg::WriterApplied` with an older generation | First updates `confirmed = Some(tone)`, clears pending, clears last error; stale confirmation is ignored and leaves `confirmed` unchanged | `ezeyes::ui::tests::confirmed_state_updates_and_ignores_stale_generation` |
| AC7 | US4 | `State` with `confirmed = Some(Preset::Day.tone())` | `update` receives `Msg::WriterFailed { message }` | Keeps `confirmed` at the last known applied tone (never fakes success), clears pending, and exposes a user-readable error string in the view model | `ezeyes::ui::tests::writer_failure_preserves_confirmed_and_shows_error` |
| AC8 | US1 | Pure `State` with settings window closed (`window_open = false`) | `update` receives `Msg::TrayOpenSettings`, `Msg::WindowClosed`, `Msg::TrayPreset(p)`, `Msg::TrayTogglePause`, and `Msg::TrayQuit` | Open emits `Cmd::OpenWindow`, close emits `Cmd::CloseWindow` without quitting, tray preset/pause emit the exact same committed `Cmd` variants as UI buttons, and `Msg::TrayQuit` emits `Cmd::Quit` | `ezeyes::ui::tests::window_and_tray_intents_match_ui_commands` |
| AC9 | US4 | Representative UI states (`pending`, `applied`, `paused`, `unavailable`, `failed`) | Calling `view_model(&state)` and comparing against `insta` snapshots | Normalized view-model snapshots match checked-in expectations with zero handles, paths, wall-clock values, or pixels | `ezeyes::ui::tests::view_model_snapshots` |
| AC10 | US3 | Single-writer worker (`worker::run` generic over `Gamma` + `Clock`) with `FakeGamma` and `FakeClock` | Flooding the preview slot while sending a committed preset and then `Shutdown` | Bounded channels never block unboundedly; previews coalesce to latest-wins; committed apply and `Shutdown` are never starved; worker restores all displays and exits cleanly | `ezeyes::worker::tests::preview_flood_does_not_starve_commit_or_shutdown` |
| AC11 | US5 | Single-writer worker owning `Engine<FakeGamma, FakeClock>` with modified displays | `Shutdown` command is sent, or writer scope unwinds during a test panic (`catch_unwind`) | Explicit `Shutdown` cancels pending work, calls `engine.shutdown()`, and restores original ramps; unwind restores via `Engine::drop` without panicking | `ezeyes::worker::tests::shutdown_and_unwind_restore_original_gamma` |
| AC12 | US5 | Process startup with single-instance lock already held | Second `ezeyes` process starts | Detects existing instance via `single-instance`, exits cleanly without touching gamma or opening a second writer | `ezeyes::smoke::single_instance_blocks_second_process` (`#[ignore = "needs display"]`) |
| AC13 | US5 | Compiled Windows release/debug `ezeyes` binary | Launched interactively on Windows with a connected SDR display | Daemon starts with no startup window, shows tray icon with menu (presets, pause/resume, open settings, quit), opens/closes settings window, previews/applies slider changes, and restores gamma on Quit | Manual/opt-in `app/tests/smoke.rs` (`#[ignore = "needs display"]`) |
| AC14 | US6 | F007 `Config` with `enabled = true` and a `Schedule`, plus a `Msg::ScheduleTick { local_secs }` intent | `update` receives `Msg::ScheduleTick` while following schedule vs after manual override or paused | Computes tone from `config.schedule.tone_at_secs(local_secs)` and emits `Cmd::Apply { tone, preview: false }` when enabled and not manually paused/overridden; manual selection overrides until re-enabled or next manual toggle | `ezeyes::ui::tests::schedule_tick_drives_tone_when_enabled` |

## Out of scope

- Autostart registration (`auto-launch`).
- Linux (X11/Wayland) and macOS tray/window smoke verification and native gamma wiring (F004–F006).
- HDR / `MHC2` ICC profiles and `GdiIccGammaRange` registry reads/writes (never modify `HKLM` automatically).
- IPC from a second launched instance to focus the existing instance's settings window.
- `--reset` CLI recovery flag (follow-up if needed after F008).
- Pixel-level screenshot tests.

## Notes

- **Review edits applied ([review-0018](../qa/review-0018-f008-spec.md)):**
  - `F8-01`: merged old AC2+AC3 (`AC2`), merged old AC9+AC10 (`AC8`), dropped old `AC17` (covered by DoD `just check-all`).
  - `F8-02`: integrated parallel F007 (`app/src/lib.rs` exports `config`, `ui`, `worker`; `ezeyes_core::Schedule` drives automatic tone when enabled; `Config` is loaded at startup and saved on change).
  - `F8-03`: `AC12` is marked `#[ignore = "needs display"]` so `just deterministic` stays flake-free.
- **Windows first, minimal wiring:** On `#[cfg(target_os = "windows")]`, `main.rs` selects `ezeyes_platform::WindowsGamma`. On non-Windows targets, `main.rs` compiles cleanly with a minimal unsupported-backend notice until F004–F006 land.
- **Dependencies in `app/Cargo.toml`:**
  - `iced = { version = "0.14", default-features = false, features = ["tiny-skia", "tokio", "smol"? -> minimal executor] }` (exact minimal features verified at build time).
  - `tray-icon = "0.28"` (pair with `muda` only if needed; `tray-icon` re-exports `muda`).
  - `single-instance = "0.3"`.
  - Keep binary small: no `wgpu`, no `image`, no `debug`, no `svg`.
- **Single-writer & backpressure ([concurrency.md](../concurrency.md)):**
  - One dedicated writer thread owns `Engine<G, C>`. No direct gamma writes from Iced callbacks, tray callbacks, or the panic hook.
  - Replaceable preview slot: `Arc<(Mutex<Option<(u64, Tone)>>, Condvar)>` (capacity 1, latest-wins).
  - Reliable command channel: bounded `std::sync::mpsc::sync_channel(16)` for committed `Apply`, `Restore`, and `Shutdown`, paired with an `AtomicBool` shutdown flag checked with priority before any preview.
  - Debounce interval: **40 ms** (`DEBOUNCE = Duration::from_millis(40)`), driven via Iced subscription/task (no busy loops, no `sleep` in `update`).
- **Restoration & panic hook ([error-handling.md](../error-handling.md#restoration-protocol)):**
  - `main.rs` installs a chained `std::panic::set_hook` that sets the shared shutdown flag, wakes the writer condvar, logs the panic to stderr, and invokes the previous hook — zero reentrant locks or direct gamma calls inside the hook.
  - Writer thread restores via `engine.shutdown()` on explicit quit and via `Engine::drop` during unwinding (`panic = "unwind"`).
- **Minimal module layout in `app/src/` (each ≤ 300 lines, ~50 lines/fn):**
  - `lib.rs` — exports `config`, `ui`, `worker`.
  - `main.rs` — composition root: `--version` fast path, `single-instance`, panic hook, config load, worker spawn, `iced::daemon` entry, orderly shutdown + join.
  - `ui.rs` — pure Elm `State`, `Msg`, `Cmd`, `ViewModel`, `update`, `view_model`.
  - `view.rs` — declarative Iced `view` widgets (no business logic) and debounce/schedule/tray subscriptions.
  - `tray.rs` — `tray-icon`/`muda` menu construction and event bridge into `Msg` (no polling timer).
  - `worker.rs` — single-writer loop generic over `Gamma` + `Clock`, replaceable preview slot, bounded reliable channel, shutdown confirmation.
- **Links:** [architecture.md](../architecture.md), [concurrency.md](../concurrency.md), [error-handling.md](../error-handling.md), [testing.md](../testing.md), [platform-apis.md](../research/platform-apis.md), [review-0018](../qa/review-0018-f008-spec.md).
