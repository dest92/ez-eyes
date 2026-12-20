# f003: Windows gamma backend

Feature: [F003](../features.json) · Status: draft

## User stories

- **US1.** As a Windows user, I want `ezeyes` to enumerate my connected displays with stable, unique IDs, so that gamma changes target the intended monitor.
- **US2.** As a Windows user, I want ramp data validated strictly for Win32 GDI's 256-entry RGB table format before any OS call, so that malformed or mismatched ramps are rejected safely without altering my display.
- **US3.** As a Windows user, I want my original display calibration captured before the first write and restored idempotently on demand or drop, so that I can return to my exact baseline at any time.
- **US4.** As a maintainer, I want all Win32 `unsafe` FFI isolated in a single small module with compiler-enforced `SAFETY` comments and typed error mapping, so that platform failures never panic and remain auditable.
- **US5.** As a QA engineer, I want `WindowsGamma` verified against `ezeyes_core::testing::contract` via opt-in hardware tests (accounting for stock Windows' ~3400 K `GdiIccGammaRange` heuristic), so that real-display behavior is proven separately from the deterministic suite.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | Raw monitor device names (including duplicates and order changes) | Pure ID assignment helper runs | Deduplicates names, produces unique `u32` IDs, preserves IDs for still-connected devices, and drops disconnected ones | `ezeyes_platform::windows::tests::display_ids_assign_unique_stable` |
| AC2 | US2 | A valid `Ramp` with 256 entries per channel | Converted to GDI format and back | Round-trips losslessly to `[[u16; 256]; 3]` and back to the exact `Ramp` | `ezeyes_platform::windows::tests::ramp_raw_roundtrip` |
| AC3 | US2 | A `Ramp` whose length is not 256 (e.g., 2, 128, 257, 1024) | Pure conversion `ramp_to_raw(&ramp)` runs (also invoked before any OS call in `apply`) | Returns `Err(Error::BadRamp)` | `ezeyes_platform::windows::tests::ramp_rejects_wrong_length` |
| AC4 | US2 | A ragged `Ramp` with mismatched channel lengths (e.g., `r=256, g=256, b=255`) | Pure conversion `ramp_to_raw(&ramp)` runs (also invoked before any OS call in `apply`) | Returns `Err(Error::BadRamp)` | `ezeyes_platform::windows::tests::ramp_rejects_ragged_channels` |
| AC5 | US3 | A real connected Windows SDR display | First `apply` runs, then `restore` runs twice | First `apply` captures the original ramp via `GetDeviceGammaRamp` before `SetDeviceGammaRamp` (aborting with `Err(Error::Unsupported)` and zero writes if capture fails); subsequent `apply` calls keep the original baseline; repeated `restore` calls succeed idempotently | `windows_hw::contract_passes` (`#[ignore = "needs display"]`) |
| AC6 | US3 | A real connected Windows SDR display with a stock OS (without `GdiIccGammaRange` registry unlock) | A mild ramp (e.g., small blue-channel reduction) is applied, read back, and restored | Native readback confirms the mild ramp took effect, and after `restore` matches the pre-apply baseline exactly | `ezeyes_platform::windows::tests::mild_ramp_roundtrip_restores_original` (`#[ignore = "needs display"]`) |
| AC7 | US3 | An unknown display ID not returned by `displays()` | `apply(missing, &ramp)` or `restore(missing)` is called | Returns `Err(Error::NoDisplay)` with zero native calls | `ezeyes_platform::windows::tests::unknown_display_returns_no_display` |
| AC8 | US4 | `WindowsGamma` with a `Drop` implementation | Dropped after applying to one or more displays | Performs best-effort idempotent restore of every captured display without panicking, ignoring native errors | Code review + `ezeyes_platform::windows::tests::mild_ramp_roundtrip_restores_original` (`#[ignore = "needs display"]`) |
| AC9 | US4 | Any Win32 call failure (`EnumDisplayMonitors`, `CreateDCW`, `GetDeviceGammaRamp`, `SetDeviceGammaRamp`, including ~3400 K `GdiIccGammaRange` rejection) | Called during `displays()`, `apply()`, or `restore()` | Maps to `Err(Error::Unsupported)` with no `unwrap`/`expect`/`panic`/unchecked indexing; acquired `HDC` handles are released via RAII `DcGuard` on every path | Code review + `cargo clippy --locked -p ezeyes-platform --all-targets -- -D warnings` |
| AC10 | US4 | `crates/ezeyes-platform/src/windows_gdi.rs` | Linted with `cargo clippy --all-targets -- -D warnings` | `#[allow(unsafe_code)]` appears only in `src/windows_gdi.rs`, and `#[deny(clippy::undocumented_unsafe_blocks)]` enforces a `// SAFETY:` comment on every `unsafe` block | `cargo clippy --locked -p ezeyes-platform --all-targets -- -D warnings` |
| AC11 | US5 | A real Windows session with an SDR display (`GdiIccGammaRange = 256` if stock heuristic rejects `dim.b /= 2`) | `cargo test --locked -p ezeyes-platform --test windows_hw contract_passes -- --ignored --test-threads=1` | `ezeyes_core::testing::contract(&mut backend, 256)` returns `Ok(())` | `windows_hw::contract_passes` (`#[ignore = "needs display"]`) |
| AC12 | US5 | Headless/default test run without display | `cargo test --locked -p ezeyes-platform` | All deterministic unit tests pass; hardware tests are ignored by default | `cargo test --locked -p ezeyes-platform` |

## Out of scope

- Editing `crates/ezeyes-core` or `app/` (owned by other work).
- HDR / Advanced Color (ACM) detection via `DisplayConfig` and `MHC2` ICC profiles (Phase 2 per research).
- Read-only detection or modification of `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ICM\GdiIccGammaRange` (tracked as follow-up work; `ezeyes` must never modify `HKLM` automatically).
- Power/session/topology event listeners (`WM_POWERBROADCAST`, `WM_DISPLAYCHANGE`).
- Linux (X11/Wayland) and macOS backends (`F004`–`F006`).
- Software resampling for non-256 ramp lengths (Win32 GDI strictly uses 256 `u16` entries per channel).

## Requests

Requests for `ezeyes-core` (not edited here):

- None required to complete `F003`.
- **Alignment with `F001` (F3-04):** Once `F001` encapsulates `Ramp`'s `r`/`g`/`b` fields behind `Ramp::new` and `r()`/`g()`/`b()` slice accessors, `windows.rs` will rebase onto those accessors (and use any `testing` helper for constructing ragged ramps in unit tests). Until then, `windows.rs` accesses `ramp.r`, `ramp.g`, `ramp.b` minimally inside `ramp_to_raw`.
- Optional future enhancement: consider adding an `Error` variant (e.g., `Backend` / `Io`) that preserves native OS error codes so platform failures (such as `GdiIccGammaRange` rejection) can be distinguished from capability absence (`Error::Unsupported`).

## Notes

- **Deterministic test isolation (F3-02):** To avoid speculative traits or `pub(crate)` generic seams, `windows.rs` keeps a small, pure, private conversion/validation and ID-assignment layer (`ramp_to_raw`, `raw_to_ramp`, `sync_displays`) tested deterministically with unit tests and zero display dependency. All Win32 calls live in one thin module (`windows_gdi.rs`) exercised by opt-in `#[ignore = "needs display"]` hardware tests in `tests/windows_hw.rs`. We deliberately do not claim deterministic unit coverage of FFI call ordering or OS failure injection.
- **~3400 K `GdiIccGammaRange` caveat (F3-03a):** Stock Windows enforces a range heuristic in `SetDeviceGammaRamp` that may return `FALSE` for steep reductions (below ~3400 K or dimmed presets) unless `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ICM\GdiIccGammaRange` is set to `REG_DWORD 256` (requires admin + sign out/in or reboot). `WindowsGamma` maps any `FALSE` return to `Err(Error::Unsupported)` without panicking or modifying the registry. When `app::worker` receives `Error::Unsupported`, it binary-searches for the strongest accepted blend between `Tone::DAY` and the target (6 steps) and reports `limited = true`; the UI offers an explicit UAC-elevated `Unlock full range` action (`ShellExecuteW` with `runas`). Because `ezeyes_core::testing::contract` applies `dim.b /= 2`, `windows_hw::contract_passes` documents this registry requirement if rejected on a stock machine; `ezeyes_platform::windows::tests::mild_ramp_roundtrip_restores_original` validates capture/apply/readback/restore with a mild ramp that passes stock GDI heuristics.
- **`unsafe` enforcement (F3-03b):** `src/windows_gdi.rs` is the sole file with `#[allow(unsafe_code)]` and enables `#[deny(clippy::undocumented_unsafe_blocks)]`, so Clippy enforces `// SAFETY:` comments on every `unsafe` block directly.
- **Crate & files (`crates/ezeyes-platform`):**
  - `Cargo.toml`: add `windows` under `[target.'cfg(target_os = "windows")'.dependencies]` with minimal features only (`Win32_Foundation`, `Win32_Graphics_Gdi`). Verify license compatibility with `deny.toml` (`MIT OR Apache-2.0`).
  - `src/lib.rs`: declare `#[cfg(target_os = "windows")] mod windows;` and `#[cfg(target_os = "windows")] mod windows_gdi;`, re-export `#[cfg(target_os = "windows")] pub use windows::WindowsGamma;`.
  - `src/windows_gdi.rs`: isolated FFI wrapper for `EnumDisplayMonitors`, `GetMonitorInfoW`, `CreateDCW`, `DeleteDC` (via local RAII `DcGuard`), `GetDeviceGammaRamp`, and `SetDeviceGammaRamp`. Defines `pub(crate) type RawRamp = [[u16; 256]; 3];` (1536 bytes).
  - `src/windows.rs`: safe Rust implementing `ezeyes_core::Gamma` on concrete `WindowsGamma`, pure helpers (`ramp_to_raw`, `raw_to_ramp`, `sync_displays`), `BTreeMap<u32, DisplayState>` tracking, idempotent `restore`, and best-effort `Drop`. Calling `apply`/`restore` before `displays()` returns `Err(Error::NoDisplay)`.
  - `tests/windows_hw.rs`: `#![cfg(target_os = "windows")]` opt-in `#[ignore = "needs display"]` hardware tests.
- **Line limits:** Every `.rs` file well under 300 lines; every function ~50 lines or fewer.
- **Links:** [architecture.md](../architecture.md), [error-handling.md](../error-handling.md#restoration-protocol), [testing.md](../testing.md), [platform-apis.md](../research/platform-apis.md).
