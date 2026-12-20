# QA Spec Review 0019 — F009 (`f009-design-system.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-ds/docs/specs/f009-design-system.md`
- **Checked against:** `docs/specs/TEMPLATE.md`, `.claude/skills/iced-ui/SKILL.md`, `docs/research/blue-light-science.md`, and ultraminimalism rules.

## Verdict: **APPROVED**

Concise, cohesive, ultra-minimal design system spec with a tight role-token set (no token zoo), zero bundled font/image bloat, honest non-medical copy rules, CVD-safe non-color cues, and fully deterministic CPU-only tests (`AC1`–`AC9`) for WCAG AA contrast, warmth, scaling, reduced motion, and Iced palette mapping.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Action |
| --- | --- | --- | --- | --- |
| F9-01 | `nit` | `AC1` vs `AC5` | `AC1` forbids `#FFFFFF` in the palette tokens while `AC5` maps `Tone::DAY` (`6500 K`) to neutral D65 `[1.0, 1.0, 1.0]`. | Keep `AC1` scoped strictly to dark/light UI role tokens (not dynamic tone swatches). |
| F9-02 | `nit` | Notes (F008 coordination) | Uses `app/src/ui/mod.rs` + `app/src/ui/theme.rs`, whereas `F008` plans `app/src/ui.rs` (both cannot coexist in Rust). | Align module layout (`ui/mod.rs` + `ui/theme.rs`) when merging `F008` and `F009`. |
| F9-03 | `nit` | Notes (`iced` features) | `iced = { version = "0.14", default-features = false, features = ["tiny-skia"] }` may need minimal widget/style features enabled for `button`/`slider`/`toggler` style helpers. | Confirm exact minimal features compile with `cargo check` and `cargo deny`. |
| F9-04 | `nit` | Header | `F009` is not yet an entry in `docs/features.json`. | Add `F009` entry or track under `F008` when integrating. |

## Checklist

- Filename `f009-design-system.md`: lowercase `fNNN-slug.md`. **OK**
- Template compliance (`Status`, `US`, `Given/When/Then`, `Out of scope`, `Notes`). **OK**
- Ultra-minimal token set (8 core role tokens, 4 px spacing unit, system fonts). **OK**
- Deterministic CPU-only testability (`AC1`–`AC9`, WCAG 2.1 contrast `>= 4.5:1` / `>= 3.0:1`). **OK**
- CVD-safe luminance/border-weight cues & no medical/CVD-correction claims. **OK**
- Zero business logic in `app::ui::theme`, zero speculative abstractions. **OK**
