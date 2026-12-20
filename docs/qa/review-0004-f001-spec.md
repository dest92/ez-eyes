# QA Spec Review 0004 — F001 (`f001-presets.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** [f001-presets.md](../../docs/specs/f001-presets.md)
- **Checked against:** [TEMPLATE.md](../specs/TEMPLATE.md), [sdlc.md](../sdlc.md), [features.json](../features.json), [blue-light-science.md](../research/blue-light-science.md), [review-0001.md](review-0001.md) (R04).

## Verdict: **APPROVED**

The spec is concise, well-structured, deterministic, and faithfully grounded in [blue-light-science.md](../research/blue-light-science.md). Every acceptance criterion (`AC1`–`AC12`) maps to a concrete test name, scope and out-of-scope boundaries are crisp, and there are no speculative abstractions or unnecessary traits/dependencies.

## QA Approvals Recorded

- **Brightness defaults confirmed:** `Day = 1.00`, `Evening = 0.65`, `Night = 0.40`, `LateNight = 0.20` (all within research §4 ranges).
- **R04 encapsulation decision confirmed:** Keep `Ramp`'s `r`, `g`, `b` fields **private** with `Ramp::new` and `r()/g()/b()` accessors. Update the two existing regression evals (`tests/regressions/q0003_contract_rejects_mismatched_channels.rs:21` and `tests/regressions/t0000_restore_after_failed_apply.rs:12,20`) in the same commit to use the new API / a small `testing`-feature helper rather than leaving `Ramp` fields `pub`.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Suggested Action |
| --- | --- | --- | --- | --- |
| F1-01 | `minor` | Notes (R04 callsite note) | Cross-crate callsites in `q0003` and `t0000` must be updated when `Ramp` is encapsulated. | Decided above: encapsulate `Ramp` and update both regression tests in the same commit. |
| F1-02 | `nit` | `AC5` | Tolerance `1e-3` is slightly looser than the 4-decimal table values in research §6.2. | Optional: tighten to `1e-4` (or keep `1e-3` if intentional). |
| F1-03 | `nit` | `AC8` | "strictly bounded between endpoints" is slightly imprecise for `from == to` or `t` at endpoints. | Read as inclusive `[min(a, b), max(a, b)]`. |
| F1-04 | `nit` | `AC10` | `Ramp::from_tone` returns `Err(Error::BadRamp)` for `len < 2`, while existing `Ramp::identity` clamps `len < 2` to `2`. | Keep `Ramp::identity` behavior unchanged (or document the distinction clearly). |
| F1-05 | `nit` | Notes (`q0004`) | `q0004_ramp_rejects_ragged_channels` lives in `crates/ezeyes-core/tests/`. | Fine per `tests/regressions/README.md`; record its path in `docs/progress.md` when closing `F001`. |

## Checklist

- Filename `f001-presets.md`: lowercase `<issue>-<slug>`. **OK**
- Template compliance (`Status`, `US`, `Given/When/Then` table, `Out of scope`, `Notes`). **OK**
- Research values (Kelvin `1000..=6500`, brightness `[0.15, 1.00]`, 56-entry Ingo Thies CIE 1931 LUT, exact D65 identity, mired + smoothstep). **OK**
- R04 tracked (`US4`, `AC11`, `q0004_ramp_rejects_ragged_channels`). **OK**
- No speculative abstractions, no new deps, no traits. **OK**
