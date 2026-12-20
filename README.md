<div align="center">

# ez-eyes

A lightweight, cross-platform blue-light filter written in Rust (edition 2024) and Iced.

<img src="docs/assets/ui.png" alt="ez-eyes settings window: a sun over a dusk horizon, preset row, warmth and brightness sliders" width="420">

[![CI](https://github.com/dest92/ez-eyes/actions/workflows/ci.yml/badge.svg)](https://github.com/dest92/ez-eyes/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)

</div>

---

`ez-eyes` adjusts display gamma ramps to cut blue light and dim brightness together—because total brightness matters as much as color temperature for evening comfort. It is a visual-comfort tool and makes no medical claims. For background, evidence limits, and color math, see [docs/research/blue-light-science.md](docs/research/blue-light-science.md).

## Presets

| Preset | Color Temperature | Brightness |
| --- | :---: | :---: |
| Day | 6500 K | 100% |
| Soft | 5800 K | 100% |
| Evening | 3500 K | 65% |
| Night | 2700 K | 40% |
| Late night | 1900 K | 20% |
| Custom | 1000–6500 K | adjustable |

## How it works

- **Color.** Each Kelvin value maps to red/green/blue multipliers from the CIE 1931 blackbody table used by [Redshift](https://github.com/jonls/redshift/blob/master/src/colorramp.c). 6500 K at 100% brightness is an exact no-op.
- **Brightness.** Dimming is applied together with warmth: a warm screen at full brightness still stimulates the circadian system.
- **Transitions.** Changes are interpolated in mireds (1,000,000 / K), which the eye perceives as even steps, with smooth easing on a schedule.
- **Safety.** One writer owns the display gamma, captures the original ramps first, and restores them on quit or panic.

## Research

The presets follow evidence on melanopsin (ipRGC) light sensitivity, which peaks around 480–490 nm:

- **CIE S 026:2018** — the standard for measuring melanopic light ([DOI](https://doi.org/10.25039/S026.2018)).
- **Brown et al., 2022, *PLOS Biology*** — evening ≤ 10 lux and night ≤ 1 lux melanopic EDI recommendations ([DOI](https://doi.org/10.1371/journal.pbio.3001571)).
- **Chang et al., 2015, *PNAS*** — evening e-reader light suppresses melatonin and delays sleep ([DOI](https://doi.org/10.1073/pnas.1418490112)).
- **Nagare et al., 2019** — color shift alone falls short when brightness stays high, which is why ez-eyes dims too ([DOI](https://doi.org/10.1177/1477153517748189)).
- **Duraccio et al., 2021** — a real-world trial found no sleep benefit from Night Shift alone ([DOI](https://doi.org/10.1016/j.sleh.2021.03.005)).

Evidence on sleep outcomes is mixed; ez-eyes is a comfort tool, not a treatment. Full notes and references: [docs/research/blue-light-science.md](docs/research/blue-light-science.md).

## Platforms

- **Windows** — working (GDI gamma ramps; SDR; gracefully limits strength on stock Windows and offers an optional UAC prompt to unlock the full range).
- **Linux (X11)** — backend ready (XRandR).
- **Linux (Wayland — wlroots)** — in progress.
- **macOS** — in progress.

See [docs/research/platform-apis.md](docs/research/platform-apis.md) for OS API notes and caveats.

## Build

```sh
cargo build --release -p ezeyes
./target/release/ezeyes
./target/release/ezeyes --reset   # restore identity gamma ramps after a forced kill
```

## Develop

Run `just check-all` to verify formatting, lints, tests, and architecture gates; see [AGENTS.md](AGENTS.md) and [docs/](docs/).

## License

[MIT](LICENSE)
