# QA Code Review 0014 — `feat/f006-macos-gamma` (Before Push)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before push, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-sci` (`524825f` spec -> `8c52248` tests + stubs -> `e898171` impl)
- **Base:** `feat/f001-presets`

## Verdict: **FAIL** (one small `Drop` short-circuit bug `F6C-01` to fix before push)

Overall very clean and well-structured (`objc2-core-graphics` `0.3.2`, compiler-enforced `// SAFETY:` comments, cross-target macOS Clippy clean, 7 pure unit tests running on Windows), with one real correctness issue in `Drop for MacosGamma`.

## TDD Evidence

- `524825f`: approved spec committed first.
- `8c52248`: tests + stubs committed before implementation.
- `e898171`: implementation.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo clippy --locked -p ezeyes-platform --all-targets --all-features --target aarch64-apple-darwin -- -D warnings` | `0` | Clean (including `#![deny(clippy::undocumented_unsafe_blocks)]`) |
| `cargo test --locked --workspace --all-features` | `0` | 30 passed (`macos::tests`: 7), 0 failed, 0 ignored |
| `python scripts/check.py file-size` | `0` | `file-size: OK` (`macos.rs`: 297 lines) |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |

> Note: `spec-names` is on `fix/q0006-spec-filenames`, not yet merged into `feat/f001-presets`.

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F6C-01 | `minor` | `crates/ezeyes-platform/src/macos.rs:212-222` | `Drop for MacosGamma` uses `.any(...)`, which **short-circuits** on the first display whose `ffi::set_table` returns `Err` and skips attempting per-display restoration for all remaining displays (violating AC8's *"Attempts per-display restoration of captured tables"* even though `ffi::restore_all()` runs as fallback). | Use `.fold(false, \|failed, id\| failed \| ...)` or a `for` loop so every captured display is attempted before falling back to `ffi::restore_all()`. | `f006_drop_attempts_all_displays` (pure helper test verifying every display is attempted when an earlier one fails). |
| F6C-02 | `nit` | `crates/ezeyes-platform/src/macos.rs:297` | At 297 / 300 lines. | Keep the `F6C-01` fix compact or move unit tests to a sibling file if needed to stay `<= 300`. | N/A |

## Hard Rules Checklist

- English-only, <= 300 lines/file: **OK** (`macos.rs` = 297)
- `unsafe` isolation (`mod imp::ffi` only, `#![deny(clippy::undocumented_unsafe_blocks)]`, `// SAFETY:` comments): **OK**
- No production `unwrap`/`expect`/`panic`, zero speculative traits: **OK**
- Restoration guarantee in `Drop`: **FAIL (`F6C-01`)**
