# Performance baseline and optimization log

All measurements are taken on Windows with [measure_perf.ps1](../scripts/measure_perf.ps1) against the release binary (`cargo build --locked --release -p ezeyes`), after a 5 s settle period. Idle (`--minimized`) is sampled for 30 s (1 s interval, 31 samples). Window-open and post-close idle are sampled for 10 s each (1 s interval, 11 samples) in a separate launch.

Sizes below use binary mebibytes (`1 MiB = 1,048,576 bytes`).

## Environment

- OS: `Microsoft Windows NT 10.0.26100.0` (Windows 11)
- Logical CPUs: `32`
- Rust toolchain: `rustc 1.98.1` (`x86_64-pc-windows-msvc`)
- Release profile (`Cargo.toml`): `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "unwind"`
- Single-instance check: `measure_perf.ps1` refuses to run if any `ezeyes` process is already running, stops only the PID it started, and runs `ezeyes --reset` after each scenario.

## Baseline (2026-12-20)

Binary: `target\release\ezeyes.exe` — **4,160,512 bytes (3.97 MiB)**.

| Phase | WS avg | WS min–max | WS peak | Private avg | Private min–max | Threads (avg/max) | Handles (avg/max) | CPU (1c%) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `idle (--minimized)` (30 s) | 14.49 MiB | 14.36–14.52 MiB | 14.62 MiB | 4.15 MiB | 4.10–4.16 MiB | 41.8 / 42 | 191.1 / 193 | 0.000% |
| `window open` (10 s) | 20.90 MiB | 20.90–20.91 MiB | 20.91 MiB | 6.28 MiB | 6.28–6.28 MiB | 46.0 / 46 | 238.0 / 238 | 0.000% |
| `post-close idle` (10 s) | 20.25 MiB | 20.25–20.25 MiB | 20.92 MiB | 5.66 MiB | 5.66–5.66 MiB | 46.0 / 46 | 236.2 / 238 | 0.000% |

### Initial findings from baseline

1. **Thread explosion (`42` idle / `46` after window open on a 32-CPU machine).**
   - `app/Cargo.toml` enables `iced`'s `thread-pool` feature (`futures-executor`), which spawns one executor thread per logical CPU (32 threads on this host) just to run an almost-empty async bridge stream.
   - `app/src/bg.rs` spawns 5 additional background threads (`writer`, `writer_bridge`, `debouncer`, `schedule_ticker`, `focus_listener`) using default OS stack sizes.
2. **Post-close retention (`+5.77 MiB` WS, `+1.50 MiB` Private Bytes, `+4` threads, `+45` handles vs `--minimized`).**
   - After opening and closing the settings window, `ezeyes` retains almost all of the window/renderer/font allocation footprint (`5.66 MiB` private vs `4.15 MiB` started minimized; `20.25 MiB` WS vs `14.49 MiB`).
3. **Idle CPU is already `0.000%`.**
   - Over 30 s idle (`--minimized`) and 10 s post-close, `TotalProcessorTime` delta was `0.0000 s`.
4. **Heavy text stack in release binary.**
   - `iced_tiny_skia` / `cosmic-text` pulls in `fontdb`, `ttf-parser`, `harfrust`, `swash`, and two versions each of `skrifa` (`0.37.0`, `0.50.0`), `read-fonts` (`0.35.0`, `0.47.0`), and `font-types` (`0.10.1`, `0.12.7`).
5. **`tokio` is in `Cargo.lock`, not in the Windows build graph.**
   - `cargo tree --locked -p ezeyes -i tokio` reports no Windows dependencies on `tokio`.

## Optimization log

| Experiment | Change | Idle WS avg | Idle Priv avg | Post-close WS | Post-close Priv | Threads (idle / post) | Binary size | Kept? |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Baseline | (none) | 14.49 MiB | 4.15 MiB | 20.25 MiB | 5.66 MiB | 42 / 46 | 3.97 MiB | — |
| Exp 1 | `SmallExecutor` (`pool_size(1)`, `128 KiB` stack) replacing default 32-thread `futures-executor` pool | 13.83 MiB | 2.63 MiB | 19.63 MiB | 4.17 MiB | 11 / 15 | 3.97 MiB | **Yes** (`-31` threads, `-1.52 MiB` idle priv, `-0.66 MiB` idle WS) |
| Exp 2 | Merge `debouncer` + `schedule_ticker` into one `Condvar` timer thread; `64–128 KiB` thread stacks | 13.83 MiB | 2.58 MiB | 19.52 MiB | 3.91 MiB | 10 / 14 | 3.96 MiB | **Yes** (`-1` thread, `-53 KiB` idle priv, `-268 KiB` post-close priv, `-7 KiB` bin) |
| Exp 3 | `trim_working_set()` (`SetProcessWorkingSetSize(-1, -1)`) on `--minimized` boot and after `window::close` | 6.76 MiB | 2.60 MiB | 19.56 MiB | 4.00 MiB | 10 / 14 | 3.96 MiB | **Yes (boot)** (`-7.07 MiB` idle WS; priv unchanged; post-close trim ran too early) |
| Exp 3b | Delay post-close `trim_working_set()` by 150 ms on a one-shot `64 KiB` thread | 6.75 MiB | 2.59 MiB | 19.57 MiB | 4.05 MiB | 10–12 / 14 | 3.97 MiB | Reverted (`window::close` never yields to `.then(...)`) |
| Merge `main` | Rust `1.100.1`, F011 UI redesign (embedded 29 KiB font), Soft preset (with Exp 1–3b) | 6.76 MiB | 2.59 MiB | 19.63 MiB | 3.97 MiB | 10 / 14 | 4.08 MiB | Merged baseline |
| Exp 4 | Lazy-load `DISPLAY_FONT_BYTES` via `iced::font::load` on first window open (and 250 ms trim thread) | 6.73 MiB | 2.60 MiB | 19.66 MiB | 4.02 MiB | 10–12 / 14 | 4.09 MiB | **Yes** (lazy font avoids eager parse; sleep thread replaced in Exp 5) |
| Exp 5 | Call `trim_working_set()` directly on `window::close_events()` (`Event::Closed`); remove sleep thread | **6.75 MiB** | **2.59 MiB** | **1.09 MiB** | **4.08 MiB** | **10–12 / 14** | 4.09 MiB | **Yes** (`-18.57 MiB` post-close WS, `-94.6%`; zero extra threads) |

## Notes on Windows working set trimming

Calling `SetProcessWorkingSetSizeEx` / `K32EmptyWorkingSet` trims resident physical pages from the process **Working Set** by paging them out to the standby list or pagefile. It **does not** reduce **Private Bytes** (committed virtual memory) or free heap allocations. Any trim step added on window close must be measured separately for both Working Set and Private Bytes and documented honestly alongside the page-fault cost on reopen.
