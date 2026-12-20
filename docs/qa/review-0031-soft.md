# QA Code Review 0031 — `feat/soft-preset` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-soft` (`6a85ab6` spec + failing `q0023` -> `057c273` impl)
- **Base:** `main` (`git diff main...HEAD`)

## Verdict: **PASS**

Clean, minimal addition of `Preset::Soft` (`5800 K`, `100%` brightness) and honest `"Day · no filter"` status labeling, backward-compatible TOML config serde, updated spec (`US5`, `AC13`–`AC15`), proper TDD order (`6a85ab6` before `057c273`), and all gates green. Ready to merge (resolve expected conflicts with `fix/tray-labels` noted below).

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | Pass (`regressions`: 17 incl. `q0023` & updated `q0013`, `config`: 5, `icon`: 3, `theme`: 9, `ui`: 10, `worker`: 2, `presets`: 12, core + platform green) |
| `python scripts/check.py` (all 5 checks) | `0` | `file-size`, `architecture`, `just-recipes`, `line-endings`, `spec-names`: all OK |

## Expected Merge Conflicts with `main` (`fix/tray-labels`)

1. **`app/src/messages.rs`:** `Notice::TraySoft` overlaps with `Notice::{TrayTooltip..TrayQuit}` — keep all variants.
2. **`app/src/tray.rs`:** `soft` menu item overlaps with cataloged `day..quit` items — keep `Notice::*.text()` for all 8 items.
3. **`app/src/ui/labels.rs`:** `"Day · no filter"` in `preset_label` overlaps with `preset_label_with_state` — fold `"Day · no filter"` into `preset_label_with_state` so both `"Day · no filter · scheduled"` and `"Evening · limited"` work together.
4. **`tests/regressions/main.rs`:** `q0023` overlaps with `q0021`/`q0022` — keep all three sorted.

## Verification Checklist

- **Spec update (`docs/specs/f001-presets.md`):** `US5` and `AC13`–`AC15` are clear, deterministic, and mapped to tests. **OK**
- **Config backward compatibility (`app/src/config.rs`):** Purely additive `RawPreset::Soft`; legacy configs load unchanged. **OK**
- **Eval order (red before impl):** `6a85ab6` strictly precedes `057c273`. **OK**
- **No `unwrap`/`expect`/`panic`/`unsafe`, <= 300 lines/file:** **OK**

## Round 2 (merge)

- **Date:** 2026-12-20
- **Merge commit:** `74e4918` in `F:/Trabajo/ezeyes-soft`
- **Verdict:** **PASS**

Both behaviors are preserved cleanly with zero regressions:
- `app/src/messages.rs` keeps all variants including `TraySoft` and `TrayTooltip..TrayQuit`.
- `app/src/tray.rs` routes all 8 menu items + tooltip through `Notice::*.text()`.
- `app/src/ui/labels.rs` folds `"Day · no filter"` into `preset_label_with_state` so both `"Day · no filter · scheduled"` and `"Evening · limited"` work together.
- `tests/regressions/main.rs` keeps `q0018`, `q0021`, `q0022`, `q0023` sorted and all **19** regression tests pass.
- All gates (`fmt`, `clippy --all-targets --all-features -D warnings`, `cargo test --locked --workspace --all-features`, and all 5 `scripts/check.py` checks) exit `0`.

Ready to merge to `main`.
