# QA Code Review 0038 — `perf/idle-memory` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-perf` (`2d11f30` spec -> `6f07f18` Exp 1–3 -> `5a962fd` Exp 4–5 + `q0024` + `idle_no_polling`)
- **Base:** `main` before `fix/security-0001` (`git diff main...HEAD`)

## Verdict: **PASS** (merge `main` with `fix/security-0001` carefully and rerun gates incl. `just cross` before pushing `main`)

Outstanding, measured, Rust Perf Book-compliant optimizations:
- **Threads:** `42 -> 10` idle (`-32` threads), `46 -> 14` post-close.
- **Idle Private Bytes:** `4.15 -> 2.59 MiB` (`-38%`).
- **Idle Working Set:** `14.49 -> 6.75 MiB` (`-53%`).
- **Post-close Private Bytes:** `5.66 -> 4.08 MiB` (`-28%`).
- **Post-close Working Set:** `20.25 -> 1.09 MiB` (`-94.6%`).
- **Idle CPU:** `0.000%`.

`SmallExecutor` (`pool_size(1)`, `128 KiB`), merged `ezeyes-timer` condvar thread (`64 KiB`), lazy font load on first window open, `trim_working_set()` on `window::close_events()` (no sleep thread), honest WS-vs-Private documentation in `docs/perf.md`, deterministic `idle_no_polling`, and opt-in `q0024_idle_memory_budget` are all clean and sound.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | Pass (incl. `idle_no_polling`, `ui`: 10, `ui_redesign`: 6, `regressions`: 19, `worker`: 2, `q0024` `#[ignore]`) |
| `python scripts/check.py` (all 6 checks) | `0` | `file-size`, `architecture`, `just-recipes`, `line-endings`, `spec-names`, `toolchain`: all OK |

## Merge-with-`main` Checklist (`fix/security-0001` Conflicts)

| ID | Severity | File:Line | Description | Required Action on Merge |
| --- | --- | --- | --- | --- |
| P12-01 | `minor` | `crates/ezeyes-platform/src/windows_gdi.rs:212-215` | `SEC-017` enables `multiple_unsafe_ops_per_block = "deny"`. `SetProcessWorkingSetSize(GetCurrentProcess(), ...)` has two unsafe calls in one block, and `windows_gdi.rs` is already 299 lines on `main`. | Split into two single-op `unsafe` blocks and move `trim_working_set` (or a small Win32 helper) so `windows_gdi.rs` stays `<= 300` lines. |
| P12-02 | `minor` | `app/src/main.rs:50`, `app/src/bg.rs:190` | Rebase/merge onto `main` keeping `SEC-004` native `SingleInstance` (no `single-instance` crate) and `SEC-007` `FOCUS_MIN_INTERVAL` rate limiter inside `spawn_focus_listener`. | Keep both security fixes intact and rerun `just check-all` + `just cross`. |
| P12-03 | `nit` | `app/src/bg.rs:116-195` | `64 KiB` stack on bridge/timer/focus and `128 KiB` on executor/writer are flat, non-recursive loops with tiny frames (`< 2 KiB`). | Safe; revisit only if new work adds deep recursion or large stack buffers. |
| P12-04 | `nit` | `docs/perf.md` | Clearly distinguishes Working Set trimming (standby/pagefile) from Private Bytes. | No change needed. |

## Round 2 (merge)

- **Date:** 2026-12-20
- **Merge commits:** `5921923`, `26e6b0b` in `F:/Trabajo/ezeyes-perf`
- **Verdict:** **PASS**

All security fixes from `main` are preserved intact (`q0025`–`q0038` all passing, **33 passed** in `regressions`), `trim_working_set()` is cleanly isolated in `crates/ezeyes-platform/src/windows_mem.rs` (18 lines) with two single-op `unsafe` blocks satisfying `SEC-017` (`multiple_unsafe_ops_per_block = "deny"`), `fmt`, `clippy --all-targets --all-features -D warnings`, `cargo test --locked --workspace --all-features`, and all 6 `scripts/check.py` checks exit `0`.

Ready to merge to `main`.
