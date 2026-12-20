# F006: macOS CoreGraphics gamma backend

Feature: [F006](../features.json) · Status: approved

## User stories

- **US1.** As a macOS user, I want active displays enumerated with unique `CGDirectDisplayID` values, so that gamma adjustments target each connected display independently.
- **US2.** As a macOS user, I want invalid, mismatched, or wrong-length gamma ramps rejected before touching display hardware, so that my displays never receive corrupt transfer tables.
- **US3.** As a macOS user, I want my display's original ColorSync transfer table captured before the first write and converted faithfully between `u16` and normalized `f32`, so that my calibration is preserved while the filter is active.
- **US4.** As a macOS user, I want restoring gamma to be idempotent and safe on drop (with `CGDisplayRestoreColorSyncSettings` fallback), so that exiting or unwinding always restores my original colors.
- **US5.** As a developer maintaining `ezeyes-platform`, I want CoreGraphics error codes mapped deterministically to `ezeyes_core::Error` and all `unsafe` FFI isolated with `// SAFETY:` comments, so that platform failures are typed, auditable, and panic-free.
- **US6.** As a QA engineer on macOS, I want an opt-in hardware contract test that verifies `ezeyes_core::testing::contract` against a real display, so that native behavior is verified without blocking headless CI.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | A list of raw `CGDirectDisplayID` values including duplicates or unsorted order | Running the display list normalizer helper | Returns unique, deterministically sorted display IDs (`Vec<u32>`) | `ezeyes_platform::macos::tests::deduplicate_and_sort_display_ids` |
| AC2 | US2 | Ragged channels (`r.len() != g.len()` or `g.len() != b.len()`), length `< 2`, or length not matching display capacity | Calling the ramp validation helper | Returns `Err(Error::BadRamp)` without modifying state | `ezeyes_platform::macos::tests::validate_ramp_rejects_bad_lengths` |
| AC3 | US2 | A valid ramp with equal channel lengths matching display capacity (`>= 2`) | Calling the ramp validation helper | Returns `Ok(())` | `ezeyes_platform::macos::tests::validate_ramp_accepts_matching_capacity` |
| AC4 | US3 | `u16` channel samples including `0`, mid-scale values, and `u16::MAX` | Converting `u16` slice to `f32` transfer table | Produces finite values in `[0.0, 1.0]` with `0 -> 0.0`, `u16::MAX -> 1.0`, and monotonic order | `ezeyes_platform::macos::tests::u16_to_f32_table_endpoints_and_monotonic` |
| AC5 | US3 | An active display with an uncaptured original table | Calling `apply` twice with different ramps | First `apply` captures original via `CGGetDisplayTransferByTable` before writing; second `apply` preserves the original snapshot without overwriting it | `ezeyes_platform::macos::tests::capture_once_preserves_original_snapshot` |
| AC6 | US4 | A display with a captured original table, an untouched active display, or an unknown display id | Calling `restore(id)` (including repeated calls) | Captured display restores original and repeated calls stay `Ok(())`; untouched active display returns `Ok(())`; unknown id returns `Err(Error::NoDisplay)` | `ezeyes_platform::macos::tests::restore_is_idempotent_and_checks_display` |
| AC7 | US4 | CoreGraphics returns non-zero `CGError` codes (e.g., invalid display/range/failure) | Mapping the status code to `ezeyes_core::Error` | Maps invalid display codes to `Error::NoDisplay`, range/length codes to `Error::BadRamp`, and other failures to `Error::Unsupported` | `ezeyes_platform::macos::tests::map_cg_error_codes` |
| AC8 | US5 | A real `MacosGamma` backend on macOS | Calling `Drop` after one or more displays were modified | Attempts per-display restoration of captured tables and falls back to `CGDisplayRestoreColorSyncSettings()` if any per-display restore fails, without panicking | `macos_contract::drop_restores_modified_displays` |
| AC9 | US6 | A macOS session with a connected display | Running the opt-in hardware contract test (`#[ignore = "needs display"]`) | Passes `ezeyes_core::testing::contract(&mut backend, capacity)` and leaves the display restored | `macos_contract::macos_gamma_contract` |

## Out of scope

- HDR / reference mode detection and automatic pausing on Liquid Retina XDR / Studio Display (follow-up enhancement after core SDR contract).
- Display reconfiguration callback (`CGDisplayRegisterReconfigurationCallback`) and sleep/wake observers (handled at higher lifecycle layer).
- Single-writer coordinator, scheduler, GUI, tray, and panic hook (F002, F007, F008).
- Windows (`windows.rs`) and Linux (`x11.rs`, `wayland.rs`) backends (implemented in parallel branches).
- Runtime verification on macOS hardware from non-macOS developer machines (verified via `cargo check`/`clippy --target aarch64-apple-darwin` locally; hardware contract test runs on macOS CI / test hardware).

## Notes

- **API choice:** Use `objc2-core-graphics` (`0.3.2`) per [platform-apis.md](../research/platform-apis.md) §2.4 and §2.6, avoiding deprecated `servo/core-graphics-rs`. Key calls: `CGGetActiveDisplayList`, `CGDisplayGammaTableCapacity`, `CGGetDisplayTransferByTable`, `CGSetDisplayTransferByTable`, and `CGDisplayRestoreColorSyncSettings`.
- **Target gating & parallel safety:**
  - Keep all implementation code in `crates/ezeyes-platform/src/macos.rs` (<= 300 lines, ~50 lines/function).
  - Add at most a minimal `#[cfg(...)] pub mod macos;` line in `crates/ezeyes-platform/src/lib.rs`.
  - Add `objc2-core-graphics` only under `[target.'cfg(target_os = "macos")'.dependencies]` in `crates/ezeyes-platform/Cargo.toml`.
  - Keep pure helpers (ID normalization, ramp validation, `u16 -> f32` conversion, snapshot tracking, `CGError` mapping) free of macOS FFI so their deterministic unit tests run on every OS (including Windows/Linux hosts and CI).
- **Unsafe isolation:** Workspace sets `unsafe_code = "deny"`. Place `#[allow(unsafe_code)]` and `#[deny(clippy::undocumented_unsafe_blocks)]` only on the minimal CoreGraphics FFI wrapper submodule/functions in `macos.rs`, each with a `// SAFETY:` comment documenting buffer validity, length invariants, and thread assumptions. No `unwrap`, `expect`, `panic`, or unchecked indexing in production code. Keep the snapshot state-machine helper concrete and private inside `macos.rs` (no speculative public trait).
- **Verification plan:**
  - Deterministic unit tests: `cargo test --locked -p ezeyes-platform`
  - Cross-target static verification: `cargo check --locked -p ezeyes-platform --target aarch64-apple-darwin` and `cargo clippy --locked -p ezeyes-platform --all-targets --target aarch64-apple-darwin -- -D warnings`
  - Opt-in macOS hardware test: `cargo test --locked -p ezeyes-platform --all-features --test macos_contract macos_gamma_contract -- --ignored --test-threads=1`
- **Dependency note:** `docs/features.json` lists `F002` as a dependency of `F006`. This spec implements the `ezeyes_core::Gamma` trait directly as already defined in `crates/ezeyes-core/src/gamma.rs`, without changing `ezeyes-core`.
