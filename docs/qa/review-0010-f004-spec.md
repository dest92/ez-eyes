# QA Spec Review 0010 — F004 (`f004-linux-x11.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-platform/docs/specs/f004-linux-x11.md`
- **Checked against:** `docs/specs/TEMPLATE.md`, `docs/sdlc.md`, `docs/error-handling.md`, `docs/research/platform-apis.md` §2.2, and ultraminimalism rules.

## Verdict: **APPROVED**

Clean, minimal, pure-Rust X11 XRandR spec (`x11rb` `0.14.0`, zero C linkage, zero `unsafe`) with deterministic pure helper tests and opt-in hardware contract testing.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Action |
| --- | --- | --- | --- | --- |
| F4-01 | `nit` | `AC5`, `AC6` | Both ACs reference `ezeyes_platform::x11_contract`. | Acceptable provided the single ignored test covers both `testing::contract` and exact readback/non-linear baseline restoration. |

## Checklist

- Filename `f004-linux-x11.md`: lowercase `fNNN-slug.md`. **OK**
- Template compliance (`Status`, `US`, `Given/When/Then`, `Out of scope`, `Notes`). **OK**
- Every AC (`AC1`–`AC7`) mapped to a test/check. **OK**
- Protocol details match `platform-apis.md` §2.2 (`RRQueryVersion` >= 1.3, `RRGetCrtcGamma`, `RRSetCrtcGamma`). **OK**
- Capture-before-write, idempotent `restore`, best-effort `Drop`, typed `Error` mapping. **OK**
- Zero `unsafe`, zero speculative traits, target-gated dependencies. **OK**
