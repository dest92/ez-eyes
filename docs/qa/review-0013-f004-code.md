# QA Code Review 0013 — `feat/f004-linux-x11` (Before Push)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before push, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-platform` (`812966b` spec -> `a502739` tests + stubs -> `d4ec323` impl)
- **Base:** `feat/f001-presets`

## Verdict: **PASS**

Clean, pure-Rust XRandR backend (`x11rb` `0.14.0`, zero C linkage, zero `unsafe`) passing both host and `x86_64-unknown-linux-gnu` strict Clippy checks. Ready to push.

## TDD Evidence

- `812966b`: approved spec committed first.
- `a502739`: tests + compiling stubs committed before implementation.
- `d4ec323`: implementation.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo clippy --locked -p ezeyes-platform --all-targets --all-features --target x86_64-unknown-linux-gnu -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 23 passed, 0 failed, 0 ignored (X11 unit tests gated by `cfg(target_os = "linux")` — run on Linux CI) |
| `python scripts/check.py file-size` | `0` | `file-size: OK` (`x11.rs`: 289 lines) |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |

> Note: `spec-names` is on `fix/q0006-spec-filenames`, not yet merged into `feat/f001-presets`.

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F4C-01 | `nit` | `crates/ezeyes-platform/src/x11.rs:226-288` | Pure X11 helper tests sit behind `#[cfg(target_os = "linux")]` (via `lib.rs`), so they do not execute on Windows hosts and rely on Linux CI. | Acceptable per spec; verify green on Linux CI matrix after push. | Existing 4 tests in `x11::tests`. |
| F4C-02 | `nit` | `crates/ezeyes-platform/tests/x11_contract.rs` | Opt-in hardware test properly reads back original ramp before and after `contract` and repeated `restore`. | Run opt-in on native X11 session when available. | `x11_contract` (`#[ignore = "needs display"]`). |

## Hard Rules Checklist

- English-only, <= 300 lines/file, zero `unsafe`, no `unwrap`/`expect`/`panic`: **OK**
- Capture-before-write, idempotent `restore`, best-effort `Drop`, typed `Error` mapping: **OK**
- Pure-Rust `x11rb`, target-gated dep, zero speculative traits: **OK**
