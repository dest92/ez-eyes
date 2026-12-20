<div align="center">

# ez-eyes

A lightweight, cross-platform blue-light filter written in Rust (edition 2024) and Iced.

<!-- screenshot: docs/assets/ui.png -->

[![CI](https://github.com/dest92/ez-eyes/actions/workflows/ci.yml/badge.svg)](https://github.com/dest92/ez-eyes/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 1.98+](https://img.shields.io/badge/rust-1.98%2B-orange.svg)

</div>

---

`ez-eyes` adjusts display gamma ramps to cut blue light and dim brightness together—because total brightness matters as much as color temperature for evening comfort. It is a visual-comfort tool and makes no medical claims. For background, evidence limits, and color math, see [docs/research/blue-light-science.md](docs/research/blue-light-science.md).

## Presets

| Preset | Color Temperature | Brightness |
| --- | :---: | :---: |
| Day | 6500 K | 80–100% |
| Evening | 3500 K | 55–70% |
| Night | 2700 K | 30–45% |
| Late night | 1900 K | 15–25% |
| Custom | User-defined | User-defined |

## Platforms

- **Windows** — working (GDI gamma ramps; SDR).
- **Linux (X11)** — backend ready (XRandR).
- **Linux (Wayland — wlroots)** — in progress.
- **macOS** — in progress.

See [docs/research/platform-apis.md](docs/research/platform-apis.md) for OS API notes and caveats.

## Build

```sh
cargo build --release -p ezeyes
./target/release/ezeyes
```

## Develop

Run `just check-all` to verify formatting, lints, tests, and architecture gates; see [AGENTS.md](AGENTS.md) and [docs/](docs/).

## License

[MIT](LICENSE)
