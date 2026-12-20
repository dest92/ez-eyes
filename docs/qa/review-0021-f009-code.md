# QA Code Review 0021 — `feat/design-system` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-ds` (`bcc38d2` spec -> `448515d` red tests -> `6b91456` impl)
- **Base:** `main` (`diff main...HEAD`)

## Verdict: **PASS**

Clean, ultra-minimal, low-blue dark-first design system with verified WCAG 2.1 contrast math, exact `iced::Theme` palette mapping, CVD-safe component style helpers, and zero bundled fonts or runtime changes. Ready to merge first (before `feat/f008-ui`).

## TDD Evidence

- `bcc38d2`: approved spec committed first.
- `448515d`: failing design-system contrast and token tests committed before implementation.
- `6b91456`: implementation (`app/src/ui/theme.rs`, `app/src/ui/mod.rs`, `docs/design-system.md`).

## WCAG 2.1 Contrast Ratio Math Verification

Inspected `app/tests/theme.rs:12-30`:
- `srgb_to_linear`: `<= 0.04045 -> c / 12.92`, else `((c + 0.055) / 1.055).powf(2.4)`. **Exact WCAG 2.1 formula.**
- `relative_luminance`: `0.2126 * R + 0.7152 * G + 0.0722 * B`. **Exact WCAG 2.1 formula.**
- `contrast_ratio`: `(hi + 0.05) / (lo + 0.05)`. **Exact WCAG 2.1 formula.**
- Palette warmth: all 8 role tokens in both `DARK` and `LIGHT` satisfy `R >= G >= B` and exclude pure black/white.
- Body text pairs: `>= 4.5:1`. UI border / active pairs: `>= 3.0:1`.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 69 passed (`theme`: 9), 0 failed, 2 ignored |
| `python scripts/check.py file-size` | `0` | `file-size: OK` (`theme.rs`: 254, `mod.rs`: 3) |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |
| `python scripts/check.py spec-names` | `0` | `spec-names: OK` |

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F9C-01 | `nit` | `app/src/ui/mod.rs` | Conflicts with `feat/f008-ui`'s `app/src/ui.rs` (plus `app/src/lib.rs`, `app/Cargo.toml`, and `app/src/style.rs`). | Merge F009 first, then move F008's `ui.rs` into `ui/mod.rs` alongside `pub mod theme;` and wire `view.rs` to `theme` (removing `style.rs`). | Existing `theme` + `ui` test suites. |
| F9C-02 | `nit` | `docs/features.json` | `F009` is not yet registered in `features.json`. | Add `F009` entry or link under `F008` during integration. | N/A |

## Hard Rules Checklist

- English-only, <= 300 lines/file, zero `unsafe`, no `unwrap`/`expect`/`panic`: **OK**
- Zero business logic in `theme.rs`, zero speculative abstractions, zero bundled fonts: **OK**
- Deterministic CPU-only tests (`theme`: 9 passed): **OK**
