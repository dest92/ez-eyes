# QA Code Review 0025 — `feat/f005-wayland` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-dev2` (`0ce7d18` WIP -> `53a4883` merge `main`)
- **Spec:** `F:/Trabajo/ezeyes-dev2/docs/specs/f005-wayland.md` (approved in `review-0015-f005-spec.md`)

## Verdict: **PASS**

Clean, pure-Rust `wlr-gamma-control-unstable-v1` backend (`wayland-client` `0.31.15` without `system`/`libwayland`, `wayland-protocols-wlr` `0.3.12`, **zero `unsafe`**), faithfully implementing `AC1`–`AC9`, passing host and `x86_64-unknown-linux-gnu` strict Clippy checks, and cleanly unlinking temp FDs immediately on creation. Ready to merge (note cross-cutting `XPLAT-01` and TDD commit-order note below).

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo clippy --locked -p ezeyes-platform --all-targets --all-features --target x86_64-unknown-linux-gnu -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 87 passed, 0 failed, 5 ignored (7 Wayland unit tests are `cfg(target_os = "linux")` — run on Linux CI) |
| `python scripts/check.py` (all 5 checks) | `0` | `file-size` (`wayland.rs`: 297 lines), `architecture`, `just-recipes`, `line-endings`, `spec-names`: all OK |

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F5C-01 | `minor` | Commit `0ce7d18` | WIP commit bundled tests (`wayland_tests.rs`, `wayland_hw.rs`) and implementation (`wayland.rs`) together instead of separate red-test-before-feat commits. | Tests genuinely cover `AC1`–`AC7` against the real helpers; noted as a process deviation from the Windows-first pause. | Existing 7 tests in `wayland::tests`. |
| XPLAT-01 | `minor` | `crates/ezeyes-platform/src/lib.rs:14-18` | Cross-cutting bug: on non-Windows targets (Linux/macOS), `local_utc_offset_secs()` falls back to `0` (UTC), reintroducing `F8C-01` for scheduled transitions. | Track as a dedicated cross-platform follow-up (Unix local UTC offset). | Deterministic eval with non-zero Unix offset. |
| F5C-02 | `nit` | `crates/ezeyes-platform/src/wayland.rs:297` | At 297 / 300 lines. | Split before adding any future functionality. | N/A |
| F5C-03 | `nit` | `crates/ezeyes-platform/src/wayland.rs:182-186` | `apply` performs 3 `roundtrip` calls (start, after `acquire_control`, after `set_gamma`). | Safe and deterministic; optional optimization later if measured. | N/A |

## Hard Rules Checklist

- Pure Rust, zero `libwayland`, zero `unsafe`: **OK**
- Missing manager -> `Error::Unsupported` (GNOME/KDE): **OK**
- Exclusive `failed` event marks output unavailable without affecting healthy outputs: **OK**
- Idempotent `restore` destroys proxy; `Drop` destroys all proxies and flushes without panicking: **OK**
- Determinism (`wayland_tests.rs` pure CPU tests; `wayland_hw.rs` `#[ignore = "needs display"]`): **OK**
- No `unwrap`/`expect`/`panic`/unchecked indexing, <= 300 lines/file: **OK**
