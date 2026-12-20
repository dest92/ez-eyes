# QA Spec Review 0018 — F008 (`f008-ui-tray.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-f008/docs/specs/f008-ui-tray.md`
- **Checked against:** `docs/specs/TEMPLATE.md`, `docs/concurrency.md`, `docs/error-handling.md`, `.claude/skills/iced-ui/SKILL.md`, and ultraminimalism rules.

## Verdict: **APPROVED** (with non-blocking AC-trim suggestion)

Solid, well-scoped Windows-first Iced daemon + tray spec matching the single-writer, latest-wins preview backpressure, 40 ms debounce, reliable committed/shutdown channel, and chained panic-hook restoration contracts. Clean minimal `app/src/` layout (5 small modules) and zero speculative traits.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Action |
| --- | --- | --- | --- | --- |
| F8-01 | `minor` | `AC1`–`AC17` | 17 ACs is slightly heavy for one slice. `AC17` duplicates the standard DoD `just check-all` gate; `AC2`+`AC3` (slider bounds) and `AC9`+`AC10` (window/tray intents) could each be combined without losing coverage. | Optional: trim to ~14 crisp ACs (fold `AC3` into `AC2`, `AC9`+`AC10`, drop `AC17`) during or before TDD. |
| F8-02 | `minor` | Notes (`app/src/` layout) | Parallel `F007` adds `app/src/lib.rs` (exporting `config`) and `app/Cargo.toml` deps (`directories`, `serde`, `thiserror`, `toml`). | Coordinate integration cleanly so `app/src/lib.rs` exports `config`, `ui`, and `worker` with zero overlap. |
| F8-03 | `nit` | `AC14` | `single_instance_blocks_second_process` may spawn a process or interact with OS locks. | Ensure it is isolated/deterministic or marked `#[ignore = "needs display"]` so `just deterministic` stays flake-free. |

## Checklist

- Filename `f008-ui-tray.md`: lowercase `fNNN-slug.md`. **OK**
- Template compliance (`Status`, `US`, `Given/When/Then`, `Out of scope`, `Notes`). **OK**
- `iced::daemon` + `tiny-skia`, window destroyed on close without quitting (`iced-ui` skill). **OK**
- Backpressure (`docs/concurrency.md`): capacity-1 latest-wins preview slot, 40 ms debounce, reliable bounded command channel, priority `AtomicBool` shutdown. **OK**
- Restoration (`docs/error-handling.md`): chained panic hook with no reentrant locks / no direct gamma calls, explicit `engine.shutdown()`, `Engine::drop` on unwind. **OK**
- Minimal F007 seam (`State::new` + `Msg::ExternalTone`), zero speculative traits. **OK**
