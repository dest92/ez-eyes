# f010: App and tray icon assets

Feature: [F010](../features.json) · Status: approved

## User stories

- **US1.** As a Windows user, I want `ezeyes` to display a distinctive, legible icon in Explorer, taskbar, Alt-Tab, the settings window title bar, and the system tray on both light and dark themes, so that I can identify it immediately at any DPI size (16–256 px).
- **US2.** As a user (including users with CVD), I want the system tray icon to show a visually distinct `paused` state (outlined, muted, diagonal slash) when the filter is off, so that active vs paused status is unmistakable by shape and luminance alone.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | Hand-written `assets/icon.svg` and `assets/icon-paused.svg` | `python scripts/gen_icon.py` runs (stdlib only) | Generates PNGs at `16, 20, 24, 32, 48, 64, 256` px, `assets/icon-paused-32.png`, multi-size `assets/icon.ico`, and raw `32x32` RGBA buffers (`assets/icon-32.rgba`, `assets/icon-paused-32.rgba`) | `ezeyes::icon::embedded_rgba_sizes_and_distinct_states` |
| AC2 | US1 | Committed `assets/icon.ico` | Parsed as a Windows ICO container | Contains all 7 expected square entries (`16, 20, 24, 32, 48, 64, 256`) with valid PNG payloads matching their declared dimensions | `ezeyes::icon::ico_contains_expected_sizes` |
| AC3 | US1 | Windows build via `app/build.rs` | `cargo build --release --locked -p ezeyes` runs | Embeds `assets/icon.ico` as the Windows executable icon resource via a Windows-only build-dependency (`winresource`), with no effect on non-Windows targets | Build + `app/build.rs` check |
| AC4 | US1 | Runtime icon module `app/src/ui/icon.rs` | Window or tray requests active or paused icon | Returns the exact embedded raw RGBA bytes (`32 * 32 * 4 = 4096` bytes) without procedural pixel loops or a runtime PNG decoder | `ezeyes::icon::embedded_rgba_sizes_and_distinct_states` |
| AC5 | US2 | System tray running on Windows | Filter enabled state toggles between `true` and `false` | Updates the tray icon between the active (amber sun-eye) and paused (muted outlined eye with slash) variants | Manual/opt-in tray check + unit test verifying distinct pixel buffers |

## Out of scope

- macOS `.icns` bundling and Linux `.desktop` icon installation (future platform packaging).
- Animated tray icons or per-Kelvin dynamic tinting.
- Heavy rasterization dependencies in the Rust workspace (`resvg`, `image`, etc.).

## Notes

- **Binary size:** Embedding two `32x32` raw RGBA buffers adds `8192` bytes of static data with zero runtime decoder dependency and zero startup decode latency. We also record the release binary size before/after.
- **Generator:** `scripts/gen_icon.py` uses Python 3 stdlib only (`math`, `struct`, `zlib`, `pathlib`) to render supersampled anti-aliased RGBA directly from the exact shared geometry constants matching `assets/icon.svg` and `assets/icon-paused.svg`, then encodes PNG and ICO (PNG-in-ICO) deterministically with no timestamps.
- **Design justification:** Recorded in [docs/design-system.md](../design-system.md) §9.
