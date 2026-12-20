# QA Code Review 0023 — `feat/ui-integration` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Branch / Tree:** `feat/ui-integration` in `F:/Trabajo/ezeyes-f008` (`git diff main...HEAD`)
- **Key commits:** `da96858` (F009 merge + theme wiring) -> `2209712` (failing evals `q0008`, `q0009`) -> `1017db5` (F8C-01 & F8C-02 fixes)

## Verdict: **PASS**

Clean integration of F009 into F008 under a single `app/src/ui/` module (`mod.rs`, `state.rs`, `theme.rs`, `view.rs`; `style.rs` and top-level `view.rs` removed), zero inline magic style values in views, correct Win32 `GetTimeZoneInformation` sign math, non-blocking `try_send` with busy-state surfacing, proper TDD eval ordering (`2209712` before `1017db5`), and all gates green. Ready to merge.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 84 passed (`config`: 5, `regressions`: 7 incl. `q0008` + `q0009`, `smoke`: 1, `theme`: 9, `ui`: 10, `worker`: 2, `engine`: 9, `engine_failures`: 8, `presets`: 12, `q0004`: 1, `ramp`: 4, `schedule`: 10, `windows::tests`: 5), 0 failed, 4 ignored |
| `python scripts/check.py file-size` | `0` | `file-size: OK` |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |
| `python scripts/check.py spec-names` | `0` | `spec-names: OK` |

## Verification Checklist

- **Eval order (red before fix):** `2209712` (evals only: `q0008`, `q0009`) precedes `1017db5` (fixes). **OK**
- **Single `ui` module layout:** `app/src/ui/{mod,state,theme,view}.rs`; `app/src/style.rs` and `app/src/view.rs` deleted; `app/src/lib.rs` exports `config`, `ui`, `worker`. **OK**
- **Theme token usage:** Every color, spacing, font size, padding, and widget style in `app/src/ui/view.rs` uses `crate::ui::theme` tokens (`docs/design-system.md`). **OK**
- **F8C-01 (`local_utc_offset_secs`):** Win32 `GetTimeZoneInformation` handles standard (`1`) and daylight (`2`) bias with correct negated sign (`bias_mins.saturating_neg().saturating_mul(60)`, e.g., UTC-3 -> `-10_800`), `// SAFETY:` documented, injectable seam `local_secs_at` verified by `q0008`. **OK**
- **F8C-02 (non-blocking worker send):** `WriterHandle::send_reliable` uses `try_send`, never blocks UI thread, and `main.rs` surfaces `"Writer is busy; please try again"` and clears `pending`; verified by `q0009`. **OK**

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| UIC-01 | `nit` | `crates/ezeyes-platform/src/lib.rs:14-18` | Non-Windows `local_utc_offset_secs()` returns `0`. | Acceptable for Windows-first milestone; implement for Linux/macOS when wiring F004–F006. |
