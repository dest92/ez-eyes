# QA Spec Review 0011 — F006 (`f006-macos-gamma.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-sci/docs/specs/f006-macos-gamma.md`
- **Checked against:** `docs/specs/TEMPLATE.md`, `docs/sdlc.md`, `docs/error-handling.md`, `docs/research/platform-apis.md` §2.4 & §2.6, and ultraminimalism rules.

## Verdict: **APPROVED**

Clean, minimal macOS CoreGraphics spec using `objc2-core-graphics` (`0.3.2`) with deterministic pure helper tests and opt-in hardware contract testing.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Action |
| --- | --- | --- | --- | --- |
| F6-01 | `nit` | Notes (Unsafe isolation) | Spec specifies `// SAFETY:` comments on FFI wrappers. | Add `#[deny(clippy::undocumented_unsafe_blocks)]` to the FFI module (matching F003) so Clippy enforces it automatically. |
| F6-02 | `nit` | `AC5`, `AC6` | Unit tests verify snapshot preservation and idempotent restore. | Keep the snapshot state-machine helper concrete and private inside `macos.rs` (no speculative public trait). |

## Checklist

- Filename `f006-macos-gamma.md`: lowercase `fNNN-slug.md`. **OK**
- Template compliance (`Status`, `US`, `Given/When/Then`, `Out of scope`, `Notes`). **OK**
- Every AC (`AC1`–`AC9`) mapped to a concrete test name. **OK**
- Uses `objc2-core-graphics` `0.3.2` (not deprecated `core-graphics`). **OK**
- Capture-before-write, idempotent `restore`, `Drop` with `CGDisplayRestoreColorSyncSettings` fallback. **OK**
- Target-gated dependencies and clean scope boundaries. **OK**
