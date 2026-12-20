# QA Code Review 0034 — `feat/ui-redesign` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-f008` (`319a053` spec -> `40c749d` merge `feat/soft-preset` -> `7827287` red tests -> `812d6d6` impl -> `35cf970` iter 2 tests -> `6fc66a5` iter 2 impl)
- **Base:** `main` (`git diff main...HEAD`)
- **Note:** Release binary not rebuilt per instruction (exe may be running).

## Verdict: **PASS**

Cohesive, distinctive, anti-slop *Quiet Dusk* implementation matching approved spec `f011-ui-redesign.md`: horizon-clipped rising/setting sun with 64-layer cubic-falloff banding-free glow, tone-tinted dusk sky, unboxed 5-preset horizon row (`Day`, `Soft`, `Evening`, `Night`, `Late night`) with CVD-safe `✓` + amber underline on the active item only, direction-matched LUT gradient sliders (fixing `F11-01`), tiny `29,780`-byte OFL display serif subset + `OFL-CormorantGaramond.txt` in root `assets/` (fixing `F11-02`), zero-idle-CPU 250 ms animation honoring reduced motion, strict TDD commit order (`7827287` / `35cf970` before impls), and all gates green. Ready to merge.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | Pass (incl. `ui_redesign`, `ui`, `theme`, `icon`, `config`, `regressions`: 19, `worker`, core + platform unit tests) |
| `python scripts/check.py` (all 5 checks) | `0` | `file-size` (`hero.rs`: 224, `view.rs`: 176, `horizon_presets.rs`: 155, `slider_track.rs`: 155), `architecture`, `just-recipes`, `line-endings`, `spec-names`: all OK |

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| RD11-01 | `nit` | `app/src/ui/view.rs:1` | Doc comment still says `460 x 560` while `WINDOW_SIZE` is `460.0 x 520.0`. | Update comment next time `view.rs` is touched. |
| RD11-02 | `nit` | `app/src/ui/horizon_presets.rs:23-27`, `slider_track.rs:50,82` | Static preset/slider names (`"Day"`, `"Warmth"`, `"Brightness"`) remain inline literals outside `messages.rs`. | Optional follow-up when centralizing remaining static view strings. |
| RD11-03 | `nit` | `app/src/ui/hero.rs:120` | Grain speckles redraw on canvas invalidation (only during the 250 ms animation or resize; zero idle CPU). | Optional: wrap static grain in `canvas::Cache` if ever profiled. |

## Verification Checklist

- **TDD order:** `7827287` before `812d6d6`; `35cf970` before `6fc66a5`. **OK**
- **OFL font + license:** `assets/cormorant-garamond-subset.ttf` (`29,780` bytes) + `assets/OFL-CormorantGaramond.txt`. **OK**
- **No `unwrap`/`expect`/`panic`/`unsafe`, <= 300 lines/file:** **OK**
- **Zero idle CPU animation & reduced motion (`duration_ms == 0` -> instant `to`):** **OK**
- **Accessibility (WCAG AA tests passing, `✓` + amber underline active-only cue):** **OK**
