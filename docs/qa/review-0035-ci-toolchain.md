# QA Code Review 0035 — `fix/ci-toolchain` (`5ddec59`, Before Push)

- **Date:** 2026-12-20
- **Reviewer:** QA (quick review before push)
- **Branch / Commit:** `fix/ci-toolchain` (`5ddec59`) in `F:/Trabajo/ezeyes`

## Verdict: **PASS**

Minimal, well-justified fix eliminating CI/local toolchain drift. Pinning `1.100.1` + eval `q0040` (`scripts/check.py toolchain`) permanently prevents moving-channel surprises. Ready to push.

## Specific Judgments

1. **`assert_is_empty = "allow"` in `Cargo.toml`:** **Acceptable.** Explicitly justified (`assert!(x.is_empty())` reads clearer than `assert_eq!(x, [] as [T; 0])`), affects zero safety/correctness invariants, and does not undermine the no-drift contract now that `rust-toolchain.toml` is pinned and enforced by `q0040`.
2. **`#[cfg_attr(not(target_os = "windows"), allow(unused_mut))]` in `app/src/main.rs:116`:** **Minimal and clean.** Only the Windows `tray::Tray::init` branch mutates `ui_state`; scoping the allow strictly to `not(target_os = "windows")` keeps Windows strict with zero unnecessary refactoring.
3. **Eval `q0040` (`scripts/check.py toolchain`):** Clean stdlib regex requiring exact `X.Y.Z` version, wired into `justfile` `check-all`. Exits `0` (`toolchain: OK`).

## Checks Run

| Command | Exit code | Result |
| --- | :---: | --- |
| `python scripts/check.py toolchain` | `0` | `toolchain: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| CT-01 | `nit` | `app/src/main.rs:116` | Uses `#[allow(unused_mut)]` (consistent with `cfg_attr` target-specific pattern; `#[expect]` could warn if a future non-Windows tray mutates `ui_state`, which would actually be a helpful prompt). | Optional: fine as-is. |
