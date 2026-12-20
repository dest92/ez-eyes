# f012: Idle memory, thread count, and post-close footprint optimization

Feature: [F012](../features.json) · Status: approved

## User stories

- **US1.** As a Windows user running `ezeyes` in the background (tray-only via `--minimized`), I want minimal private bytes, working set, threads, and ~0% idle CPU, so that the app leaves virtually no footprint when I am not adjusting settings.
- **US2.** As a Windows user who opens and closes the settings window, I want window/renderer/font resources released (and no extra growth across repeated close cycles), so that closing the settings window returns the app close to its tray-only footprint.
- **US3.** As a maintainer, I want a reproducible measurement script and an opt-in budget eval (`q0024_idle_memory_budget`) plus deterministic guards, so that future changes cannot silently regress idle memory, thread count, or idle polling.

## Baseline (2026-12-20, Windows 11, 32 logical CPUs)

Measured with `scripts/measure_perf.ps1 -IncludeWindowLifecycle -SettleSeconds 5 -SampleSeconds 30 -Json` on release `ezeyes.exe` (`4,160,512 bytes`, `3.97 MiB`):

- **`idle (--minimized)` (30 s):** WS avg `14.49 MiB` (peak `14.62 MiB`), Private avg `4.15 MiB`, `42` threads, `193` handles, CPU `0.000%`.
- **`window open` (10 s):** WS avg `20.90 MiB` (peak `20.91 MiB`), Private avg `6.28 MiB`, `46` threads, `238` handles, CPU `0.000%`.
- **`post-close idle` (10 s):** WS avg `20.25 MiB` (peak `20.92 MiB`), Private avg `5.66 MiB`, `46` threads, `238` handles, CPU `0.000%`.

See [perf.md](../perf.md) for the full table and methodology.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | Release `ezeyes.exe` launched with `--minimized` on Windows (no other `ezeyes` running) | Settled 5 s, sampled 30 s via `scripts/measure_perf.ps1` | Idle **Private Bytes avg ≤ 3.50 MiB** (≥ 15% below 4.15 MiB baseline) and **Working Set avg ≤ 10.00 MiB** (≥ 31% below 14.49 MiB baseline) | `ezeyes::q0024_idle_memory_budget` (`#[ignore]`) / `just perf` |
| AC2 | US1 | Release `ezeyes.exe` launched with `--minimized` on Windows | Settled 5 s, sampled 30 s | **Thread count ≤ 12** (down from 42 on a 32-CPU host) regardless of logical CPU count, and **no `futures-executor` per-CPU thread pool** is spawned | `ezeyes::q0024_idle_memory_budget` (`#[ignore]`) |
| AC3 | US1 | Release `ezeyes.exe` launched with `--minimized` on Windows | Settled 5 s, sampled 30 s | Idle **CPU ≤ 0.1% single-core** (target `0.00%`) | `ezeyes::q0024_idle_memory_budget` (`#[ignore]`) |
| AC4 | US2 | Release `ezeyes.exe` launched with window open, then closed via `CloseMainWindow()` | Settled 5 s, sampled 10 s after close | Post-close **Private Bytes avg ≤ 5.00 MiB** (down from 5.66 MiB) and **Working Set avg ≤ 12.00 MiB** (down from 20.25 MiB); if working-set trimming is used on Windows, both WS and Private Bytes are reported separately in [perf.md](../perf.md) | `scripts/measure_perf.ps1 -IncludeWindowLifecycle` |
| AC5 | US3 | Pure UI `State` with settings window closed (`window_open = false`) | Inspecting active idle subscriptions / debounce state | No polling timer subscription or active debounce timer runs while idle; background work only wakes on OS events, user intents, or the next schedule deadline | Deterministic unit test `ezeyes::idle_no_polling` |
| AC6 | US3 | Release `ezeyes.exe` compiled with `just check-all` green | Checking `Cargo.toml` / `Cargo.lock` dependency graph and release profile | Release profile retains `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "unwind"`; `tokio` is not in the Windows dependency graph; all Rust files remain ≤ 300 lines | `cargo tree --locked -p ezeyes -i tokio` + `just check-all` |
| AC7 | US3 | Single-instance measurement guard | Running `scripts/measure_perf.ps1` while another `ezeyes` process is already running | Refuses to run with a clear error message and exits non-zero; on normal completion stops only the PID it started and runs `ezeyes --reset` | Manual verification + script review |

## Out of scope

- UI visual redesign (`app/src/ui/*` is owned by a parallel branch — keep changes outside `app/src/ui/` wherever possible).
- Fixing the `single-instance` cross-namespace mutex behavior reported separately to the orchestrator (report only, do not fix on this branch).
- Replacing `iced` with a raw Win32 UI toolkit (would violate [ADR-0001](../adr/0001-stack.md)).
- Switching `panic = "unwind"` to `"abort"` (forbidden by gamma restoration RAII contract in `Cargo.toml` and [error-handling.md](../error-handling.md#restoration-protocol)).
- Linux/macOS runtime memory benchmarking (Windows target first; stack/thread reductions benefit all platforms).

## Notes

- **Candidate optimizations to test individually and keep only if measured to help:**
  1. Remove `iced`'s `thread-pool` feature (or switch to a single-thread / minimal executor) to eliminate the 32-thread pool.
  2. Consolidate/reduce background threads in `app/src/bg.rs` and set explicit small stack sizes via `std::thread::Builder::stack_size` (e.g. 64–128 KiB where safe on Windows).
  3. Profile heap allocations with `dhat` behind a dev/opt-in feature flag to find the largest contributors to the 4.15 MiB private bytes.
  4. Verify whether `iced::daemon` drops window/renderer/font caches on `window::close` and test lazy-loading fonts or trimming caches when closed.
  5. Evaluate optional Windows working-set trim (`SetProcessWorkingSetSizeEx` / `EmptyWorkingSet`) after window close, documenting the WS vs Private Bytes trade-off honestly.
  6. Keep `app/src/ui/` untouched except if strictly required and minimal.
- **Links:** [perf.md](../perf.md), [concurrency.md](../concurrency.md), [architecture.md](../architecture.md), [error-handling.md](../error-handling.md), [The Rust Performance Book](https://nnethercote.github.io/perf-book/introduction.html).
