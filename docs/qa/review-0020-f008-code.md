# QA Code Review 0020 — `feat/f008-ui` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-f008` (`6e674f0` -> `90ff8ba` -> `9e94364` spec trim -> `3b35518` red tests -> `6ee57d6` impl)
- **Base:** `main` (`diff main...HEAD`)
- **Release binary:** `F:/Trabajo/ezeyes-f008/target/release/ezeyes.exe` — **`4,123,648` bytes (`3.93 MiB`)**

## Verdict: **PASS**

Clean, minimal, well-structured Iced daemon + system tray + single-writer worker + F007 config/schedule wiring. Zero `unsafe`, zero `unwrap`/`expect`/`panic`, all files `<= 300` lines, deterministic tests passing, and compact `3.93 MiB` release binary. Ready to merge (follow the F008 + F009 integration plan below).

## TDD Evidence

- `6e674f0` / `9e94364`: approved spec committed (and trimmed per `review-0018` F8-01/F8-02).
- `3b35518`: failing acceptance tests committed before implementation (`app/tests/ui.rs`, `app/tests/worker.rs`, `app/tests/smoke.rs`).
- `6ee57d6`: implementation.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 73 passed (`config`: 5, `regressions`: 5, `smoke`: 1, `ui`: 10, `worker`: 2, `engine`: 9, `engine_failures`: 8, `presets`: 12, `q0004`: 1, `ramp`: 4, `schedule`: 10, `windows::tests`: 5), 0 failed, 4 ignored |
| `python scripts/check.py file-size` | `0` | `file-size: OK` (`ui.rs`: 297, `worker.rs`: 290, `main.rs`: 264, `bg.rs`: 138, `view.rs`: 92, `tray.rs`: 91, `style.rs`: 16) |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |
| `python scripts/check.py spec-names` | `0` | `spec-names: OK` |

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F8C-01 | `minor` | `app/src/bg.rs:25` | `current_local_secs()` hardcodes UTC offset `0`; users outside UTC will see scheduled transitions shifted by their timezone offset. | Supply OS local UTC offset (follow-up task). | Deterministic test with non-zero offset (already covered in F007 `scheduler_converts_clock_with_utc_offset`). |
| F8C-02 | `minor` | `app/src/worker.rs:146-153` | `send_reliable` uses blocking `sync_channel::send` on the UI thread (capacity 16). Safe under normal load, but could stall the UI if the driver hangs inside `SetDeviceGammaRamp`. | Optional follow-up: use `try_send` and surface a full-queue error if saturated. | N/A (hardening follow-up). |
| F8C-03 | `nit` | `app/src/ui.rs:297`, `app/src/worker.rs:290` | Near the 300-line ceiling. | Keep edits minimal or split before adding new responsibilities. | N/A |
| F8C-04 | `nit` | `app/src/style.rs` | 16-line placeholder waiting for F009 `ui::theme`. | Remove when integrating F009 (see integration plan). | N/A |

## Hard Rules Checklist

- No business logic in `view.rs`: **OK** (declarative widgets only)
- Pure deterministic `update()`: **OK** (zero IO/sleeps/locks)
- Backpressure (capacity-1 latest-wins `PreviewSlot`, bounded `sync_channel(16)`, priority `AtomicBool` shutdown, 40 ms condvar debouncer): **OK**
- Restoration on quit AND panic (explicit `engine.shutdown()`, lock-free panic hook signaling shutdown flag + condvar, chained previous hook, `Engine::drop` unwind guard): **OK**
- Single instance (`single_instance::SingleInstance`): **OK**
- No `unwrap`/`expect`/`panic`/`unsafe`, <= 300 lines/file: **OK**

## Integration Conflicts & Plan (`feat/f008-ui` + `feat/design-system`)

Conflicts:
1. `app/src/lib.rs`: both add `pub mod ui;` (F008 also adds `pub mod worker;`).
2. `app/src/ui.rs` (F008) vs `app/src/ui/mod.rs` + `app/src/ui/theme.rs` (F009) — Rust forbids both `ui.rs` and `ui/mod.rs`.
3. `app/Cargo.toml` / `Cargo.lock`: both add `iced = "0.14"` with slightly different feature lists.
4. `app/src/style.rs` (F008 placeholder) superseded by `app/src/ui/theme.rs` (F009).

Plan:
1. Merge `feat/design-system` (F009) into `main` first.
2. Rebase/merge `feat/f008-ui` onto `main`: move F008's `app/src/ui.rs` into `app/src/ui/mod.rs` with `pub mod theme;`, export `config`, `ui`, `worker` in `app/src/lib.rs`, keep F008's `iced` features (superset), delete `app/src/style.rs` and wire `view.rs` + `main.rs` to `ezeyes::ui::theme`.
3. Rerun all gates on integrated `main`.
