# QA Spec Review 0005 — F003 (`F003-windows-gamma.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-f003/docs/specs/F003-windows-gamma.md`
- **Checked against:** `docs/specs/TEMPLATE.md`, `docs/sdlc.md`, `docs/features.json`, `docs/research/platform-apis.md`, and ultraminimalism rules.

## Verdict: **CHANGES REQUESTED**

The spec is well-scoped, cleanly isolates Win32 `unsafe` FFI in `windows_gdi.rs`, and has clear user stories and out-of-scope boundaries. Three small revisions are requested before starting TDD:

## Findings

| ID | Severity | Location | Finding | Required Change |
| --- | --- | --- | --- | --- |
| F3-01 | `minor` | Filename `F003-windows-gamma.md` | Uppercase `F003` diverges from the lowercase `<issue>-<slug>` convention used in `f001-presets.md` and `tests/regressions/README.md`. | Rename to `docs/specs/f003-windows-gamma.md`. |
| F3-02 | `major` | `AC1`, `AC5`–`AC10` & Notes | Tests claim deterministic unit verification of Win32 call ordering, capture failures, error mapping, and `Drop` restoration without specifying **how** native calls are intercepted while respecting the *"no speculative public traits"* rule. | State the concrete test seam in Notes (e.g., `pub(crate)` generic `WindowsGamma<B>` or `#[cfg(test)]` closures/fake inside `windows.rs`, keeping the public `WindowsGamma` concrete and trait-free). |
| F3-03 | `minor` | `AC11`, `AC12`, Out of scope | (a) `AC12` runs `testing::contract` (`dim.b /= 2`), which may trigger Windows' default ~3400 K `GdiIccGammaRange` rejection on stock machines without that registry key, causing `apply` to return `FALSE` / `Error::Unsupported`. (b) `AC11` says `clippy --all-targets -- -D warnings` verifies `// SAFETY:` comments, but `clippy::undocumented_unsafe_blocks` is a restriction lint (not enabled by `pedantic`). | (a) Explicitly note the ~3400 K `GdiIccGammaRange` caveat for `AC12` hardware runs and confirm follow-up read-only detection stays tracked. (b) Specify whether `AC11` adds `#[deny(clippy::undocumented_unsafe_blocks)]` in `windows_gdi.rs` or checks `// SAFETY:` in `module_check`. |
| F3-04 | `nit` | `AC2`, `AC4` & Requests | `F001` will likely encapsulate `Ramp`'s `r`/`g`/`b` fields behind `Ramp::new` and `r()`/`g()`/`b()` accessors (resolving QA `R04`). | Keep `windows.rs` using slice accessors (`r()`, `g()`, `b()`) once `F001` lands, and `testing` helper for constructing ragged ramps in tests. |

## Checklist

- Template compliance (`Status`, `US`, `Given/When/Then` table, `Out of scope`, `Notes`). **OK**
- Every AC mapped to a test name. **OK** (clarify `AC11` mechanism in F3-03)
- Win32 GDI 256-entry `[[u16; 256]; 3]` layout & RAII `HDC` guard. **OK**
- Never modifies `HKLM\...\GdiIccGammaRange` automatically. **OK**
- Minimal `windows` crate features (`Win32_Foundation`, `Win32_Graphics_Gdi`), HDR/ACM/`MHC2` and power listeners cleanly out of scope. **OK**
- Filename convention: **Fix (F3-01)**
- Deterministic test seam specified without speculative public trait: **Fix (F3-02)**

## Round 2

- **Date:** 2026-12-20
- **Spec:** `F:/Trabajo/ezeyes-f003/docs/specs/f003-windows-gamma.md`
- **Verdict:** **APPROVED**

| ID | Status | Verification |
| --- | --- | --- |
| F3-01 | **FIXED** | Renamed to lowercase `docs/specs/f003-windows-gamma.md`. |
| F3-02 | **FIXED** | Pure logic (`ramp_to_raw`, `raw_to_ramp`, `sync_displays`, `unknown_display_returns_no_display`) tested deterministically with zero speculative traits; FFI call ordering and baseline restoration honestly covered by `#[ignore = "needs display"]` hardware tests. |
| F3-03 | **FIXED** | Stock Windows ~3400 K `GdiIccGammaRange` caveat documented for `AC11` plus `AC6` (`mild_ramp_roundtrip_restores_original`) for stock-OS native readback; `#[deny(clippy::undocumented_unsafe_blocks)]` specified in `windows_gdi.rs` for `AC10`. |
| F3-04 | **FIXED** | Alignment with `F001` `Ramp` encapsulation explicitly tracked under `Requests`. |

No remaining blockers or required changes. Ready to proceed to TDD.
