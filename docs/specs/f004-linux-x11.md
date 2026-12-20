# F004: Linux X11 XRandR gamma backend

Feature: [F004](../features.json) · Status: approved

## User stories

- **US1.** As a Linux X11 user, I want `ezeyes` to enumerate my active CRTC displays via XRandR without linking against C X11 libraries, so that each monitor has a unique, stable display id.
- **US2.** As a Linux X11 user, I want the backend to capture each CRTC's original gamma ramp before its first write and validate every ramp before sending it to the X server, so that my calibration is never lost or corrupted.
- **US3.** As a Linux X11 user, I want `restore` to be idempotent and best-effort restoration to run on `Drop`, so that exiting or unwinding reliably restores my exact original calibration.
- **US4.** As a caller of `ezeyes_core::Gamma`, I want X11/XRandR failures mapped cleanly to typed `ezeyes_core::Error` values (`Unsupported`, `NoDisplay`, `BadRamp`), so that unsupported sessions, missing displays, and bad ramps are handled deterministically without panicking.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | A list of CRTC records `(id, output_count, gamma_size)` including disabled (`output_count == 0`), invalid-size (`gamma_size < 2`), unsorted, and duplicate entries | Filtering active CRTC ids | Returns sorted unique `u32` ids for CRTCs with `output_count > 0` and `gamma_size >= 2` | `ezeyes_platform::x11_filter_active_crtcs` |
| AC2 | US2 | A `Ramp` and an expected CRTC gamma size | Validating the ramp for `apply` | Returns `Ok(())` when all three channels have length equal to `expected_len` and `>= 2`; returns `Err(Error::BadRamp)` for ragged channels, `expected_len < 2`, or length mismatch without performing any write | `ezeyes_platform::x11_validate_ramp_checks_shape_and_length` |
| AC3 | US2 | Raw `r`, `g`, `b` `Vec<u16>` channels returned by `RRGetCrtcGamma` and an expected CRTC gamma size | Converting reply channels into a captured `Ramp` | Returns `Ok(Ramp)` when all channels match `expected_len` and `>= 2`; returns `Err(Error::BadRamp)` on length mismatch or degenerate size | `ezeyes_platform::x11_ramp_from_channels_validates_reply` |
| AC4 | US4 | X11/XRandR failure conditions (connection failure, missing/too-old RandR extension, unknown/inactive CRTC id, bad gamma size/length) | Mapping backend errors to `ezeyes_core::Error` | Connection/extension failures map to `Error::Unsupported`, unknown/inactive CRTC maps to `Error::NoDisplay`, and invalid gamma size/length maps to `Error::BadRamp` | `ezeyes_platform::x11_error_mapping` |
| AC5 | US1, US2, US3, US4 | A live Linux X11 session with XRandR >= 1.3 and at least one active CRTC | Running `X11Gamma::connect()` and `ezeyes_core::testing::contract(&mut backend, len)` | Returns unique CRTC ids, captures the original ramp on first `apply`, restores idempotently on repeated `restore`, returns `Err(Error::NoDisplay)` for unknown ids, and returns `Err(Error::BadRamp)` for wrong-length or ragged ramps without altering the display | `ezeyes_platform::x11_contract` (`#[ignore = "needs display"]`) |
| AC6 | US3 | A Linux X11 session where a CRTC has a non-linear or baseline ramp captured before first `apply` | Applying a dimmed ramp, calling `restore` twice, then dropping `X11Gamma` | Both `restore` calls succeed and readback matches the exact original captured ramp; `Drop` performs best-effort restore of captured CRTCs without panicking | `ezeyes_platform::x11_contract` (`#[ignore = "needs display"]`) |
| AC7 | US1 | The `x86_64-unknown-linux-gnu` target on a non-Linux development host | Running `cargo check --target x86_64-unknown-linux-gnu` and `cargo clippy --target x86_64-unknown-linux-gnu --all-targets -- -D warnings` | Compiles cleanly with zero warnings, zero `unsafe` code, and no `unwrap`/`expect`/`panic` | `cargo check/clippy --target x86_64-unknown-linux-gnu` |

## Out of scope

- Wayland backends (`wlr-gamma-control-unstable-v1`, GNOME/KDE D-Bus) — tracked in F005.
- XRandR hotplug event loop (`ScreenChangeNotify` / `CrtcChangeNotify`) and power/sleep listeners — future enhancement.
- Single-writer coordination, debouncing, and panic hook wiring — tracked in F002/F008.
- CLI `--reset` recovery flag — tracked in F008.
- Changes to `crates/ezeyes-core` or `windows.rs` (parallel F003 work).

## Notes

- **Dependency:** Pure-Rust `x11rb` (`0.14.0`, feature `randr`) under `[target.'cfg(target_os = "linux")'.dependencies]` in `crates/ezeyes-platform/Cargo.toml`. No C linkage (`libX11`/`libXrandr`) and zero `unsafe` code.
- **File ownership:** Implementation lives in `crates/ezeyes-platform/src/x11.rs` (with a minimal `#[cfg(target_os = "linux")] pub mod x11;` line in `crates/ezeyes-platform/src/lib.rs`) and opt-in hardware test in `crates/ezeyes-platform/tests/x11_contract.rs`. Keep files <= 300 lines and functions ~50 lines.
- **Protocol details (per [platform-apis.md](../research/platform-apis.md) §2.2):**
  - Uses `RRQueryVersion` (require RandR >= 1.3), `RRGetScreenResourcesCurrent`, `RRGetCrtcInfo`, `RRGetCrtcGammaSize`, `RRGetCrtcGamma`, and `RRSetCrtcGamma`.
  - Per-CRTC `u32` id directly represents the XRandR `Crtc` XID.
  - First `apply(id, ramp)` validates `ramp`, queries CRTC gamma size, captures original ramp via `RRGetCrtcGamma`, validates and stores it in `originals: BTreeMap<u32, Ramp>`, and only then calls `RRSetCrtcGamma`. If capture fails, the CRTC is not modified.
  - `restore(id)` re-applies the stored snapshot if present (retaining it for idempotence). If `id` was never captured, it checks whether `id` is currently an active CRTC (`Ok(())` if yes, `Err(Error::NoDisplay)` if not).
  - `Drop` attempts to restore all captured CRTCs ignoring errors without panicking (per [error-handling.md](../error-handling.md#restoration-protocol)).
- **Verification on non-Linux hosts:** Pure helper tests compile and can be verified on Linux CI; on this Windows host, compilation and lints are verified with `--target x86_64-unknown-linux-gnu`.
- **Note on `ezeyes_core::Error`:** `Gamma` returns `Error::{NoDisplay, BadRamp, Unsupported}`. Internal error mapping helper uses a small local enum or `x11rb` reply error categories so error mapping stays pure and deterministically testable without an X server.
