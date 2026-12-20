# QA Code Review 0007 — `feat/f003-windows` (Before Push)

- **Date:** 2026-12-20
- **Reviewer:** QA (independent code review before push, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Branch:** `feat/f003-windows` (`chore/harness-scaffolding..HEAD`)
- **Commits:** `fc00347` (red tests + stubs) -> `bebb190` (implementation)
- **Spec:** `F:/Trabajo/ezeyes-f003/docs/specs/f003-windows-gamma.md` (approved in `review-0005-f003-spec.md`)
- **Environment:** Windows x86_64, `rustc 1.98.1`, `cargo 1.98.1`, `Python 3.13.2`.

## Verdict: **PASS**

Clean, minimal, safe-by-default Windows GDI backend with strict `unsafe` isolation (`windows_gdi.rs` only, compiler-enforced `// SAFETY:` comments, RAII `DcGuard`). Ready to push (note rebase onto `feat/f001-presets` `Ramp` accessors during integration and minor AC6 readback follow-up below).

## TDD Evidence

- **Test commit (`fc00347`):** Added all 5 deterministic unit tests (`windows.rs`), `windows_hw.rs`, and minimal compiling **stubs** returning `Err(Error::Unsupported)` / `Vec::new()` / `Ramp::identity` (no real implementation logic). All 5 unit tests genuinely fail against the stubs before `bebb190`.
- **Implementation commit (`bebb190`):** Replaced stubs with the real `windows.rs` and `windows_gdi.rs` implementation.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean (including `#![deny(clippy::undocumented_unsafe_blocks)]` in `windows_gdi.rs`) |
| `cargo test --locked --workspace --all-features` | `0` | 15 passed (`regressions`: 5, `smoke`: 1, `ramp`: 4, `windows::tests`: 5), 0 failed, 2 ignored (`windows_hw` — not run) |
| `python scripts/check.py file-size` | `0` | `file-size: OK` |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F3C-01 | `minor` | `crates/ezeyes-platform/tests/windows_hw.rs:28-44` | **AC6 readback gap:** Spec `AC6` specifies that native readback confirms the mild ramp took effect and matches the pre-apply baseline exactly after `restore`. The current `mild_ramp_roundtrip_restores_original` test only checks `apply`/`restore` `Result` values (no `GetDeviceGammaRamp` readback). | Add a minimal readback assertion (using `windows_gdi::get_gamma_ramp` via a test-only helper or noting it as pending a readback API in `f003-windows-gamma.md`). | `windows_hw::mild_ramp_roundtrip_restores_original` (`#[ignore = "needs display"]`). |
| F3C-02 | `minor` | `crates/ezeyes-platform/src/windows.rs:41-58` | Accesses `ramp.r`/`ramp.g`/`ramp.b` directly against `chore/harness-scaffolding`; will need updating to `r()`/`g()`/`b()` and `Ramp::from_raw_for_test` when rebasing onto `feat/f001-presets` (as anticipated in spec `Requests`). | Rebase cleanly onto `feat/f001-presets` during integration. | Existing `ramp_raw_roundtrip`, `ramp_rejects_wrong_length`, `ramp_rejects_ragged_channels`. |
| F3C-03 | `nit` | `crates/ezeyes-platform/src/windows.rs:59-67` | `alloc_id` loops `for _ in 0..=u32::MAX` with `wrapping_add`; immediately returns in practice for real display counts. Safe and overflow-free. | No change needed. | N/A |

## Hard Rules Checklist

- English-only: **OK**
- File size (`<= 300` lines): `windows.rs` (204), `windows_gdi.rs` (109), `windows_hw.rs` (44). **OK**
- `unsafe` isolation: `#![allow(unsafe_code)]` only in `windows_gdi.rs`; `#![deny(clippy::undocumented_unsafe_blocks)]` enabled; every `unsafe` block has a clear `// SAFETY:` comment; RAII `DcGuard` calls `DeleteDC` on every exit path. **OK**
- No production `unwrap`/`expect`/`panic`: **OK** (only `unwrap_or(info.szDevice.len())`)
- No speculative abstractions / no traits added: **OK**
- Hardware tests marked `#[ignore = "needs display"]`: **OK**

## Round 2

- **Date:** 2026-12-20
- **Branch / HEAD:** `feat/f003-windows` (`d9e374b`, rebased onto `feat/f001-presets`)
- **Verdict:** **PASS**

| ID | Status | Verification |
| --- | --- | --- |
| F3C-01 | **FIXED** | `windows::tests::mild_ramp_roundtrip_restores_original` (`#[ignore = "needs display"]`) now reads back via `windows_gdi::get_gamma_ramp` before `apply`, after `apply` (verifies `read_applied == mild_raw`), and after idempotent `restore` (verifies `read_restored == baseline`), while keeping `windows_gdi` private. |
| F3C-02 | **FIXED** | Rebased cleanly onto `feat/f001-presets` using `ramp.r()`/`g()`/`b()`, `Ramp::new(...)`, and `Ramp::from_raw_for_test(...)`. |

### Round 2 Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 28 passed (`regressions`: 5, `smoke`: 1, `presets`: 12, `q0004`: 1, `ramp`: 4, `windows::tests`: 5), 0 failed, 2 ignored (`mild_ramp_roundtrip_restores_original`, `contract_passes`) |
| `python scripts/check.py file-size` | `0` | `file-size: OK` (`windows.rs`: 251 lines, `windows_gdi.rs`: 109 lines, `windows_hw.rs`: 26 lines) |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |

Ready to push.
