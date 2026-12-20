# F005: Wayland gamma backend (`wlr-gamma-control-unstable-v1`)

Feature: [F005](../features.json) · Status: approved ([review-0015](../qa/review-0015-f005-spec.md))

## User stories

- **US1.** As a Wayland user on a wlroots compositor (Sway, Hyprland, Wayfire, River), I want `ezeyes` to enumerate my connected outputs and apply validated gamma ramps per output, so that each monitor receives accurate blue-light filtering.
- **US2.** As a Wayland user on a compositor without `wlr-gamma-control-unstable-v1` (such as GNOME/Mutter or KDE Plasma/KWin), I want `ezeyes` to report `Error::Unsupported` cleanly, so that the app fails gracefully without claiming control it does not have.
- **US3.** As a desktop user, I want exclusive-control failures (for example, `wlsunset` or `gammastep` already owning gamma), unknown output ids, and invalid ramps rejected cleanly without altering display state, so that errors stay recoverable.
- **US4.** As a desktop user, I want original display calibration restored cleanly and idempotently when restoring a display or dropping the backend, so that my screens return to their baseline automatically.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US2 | A Wayland registry that does not advertise `zwlr_gamma_control_manager_v1` (e.g., GNOME/Mutter, KDE/KWin) | Connecting and querying capability or calling `displays()` | Returns `Err(Error::Unsupported)` without panicking | `ezeyes_platform::wayland::tests::missing_manager_is_unsupported`; `wayland_hw::wayland_unsupported_compositor_reports_unsupported` (`#[ignore]`) |
| AC2 | US1 | One or more connected `wl_output` globals exposed by a wlroots compositor | Calling `displays()` | Returns unique, deterministically sorted per-output `u32` ids derived from the Wayland global name, excluding failed outputs | `ezeyes_platform::wayland::tests::display_ids_are_unique_and_sorted`; `wayland_hw::wayland_contract_on_wlroots` (`#[ignore]`) |
| AC3 | US1 | A valid `Ramp` matching an output's negotiated `gamma_size` | Encoding the ramp for `set_gamma(fd)` | Produces exact native-endian bytes of length `3 * gamma_size * size_of::<u16>()` in `R`, `G`, `B` channel order | `ezeyes_platform::wayland::tests::encode_ramp_matches_protocol_layout` |
| AC4 | US3 | A ramp with length `!= gamma_size`, ragged channel lengths, or length `< 2` | Validating or calling `apply(id, &ramp)` | Returns `Err(Error::BadRamp)` without writing bytes or issuing `set_gamma` | `ezeyes_platform::wayland::tests::validate_ramp_rejects_mismatch_and_ragged` |
| AC5 | US3 | An output id not present in the connected outputs table | Calling `apply(id, &ramp)` or `restore(id)` | Returns `Err(Error::NoDisplay)` without issuing a protocol request | `ezeyes_platform::wayland::tests::unknown_output_returns_no_display` |
| AC6 | US3 | A `zwlr_gamma_control_v1` receives a `failed` event (exclusive-control conflict or driver rejection) | Handling the event or calling `apply(id, &ramp)` on that output | Marks the output control failed/unavailable, drops the proxy, returns `Err(Error::Unsupported)` without panicking, and leaves other healthy outputs usable | `ezeyes_platform::wayland::tests::failed_event_marks_output_unavailable` |
| AC7 | US4 | An output with an active `zwlr_gamma_control_v1` proxy | Calling `restore(id)` once or repeatedly | Destroys the proxy (compositor resets gamma to baseline) and returns `Ok(())`; subsequent `apply(id, &ramp)` re-acquires control | `ezeyes_platform::wayland::tests::restore_is_idempotent_and_clears_control`; `wayland_hw::wayland_contract_on_wlroots` (`#[ignore]`) |
| AC8 | US4 | A `WaylandGamma` holding active `zwlr_gamma_control_v1` proxies | Dropping the backend (normal exit or unwind under `panic = "unwind"`) | Destroys all active proxies without panicking so the compositor resets gamma automatically | `wayland_hw::wayland_restore_on_drop` (`#[ignore]`) |
| AC9 | US1 | A supported wlroots session with a connected display and negotiated `gamma_size` | Running `ezeyes_core::testing::contract(&mut backend, len)` | All shared `Gamma` contract assertions pass | `wayland_hw::wayland_contract_on_wlroots` (`#[ignore]`) |

## Out of scope

- GNOME (`org.gnome.SettingsDaemon.Color`) and KDE Plasma 6 (`org.kde.KWin.NightLight`) D-Bus Night Light integration.
- Runtime X11 vs Wayland backend selection (`F008`).
- Changes to `x11.rs`, `macos.rs`, `windows.rs`, or `ezeyes-core`.
- Cross-thread sharing (`WaylandGamma` follows the single-writer contract).
- Automatic reconnection after compositor socket loss or dedicated hotplug watcher thread.
- HDR / color management protocols (`wp-color-management-v1`, etc.).

## Notes

- **Sources:** [platform-apis.md](../research/platform-apis.md) §2.3 (`wlr-gamma-control-unstable-v1`), [error-handling.md](../error-handling.md#restoration-protocol), [testing.md](../testing.md).
- **Dependencies (Linux-only target table in `crates/ezeyes-platform/Cargo.toml`):** `wayland-client` (`0.31.x`, pure Rust, no `system` feature / no system `libwayland`) and `wayland-protocols-wlr` (`0.3.x`, `client` feature).
- **Safety and constraints:** Zero `unsafe` code (`workspace.lints.rust.unsafe_code = "deny"`), no `unwrap`/`expect`/`panic`/unchecked indexing, max 300 lines in `wayland.rs` and ~50 lines per function.
- **Owned files:** `crates/ezeyes-platform/src/wayland.rs`, minimal `#[cfg(target_os = "linux")]` line(s) in `crates/ezeyes-platform/src/lib.rs`, Linux-scoped deps in `crates/ezeyes-platform/Cargo.toml`, and `crates/ezeyes-platform/tests/wayland_hw.rs` for `#[ignore = "needs display"]` hardware tests.
- **Private helpers (F5-01):** State helpers tested by deterministic unit tests remain concrete and private inside `wayland.rs` (no speculative public trait).
- **Verification:** Deterministic unit tests for pure state/encoding helpers; `cargo check --locked -p ezeyes-platform --target x86_64-unknown-linux-gnu` and `cargo clippy --locked -p ezeyes-platform --target x86_64-unknown-linux-gnu --all-targets -- -D warnings`; opt-in `#[ignore = "needs display"]` hardware tests recorded per supported/unsupported compositor matrix.
