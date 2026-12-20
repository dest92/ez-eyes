# QA Spec Review 0015 — F005 (`f005-wayland.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-dev2/docs/specs/f005-wayland.md`
- **Checked against:** `docs/specs/TEMPLATE.md`, `docs/sdlc.md`, `docs/error-handling.md`, `docs/research/platform-apis.md` §2.3, and ultraminimalism rules.

## Verdict: **APPROVED**

Clean, minimal, pure-Rust `wlr-gamma-control-unstable-v1` spec (`wayland-client` `0.31.x` without `system` feature, `wayland-protocols-wlr` `0.3.x`, zero `unsafe`) with crisp scope boundaries and clear compositor capability handling.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Action |
| --- | --- | --- | --- | --- |
| F5-01 | `nit` | `AC1`, `AC2`, `AC6`, `AC7` | Deterministic unit tests verify registry/output/control failure state. | Keep those state helpers concrete and private inside `wayland.rs` (no speculative public trait). |

## Checklist

- Filename `f005-wayland.md`: lowercase `fNNN-slug.md`. **OK**
- Template compliance (`Status`, `US`, `Given/When/Then`, `Out of scope`, `Notes`). **OK**
- Every AC (`AC1`–`AC9`) mapped to concrete unit and/or `#[ignore]` hardware tests. **OK**
- Protocol details match `platform-apis.md` §2.3 (`3 * gamma_size * size_of::<u16>()`, exclusive `failed` event, auto-restore on proxy destroy / socket close). **OK**
- Zero `unsafe`, target-gated pure-Rust deps, GNOME/KDE D-Bus cleanly out of scope. **OK**
