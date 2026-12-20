# QA Code Review 0030 — `fix/tray-labels` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Commits:** `079518a` (`q0018` ext) -> `b34afcb` (tray catalog fix) -> `13a7d93` (`q0021`, `q0022`) -> `cad114d` (label & chip fix)
- **Base:** `main` (`git diff main...HEAD`)

## Verdict: **PASS**

Clean, minimal, strictly TDD-ordered fixes resolving MI-01 (tray labels + tooltip in exhaustive `Notice` catalog), `q0021` (status label derived from target tone + `limited`/`scheduled`), and `q0022` (accent color and thicker border reserved exclusively for the active preset chip). All gates green. Ready to merge.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | Pass (`regressions`: 18 incl. `q0018`, `q0021`, `q0022`, `theme`: 9, `ui`: 10, `icon`: 3, `config`: 5, `smoke`: 1, `worker`: 2, core + platform unit tests green) |
| `python scripts/check.py` (all 5 checks) | `0` | `file-size`, `architecture`, `just-recipes`, `line-endings`, `spec-names`: all OK |

## Verification Checklist

- **Eval order (red before fix):** `079518a` before `b34afcb`; `13a7d93` before `cad114d`. **OK**
- **Tray labels & tooltip in catalog:** All 8 strings (`TrayTooltip`, `TrayDay`, `TrayEvening`, `TrayNight`, `TrayLateNight`, `TrayTogglePause`, `TrayOpenSettings`, `TrayQuit`) moved to `app/src/messages.rs` (exhaustive match, no wildcards). **OK**
- **Target label when limited (`q0021`):** `view_model` derives `selected_label` from `state.draft_tone()` via `preset_label_with_state` (`"Evening · limited"`). **OK**
- **Active chip accent exclusivity (`q0022`):** Unselected hover/press uses `t.text_muted` and `1.0` border width; only selected chips use accent + `2.0` width. **OK**
- **No `unwrap`/`expect`/`panic`/`unsafe`, <= 300 lines/file:** **OK**
