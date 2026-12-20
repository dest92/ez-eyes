# QA Review 0002 — Re-review Round 2

- **Date:** 2026-12-20
- **Reviewer:** QA (independent re-review following [.claude/skills/qa-review-checklist/SKILL.md](../../.claude/skills/qa-review-checklist/SKILL.md))
- **Previous review:** [review-0001.md](review-0001.md)
- **Environment:** Windows x86_64, `rustc 1.98.1`, `cargo 1.98.1`, `Python 3.13.2`. `just` and `cargo-deny` are still not on `PATH` in this session.
- **Git state:** Uncommitted initial tree on `main` (no commits yet).

## Verdict: **PASS**

All `major` and `minor` findings from [review-0001.md](review-0001.md) are resolved (with **R04** properly deferred and tracked under `F001`), all required non-doc evals (`q0001`, `q0003`, `q0005`) exist and pass, the redundancy items are cleaned up, [README.md](../../README.md) accurately reflects the repository, and every runnable gate exits `0`.

## Command Execution Evidence

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 10 passed (`regressions`: 5, `smoke`: 1, `ramp`: 4), 0 failed, 0 ignored |
| `cargo test --locked -p ezeyes-core` | `0` | 2 passed (`ramp`: 2, default features without `testing`) |
| `python scripts/check.py file-size` | `0` | `file-size: OK` |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` (`q0001`) |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` (`q0005`) |

> **Environment caveat:** `just` and `cargo-deny` are not on standard `PATH` here, so `just check-all` and `cargo deny check` rely on CI / local PATH installation per [AGENTS.md](../../AGENTS.md#commands). All underlying Cargo and Python gates passed directly.

## Per-Finding Status (`review-0001.md`)

| ID | Severity | Status | Eval | Verification Notes |
| --- | --- | --- | --- | --- |
| R01 | `major` | **FIXED** | `q0001` (`scripts/check.py just-recipes`) | [justfile](../../justfile#L23-L25) defines `deterministic` (runs workspace all-features and `ezeyes-core` default-features), aliases `test: deterministic`, and wires `deterministic` into `init` and `check-all`. `just-recipes: OK`. |
| R02 | `major` | **FIXED** | N/A (doc-only; see `N02`) | [platform-apis.md](../../docs/research/platform-apis.md#L17) §1, §6.1, and §6.2 now reflect the 3-crate layout (`ezeyes-core`, `ezeyes-platform`, `ezeyes`) and restrict traits strictly to the gamma port and `Clock`, explicitly listing topology/power watchers, config, autostart, and solar calculations as concrete types/functions. |
| R03 | `major` | **FIXED** | `q0003` ([q0003_contract_rejects_mismatched_channels.rs](../../tests/regressions/q0003_contract_rejects_mismatched_channels.rs)) | [testing.rs](../../crates/ezeyes-core/src/testing.rs#L93-L135) now rejects duplicate `displays()` IDs and tests ragged RGB channels (`ragged.b.pop()` -> `Err(Error::BadRamp)`). Both regression tests pass. |
| R04 | `minor` | **DEFERRED (tracked)** | `q0004_ramp_rejects_ragged_channels` (planned with `F001`) | Explicitly tracked in [features.json](../../docs/features.json#L5-L8) (`F001.behavior` and `F001.verification`) and [progress.md](../../docs/progress.md#L22). Remains open until `F001` lands. |
| R05 | `minor` | **FIXED** | `q0005` (`scripts/check.py line-endings`) | [.gitattributes](../../.gitattributes#L1) sets `* text=auto eol=lf`; all text files converted to LF. `line-endings: OK`. |
| R06 | `minor` | **FIXED** | `just deterministic` (`cargo test --locked -p ezeyes-core`) | [progress.md](../../docs/progress.md#L10-L15) matches exact current counts (10 workspace / 2 core-only). [AGENTS.md](../../AGENTS.md#L44) documents tool installation and `PATH` setup. `justfile` runs `ezeyes-core` default features. |
| R07 | `minor` | **FIXED** | N/A (doc fact fix) | [platform-apis.md](../../docs/research/platform-apis.md#L295-L299) now accurately lists `directories` `6.0.0` as `MIT OR Apache-2.0`. |
| R08 | `minor` | **FIXED** | N/A (doc maintainability) | [sdlc.md](../../docs/sdlc.md) uses role names throughout. [team.md](../../docs/team.md#L13-L20) isolates tool names in a transient section. |
| R09 | `nit` | **FIXED** | N/A | [sdlc.md](../../docs/sdlc.md#L9) links to [docs/qa/](../../docs/qa/). |

## Redundancy Items Verification

| Item from `review-0001.md` | Status | Notes |
| --- | --- | --- |
| Duplicate prose across docs/skills | **FIXED** | [AGENTS.md](../../AGENTS.md) and [sdlc.md](../../docs/sdlc.md) now link to canonical docs rather than repeating rules verbatim. |
| Overlapping `progress.md` vs `handoff.md` | **FIXED** | `docs/handoff.md` removed and consolidated into [progress.md](../../docs/progress.md). |
| Speculative traits in `platform-apis.md` | **FIXED** | Explicitly replaced with concrete types/functions in §6.2. |
| Heavy process docs before first feature | **OK** | No new process docs added; only `README.md` (user-facing) and QA reports. |

## `README.md` Accuracy Review

Reviewed [README.md](../../README.md) line by line against the repo:

- **Status & roadmap:** Accurate (`F001`–`F008` all `not_started`, no prebuilt binaries, scaffolding only).
- **Science, presets, and platform matrix:** Accurately summarizes [blue-light-science.md](../../docs/research/blue-light-science.md) and [platform-apis.md](../../docs/research/platform-apis.md) with no medical overclaims.
- **Architecture table:** Matches [Cargo.toml](../../Cargo.toml) (`ezeyes-core`, `ezeyes-platform`, `ezeyes`).
- **Commands & `just` recipes:** Every listed recipe (`init`, `fmt`, `fmt-check`, `check`, `lint`, `deterministic`, `test`, `test-hw`, `size-check`, `file-size`, `architecture`, `just-recipes`, `line-endings`, `deny`, `check-all`) matches [justfile](../../justfile) exactly.
- **Testing & regression rules:** Matches [docs/testing.md](../../docs/testing.md) and [tests/regressions/README.md](../../tests/regressions/README.md).
- **License:** Honestly marked `TBD` (no `LICENSE` file in repo).

## New Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| N01 | `nit` | [README.md](../../README.md#L1) | Uses `ez-eyes` (matching GitHub repo name) while [Cargo.toml](../../Cargo.toml), [AGENTS.md](../../AGENTS.md), and `docs/*` use `ezeyes`. | Optional: leave as display name and note crate/binary name is `ezeyes` (already clear in the architecture and run sections). | N/A |
| N02 | `nit` | [scripts/check.py](../../scripts/check.py) | `q0002_docs_crate_names` from R02 was not automated in `scripts/check.py`. | Optional: add a small doc check when touching `scripts/check.py` next; R02 itself is fixed. | N/A (doc-only) |
