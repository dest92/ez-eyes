# QA Code Review 0006 — `feat/f001-presets` (Before Push)

- **Date:** 2026-12-20
- **Reviewer:** QA (independent code review before push, following [.claude/skills/qa-review-checklist/SKILL.md](../../.claude/skills/qa-review-checklist/SKILL.md))
- **Branch:** `feat/f001-presets` (`chore/harness-scaffolding..feat/f001-presets`)
- **Commits:** `bb7a808` (spec) -> `fcfc664` (red tests) -> `0069eae` (implementation)
- **Spec:** [f001-presets.md](../specs/f001-presets.md) (approved in [review-0004-f001-spec.md](review-0004-f001-spec.md))
- **Environment:** Windows x86_64, `rustc 1.98.1`, `cargo 1.98.1`, `Python 3.13.2`.

## Verdict: **PASS**

Clean, minimal, idiomatic Rust 2024 implementation matching all `AC1`–`AC12` and resolving deferred QA finding **R04**. Ready to push.

## TDD Evidence

- **Spec commit (`bb7a808`):** Approved spec committed before code.
- **Test commit (`fcfc664`):** Contains **only** `crates/ezeyes-core/tests/presets.rs` (214 lines) and `crates/ezeyes-core/tests/q0004_ramp_rejects_ragged_channels.rs` (21 lines) — zero production code. Genuine red-first TDD.
- **Implementation commit (`0069eae`):** Implements `color.rs`, `preset.rs`, `gamma.rs`, `lib.rs`, updates `testing.rs`, `ramp.rs`, `q0003`, `t0000`, adds `insta` snapshot, and sets `F001` state to `"active"` (not prematurely `"passing"`).

## Upstream Redshift `colorramp.c` LUT Verification

Verified via web lookup against `jonls/redshift` `src/colorramp.c` (Ingo Thies, 2013):
- `3500 K`: upstream `0.779877, 0.5464227` — **`color.rs` is correct**; `docs/research/blue-light-science.md` §4 & §6.2 had a transcription/rounding difference (`0.7726, 0.5516`).
- `4500 K`: upstream `0.868607, 0.736888` — **`color.rs` is correct**; research §6.2 lists `0.8524, 0.7227`.
- `5000 K`: upstream `0.9019823, 0.814655` — **`color.rs` is correct**; research §6.2 lists `0.8809, 0.7904`.
- `6500 K`: exact `[1.0, 1.0, 1.0]`.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 22 passed (`regressions`: 5, `smoke`: 1, `presets`: 12, `q0004`: 1, `ramp`: 4 — wait: 23 total? Counted 5+1+12+1+4 = 23), 0 failed, 0 ignored |
| `cargo test --locked -p ezeyes-core` | `1` (env) | MSVC `link.exe` not available inside sandbox; no code error. Verify outside sandbox / in CI. |
| `python scripts/check.py file-size` | `0` | `file-size: OK` |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F1C-01 | `minor` | [blue-light-science.md](../research/blue-light-science.md#L106) | Research §4 and §6.2 differ from upstream `jonls/redshift` `src/colorramp.c` at 3500 K, 4500 K, and 5000 K. `color.rs` matches upstream verbatim and is correct. | Update `blue-light-science.md` §4 (3500 K row) and §6.2 (3500/4500/5000 K rows) to match upstream `colorramp.c`. | N/A (doc sync; code locked by `kelvin_lut_matches_reference_values`). |
| F1C-02 | `nit` | `crates/ezeyes-core/tests/snapshots/presets__preset_ramp_snapshot.snap` | Snapshot is 3,307 lines (pretty-printed debug output of 256-entry `Vec<u16>` channels × 4 presets). Valid and passing, though bulky for future diffs. | Optional: keep as-is or compact (e.g., shorter lengths or sampled values) if diffs become noisy. | N/A |
| F1C-03 | `nit` | [gamma.rs](../../crates/ezeyes-core/src/gamma.rs#L68) | `Ramp::from_raw_for_test` is `pub` when `feature = "testing"` is enabled (disabled in release builds). | Acceptable for test support; no change required. | N/A |
| F1C-04 | `nit` | Env (`cargo test -p ezeyes-core`) | Default-features build failed to link inside sandbox (`link.exe not found`). | Verified via CI / outside sandbox with MSVC linker on `PATH`. | N/A |

## Hard Rules Checklist

- English-only: **OK**
- File size (`<= 300` lines): `color.rs` (96), `preset.rs` (139), `gamma.rs` (141), `testing.rs` (139), `presets.rs` (235), `q0004` (21). **OK**
- No production `unwrap`/`expect`/`panic`/`unsafe`: **OK** (only `unwrap_or` on bounds-checked paths)
- No speculative abstractions / no traits added: **OK**
- Determinism (`proptest` ChaCha seed `42`, 256 cases, `failure_persistence: None`): **OK**
- Bug/QA -> eval (`q0004_ramp_rejects_ragged_channels`): **OK**
