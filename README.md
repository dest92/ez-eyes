# ez-eyes

An ultra-lightweight, fast, cross-platform blue-light filter written in Rust (edition 2024) with an Iced GUI.

> **Status: Early development (scaffolding only).** The compilable three-crate workspace, CI checks, architecture gates, and research docs are in place. No product features are implemented yet (`F001`–`F008` in [docs/features.json](docs/features.json) are all `not_started`). Prebuilt binaries are not available yet.

Repository: [github.com/dest92/ez-eyes](https://github.com/dest92/ez-eyes)

## Why

Short-wavelength light in the blue-cyan band stimulates melanopsin-expressing retinal ganglion cells (ipRGCs; ~480 nm intrinsic peak, 490 nm standardized in CIE S 026:2018). Under controlled laboratory conditions, evening screen exposure suppresses melatonin and delays circadian timing.

However, the clinical evidence is nuanced: real-world trials of software filters (such as Apple Night Shift) and systematic reviews (Cochrane 2023 on blue-light filtering lenses) report mixed or null effects on sleep quality when **total brightness** and **cognitive stimulation** are left unchanged. `ez-eyes` is therefore designed as a visual-comfort and nighttime blue-light reduction tool that pairs **color temperature with brightness**, rather than making medical claims.

See the research docs for citations and details:
- [docs/research/blue-light-science.md](docs/research/blue-light-science.md) — melanopsin sensitivity, mEDI guidelines, sleep evidence limits, preset rationale, Kelvin-to-RGB algorithm comparison (CIE/Redshift LUT vs. Tanner Helland), and color-vision accessibility.
- [docs/research/platform-apis.md](docs/research/platform-apis.md) — OS gamma APIs, compositor constraints, HDR handling, tray/GUI ecosystem, and crash-restoration strategy.

## Planned Features (Roadmap)

All items below are planned and not yet implemented. Tracking lives in [docs/features.json](docs/features.json).

- **Presets & custom tone (`F001`):** Day, Evening, Night, and Late night presets backed by research, plus a custom user-tunable temperature/brightness tone. Values validated at the core boundary.
- **Single-writer gamma engine (`F002`):** Serialized gamma writes with original ramp capture, cancellation, rollback on partial failure, and restoration on shutdown/unwind.
- **Per-platform backends (`F003`–`F006`):** Native gamma adapters for Windows, Linux X11, Linux Wayland, and macOS, with capability detection and HDR pausing.
- **Configuration & scheduled transitions (`F007`):** Local config persistence and cancellable smooth transitions (mired interpolation with cosine/smoothstep easing; 45–60 min automatic sunset/sunrise transitions planned).
- **Iced GUI & system tray (`F008`):** Lightweight resident tray app (`iced::daemon` + `tiny-skia` planned) with on-demand settings window, confirmed state display, quick-pause shortcut, and full ramp restoration on exit.

## Recommended Presets (Target Values)

Target values derived from [docs/research/blue-light-science.md](docs/research/blue-light-science.md). RGB multipliers use the CIE/Redshift (Ingo Thies) blackbody + daylight lookup table normalized to `[0.0, 1.0]`.

| Preset | Suggested Window | Kelvin | Target Brightness | Approx. RGB `(R, G, B)` | Rationale |
| --- | --- | :---: | :---: | :---: | --- |
| **Day** | Sunrise + 1 h to ~2 h before sunset | 6500 K | 80–100% | `(1.000, 1.000, 1.000)` | Neutral D65 white point; compatible with daytime melanopic EDI target (>= 250 lux). |
| **Evening** | Sunset to ~3 h before bedtime | 3500 K | 55–70% | `(1.000, 0.773, 0.552)` | Gradual blue reduction while preserving color legibility for extended work. |
| **Night** | 3 h before bedtime to bedtime | 2700 K | 30–45% | `(1.000, 0.676, 0.348)` | Below the AMA 3000 K threshold; dimmed toward the evening target (<= 10 lux mEDI). |
| **Late night** | Bedtime to sunrise | 1900 K | 15–25% | `(1.000, 0.519, 0.000)` | Blue channel at zero and green nearly halved to minimize ~480–490 nm output. |
| **Reading / Rest** *(optional)* | Dim interiors | 3000 K | 40–60% | ~`(1.000, 0.718, 0.436)` | Moderate warmth for long-form reading without extreme orange shift. |

A custom user-tunable preset is also planned, along with an optional color-vision-deficiency (CVD) floor (e.g., >= 3000 K) that prioritizes brightness reduction over heavy warm tinting.

## Platform Support Matrix (Planned)

| Platform / Session | Planned Backend | Caveats |
| --- | --- | --- |
| **Windows (SDR)** | Win32 GDI (`SetDeviceGammaRamp` / `GetDeviceGammaRamp`) | Default range heuristic blocks ramps below ~3400 K unless `GdiIccGammaRange` is set in `HKLM` (requires admin + reboot; `ez-eyes` will detect and report it, never modify `HKLM` automatically). Sleep/resume and fullscreen games can reset ramps. |
| **Windows (HDR / ACM)** | Phase 1: detect & pause; Phase 2: evaluate ICC `MHC2` | GDI gamma ramps have undefined/broken behavior under HDR and Auto Color Management. |
| **Linux (X11)** | XRandR CRTC gamma (`x11rb`, pure Rust) | Per-monitor control without root. The X server does not auto-restore gamma on `SIGKILL`; a `--reset` CLI recovery path is planned. |
| **Linux (Wayland — wlroots)** | `wlr-gamma-control-unstable-v1` (Sway, Hyprland, Wayfire, River, etc.) | Exclusive per-output control (fails if another tool like `wlsunset`/`gammastep` owns it). Compositor auto-restores gamma on socket close. Proprietary NVIDIA drivers have had historical caveats. |
| **Linux (Wayland — GNOME)** | D-Bus `org.gnome.SettingsDaemon.Color` + `gsettings` | Mutter does not implement `wlr-gamma-control-unstable-v1`. Global temperature control delegated to native Night Light; no arbitrary per-monitor LUTs. |
| **Linux (Wayland — KDE Plasma 6)** | D-Bus `org.kde.KWin.NightLight` + `kwinrc` | KWin does not implement `wlr-gamma-control-unstable-v1`. Runtime `preview` is temporary (~8 s); persistent control delegates to native Night Light via `kwinrc`. |
| **macOS** | CoreGraphics (`CGSetDisplayTransferByTable` / `CGDisplayRestoreColorSyncSettings`) via `objc2-core-graphics` | Display transfer APIs are increasingly deprecated in newer SDKs. Reference modes (XDR/Studio Display) and HDR may lock, ignore, or overwrite gamma tables; planned behavior is to detect and pause. |

## Architecture Overview

`ez-eyes` uses a minimal three-crate Clean/Hexagonal layout enforced by Cargo and `just architecture` (see [docs/architecture.md](docs/architecture.md) and [docs/adr/0001-stack.md](docs/adr/0001-stack.md)):

| Crate | Path | Responsibility |
| --- | --- | --- |
| `ezeyes-core` | `crates/ezeyes-core` | Pure domain and application logic: presets, schedules, ramp math, `Gamma` and `Clock` ports. No IO, FFI, real clock, async runtime, or GUI. |
| `ezeyes-platform` | `crates/ezeyes-platform` | Native per-display gamma adapters and capability detection, isolated behind `#[cfg(target_os = ...)]`. Encapsulates any required `unsafe` FFI. |
| `ezeyes` | `app` | Composition root, Iced GUI (`app::ui`), config/scheduler/tray infrastructure (`app::infra`), lifecycle, and restoration on shutdown. |

Key engineering docs:
- [docs/architecture.md](docs/architecture.md) — crate boundaries, ports, and data flow
- [docs/adr/0001-stack.md](docs/adr/0001-stack.md) — stack, release profile, and scaffolding decisions
- [docs/testing.md](docs/testing.md) — test pyramid, determinism rules, and regression evals
- [docs/sdlc.md](docs/sdlc.md) — issue workflow and Definition of Done
- [docs/progress.md](docs/progress.md) — current session status and handoff log

## Building From Source & Dev Workflow

### Prerequisites

- Rust stable via `rustup` (toolchain and components declared in `rust-toolchain.toml`, edition 2024)
- Git and Python 3
- [`just`](https://github.com/casey/just) and [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny):
  ```sh
  cargo install --locked just cargo-deny
  ```

### Running the Workspace

No product UI or filtering functionality exists yet, but the workspace compiles and runs:

```sh
cargo run --locked -p ezeyes
```

### `just` Recipes

| Command | Purpose |
| --- | --- |
| `just init` | Run baseline checks: `check`, `deterministic`, `size-check`, `architecture`. |
| `just fmt` / `just fmt-check` | Format code or verify formatting with `rustfmt`. |
| `just check` | `cargo check --locked --workspace --all-targets --all-features`. |
| `just lint` | `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`. |
| `just deterministic` (alias: `just test`) | Run the full deterministic test suite (no display, network, or elevation). |
| `just test-hw` | Run opt-in ignored hardware tests single-threaded (`--ignored --test-threads=1`). |
| `just size-check` (alias: `just file-size`) | Enforce the 300-line max per Rust file. |
| `just architecture` | Verify crate dependency boundaries. |
| `just just-recipes` | Validate `justfile` recipes. |
| `just line-endings` | Verify repository line endings. |
| `just deny` | Run `cargo deny --locked check` (licenses, advisories, bans). |
| `just check-all` | Run all CI gates (`fmt-check`, `check`, `lint`, `deterministic`, `size-check`, `architecture`, `just-recipes`, `line-endings`, `deny`). |

### Testing & Determinism Rules

- Deterministic tests (`just deterministic`) must not use real displays, network, sleeps, polling, unseeded randomness, or elevated permissions. Time is injected through the `Clock` seam (`FakeClock` in tests).
- Tests touching real hardware must be marked `#[ignore = "needs display"]` and run opt-in via `just test-hw`.
- **Mandatory regression eval rule:** every fixed bug and every QA/review finding must include a deterministic regression test in `tests/regressions/<issue-id>_<slug>.rs`, committed together with its fix. See [docs/testing.md](docs/testing.md) and [tests/regressions/README.md](tests/regressions/README.md).

## Contributing

Read [AGENTS.md](AGENTS.md) first—it is the canonical repository entry point and lists hard constraints (three-crate boundaries, no production `unwrap`/`expect`/panic, max 300 lines per Rust file, English-only repository content, and required checks). Follow the workflow and Definition of Done in [docs/sdlc.md](docs/sdlc.md).

## License

[MIT](LICENSE)
