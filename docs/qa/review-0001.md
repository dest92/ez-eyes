# QA Review 0001 — Harness & Scaffolding

- **Date:** 2026-12-20
- **Reviewer:** QA (independent review, following [.claude/skills/qa-review-checklist/SKILL.md](../../.claude/skills/qa-review-checklist/SKILL.md))
- **Scope:** Full harness and scaffolding produced by architecture, tooling, testing, and research agents. No product features implemented yet (`app/src/main.rs` and `crates/ezeyes-platform/src/lib.rs` are empty stubs).
- **Environment:** Windows x86_64, `rustc 1.98.1`, `cargo 1.98.1`, `Python 3.13.2`. `just` and `cargo-deny` are **not on `PATH`** in this environment.
- **Git state:** Uncommitted initial tree on `main` (no commits yet).

## Verdict: **FAIL** (no build blockers; harness/doc/contract gaps must be fixed before closing initialization)

All runnable Rust checks and Python checks currently **pass** (exit code `0`), including the previously reported **F1** and **F2**, which are already fixed in the current working tree. However, the harness fails QA approval due to:

1. **Missing `just deterministic` recipe** required by `AGENTS.md` and `docs/handoff.md` (**R01**, `major`).
2. **Stale 6-crate workspace description & speculative traits** in `docs/research/platform-apis.md` contradicting `ADR-0001` and `Cargo.toml` (**R02**, `major`).
3. **`testing::contract` does not test mismatched/ragged RGB channel lengths** (**R03**, `major`).
4. **Unverified `just check-all` / `cargo deny check`** in this session because `just` and `cargo-deny` are absent from `PATH` (**R06**, `minor`).

## Command Execution Evidence

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --check` | `0` | Clean |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo check --locked --workspace --all-targets --all-features` | `0` | Clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --workspace` | `0` | Initial run: 7 passed (`regressions`: 2, `smoke`: 1, `ramp`: 4). Concurrent testing edit added `t0002_clock_overflow` during review. |
| `cargo test --locked --workspace --all-features` | `0` | 8 passed (`regressions`: 3, `smoke`: 1, `ramp`: 4), 0 failed, 0 ignored |
| `cargo test --locked -p ezeyes-core` | `0` | 2 passed (`ramp`: 2, default features without `testing`) |
| `python scripts/check.py file-size` | `0` | `file-size: OK` |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `just check-all` | `1` | `just` not recognized on `PATH` |
| `cargo-deny --version` | `1` | `cargo-deny` not recognized on `PATH` |

> **Note:** Concurrent edits occurred during review (`t0002_clock_overflow.rs` appeared between two `cargo test` runs). Final integration gates should be rerun after all agents stop editing.

## Known Orchestrator Findings (Status Check)

| ID | Original report | Current status | Evidence |
| --- | --- | --- | --- |
| F1 | `cargo fmt --check` fails in `crates/ezeyes-core/src/testing.rs` and `crates/ezeyes-core/tests/ramp.rs` | **Resolved** (pending commit) | `cargo fmt --all -- --check` exited `0` |
| F2 | `cargo clippy --all-targets -D warnings` fails: `doc_markdown` in `tests/regressions/t0001_max_display_id.rs` | **Resolved** (pending commit) | `t0001_max_display_id.rs:1` wraps `` `u32::MAX` `` in backticks; Clippy exited `0` |

## Findings Table

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| R01 | `major` | [justfile](../../justfile#L1-L39), [AGENTS.md](../../AGENTS.md#L45), [handoff.md](../../docs/handoff.md#L18) | `AGENTS.md` documents `just deterministic` and `docs/handoff.md` instructs Tooling to provide it and wire it through `check-all`/CI, but `justfile` has no `deterministic` recipe. | Add `deterministic` recipe running `cargo test --locked --workspace --all-features` and `cargo test --locked -p ezeyes-core`, and include it in `check-all` (replacing or aliasing `test`). | `q0001_just_deterministic_recipe` — harness check verifying every `just <recipe>` named in `AGENTS.md` exists in `justfile` and `deterministic` is wired into `check-all`. |
| R02 | `major` | [platform-apis.md](../../docs/research/platform-apis.md#L17), [platform-apis.md](../../docs/research/platform-apis.md#L280-L322) | Presents the **rejected 6-crate layout** (`ezeyes-domain`, `ezeyes-application`, `ezeyes-platform`, `ezeyes-infra`, `ezeyes-ui`, `app`) as *"already configured in the root workspace"*, contradicting [Cargo.toml](../../Cargo.toml#L2-L6) and [ADR-0001](../../docs/adr/0001-stack.md#L14-L15). Also lists 5 future traits (`DisplayTopologyWatcher`, `ConfigRepository`, `AutostartPort`, `SolarCalculator`, `DisplayGammaBackend`) that violate the *"traits require multiple real implementations + Clock"* rule. | Update §1 and §6 to reflect the 3-crate layout (`ezeyes-core`, `ezeyes-platform`, `ezeyes`) or add a clear historical note, and clarify that config, autostart, and solar should be concrete types/functions rather than speculative traits. | `q0002_docs_crate_names` — doc check asserting active workspace crate tables reference only packages from `cargo metadata`. |
| R03 | `major` | [testing.rs](../../crates/ezeyes-core/src/testing.rs#L89-L121) | `testing::contract` checks wrong uniform ramp length (`Ramp::identity(wrong)`), but does **not** test a ragged `Ramp` with mismatched internal channels (e.g., `r.len() != b.len()`), nor duplicate display ids from `displays()`. A backend validating only `r.len()` would falsely pass. | Add a ragged-channel rejection check (`bad.b.pop()`, expect `Err(Error::BadRamp)`) and a duplicate-id check to `testing::contract`. | `q0003_contract_rejects_mismatched_channels` — regression test asserting `testing::contract` rejects a fake backend that only checks `r.len()`. |
| R04 | `minor` | [gamma.rs](../../crates/ezeyes-core/src/gamma.rs#L14-L46) | `Ramp` exposes `pub r/g/b: Vec<u16>` directly, allowing construction of ragged ramps or lengths `< 2`, while `len()`/`is_empty()` inspect only `r`. Fine as a stub, but slightly conflicts with *"Make invalid states unrepresentable"* in `docs/principles.md`. | Keep minimal for scaffolding; when F001 lands, either encapsulate fields behind a validated constructor (`Ramp::new` returning `Result`) or document `Ramp` as a raw boundary DTO. | `q0004_ramp_rejects_ragged_channels` (with F001) — deterministic test verifying ragged ramps are rejected. |
| R05 | `minor` | `crates/ezeyes-core/Cargo.toml`, `crates/ezeyes-platform/Cargo.toml`, `docs/handoff.md` | Three files use CRLF (`\r\n`) line endings despite [.editorconfig](../../.editorconfig#L5) specifying `end_of_line = lf`. | Convert those three files to LF and consider adding `.gitattributes` (`* text=auto eol=lf`). | `q0005_line_endings_lf` — extend `scripts/check.py` (or a small eval) to fail on CRLF in tracked text files. |
| R06 | `minor` | [progress.md](../../docs/progress.md#L7), [handoff.md](../../docs/handoff.md#L32-L34) | `progress.md` is stale (*"one smoke test passed"*) while `handoff.md` records 8 tests. Also, `just` and `cargo-deny` are missing from `PATH`, so `just check-all` and `cargo-deny` are not reproducible without manual PATH setup. And `justfile` does not run `cargo test --locked -p ezeyes-core` (default features) as requested by Testing. | Update `progress.md` with final post-integration counts, document tool installation (or path), and add `cargo test --locked -p ezeyes-core` to `just deterministic`. | `q0006_core_builds_without_testing_feature` — covered by `just deterministic` / CI executing default-features `ezeyes-core` tests. |
| R07 | `minor` | [platform-apis.md](../../docs/research/platform-apis.md#L295-L299) | Stale license warning: claims `directories` `6.0.0` is *"historically `MPL-2.0`, not currently allowed in `deny.toml`"*. On crates.io, `directories` `6.0.0` is dual-licensed **`MIT/Apache-2.0`**, already allowed in `deny.toml`. | Update the table row and note; still verify transitives with `cargo deny check` when added. | N/A (fact correction; enforced by `cargo deny check` when dependency is added). |
| R08 | `minor` | [sdlc.md](../../docs/sdlc.md#L5), [team.md](../../docs/team.md#L5-L11) | Hardcodes agent brand names (`Claude`, `codex`, `agy`, `omp`) into durable repository process docs instead of role names. | Use role names (Orchestrator, Architect, Implementer, Reviewer, QA) in `docs/sdlc.md`; keep tool assignments optional/transient in `docs/team.md`. | N/A (doc maintainability). |
| R09 | `nit` | [scripts/check.py](../../scripts/check.py#L1-L73) | Very clean stdlib script, checks `file-size` (300 lines) and `architecture` (3 crates). `docs/qa/` is not yet mentioned in `docs/sdlc.md` or `AGENTS.md`. | Optionally link `docs/qa/` from `docs/sdlc.md` if QA reports remain persistent artifacts. | N/A |

## Crate Version Verification (`docs/research/platform-apis.md` vs crates.io)

| Crate | Claimed in doc | Verified on crates.io / docs.rs | Status |
| --- | --- | --- | --- |
| `iced` | `0.14.0` | `0.14.0` | OK |
| `tray-icon` | `0.28.0` | `0.28.0` | OK |
| `muda` | `0.22` | `0.22.1` (docs.rs; `0.21.2` also referenced in some indices) | OK |
| `windows` | `0.101.0` | `0.101.0` | OK |
| `x11rb` | `0.14.0` | `0.14.0` | OK |
| `wayland-client` | `0.31.15` | `0.31.15` | OK |
| `wayland-protocols-wlr` | `0.3.12` | `0.3.12` | OK |
| `zbus` | `6.7` | `6.7.0` | OK |
| `objc2-core-graphics` | `0.3.2` | `0.3.2` | OK |
| `auto-launch` | `0.6.1` | `0.6.1` | OK |
| `single-instance` | `0.3.3` | `0.3.3` | OK |
| `solar-positioning` | `0.8.0` | `0.8.0` | OK |
| `sunrise` | `3.0.0` | `3.0.0` | OK |
| `directories` | `6.0.0` (`MPL-2.0` warning) | `6.0.0` (`MIT OR Apache-2.0`) | Version OK; **license warning stale (R07)** |
| `toml` | `1.2.3+spec-1.1.0` | `1.2.3+spec-1.1.0` | OK |

All repository content inspected is in **English**.

## Checklist Highlights

- **Ultra-minimalist architecture:** The 3-crate workspace (`ezeyes-core`, `ezeyes-platform`, `ezeyes`), `Cargo.toml` lint profile (`unsafe_code = "deny"`, `pedantic = "deny"`, `unwrap_used = "deny"`, `expect_used = "deny"`, `panic = "deny"`, `indexing_slicing = "deny"`), `panic = "unwind"` release profile, `clippy.toml` (`too-many-lines-threshold = 50`), and `scripts/check.py` (73 lines, stdlib only) are genuinely clean and minimal.
- **Error handling & gamma restoration:** Solid design in `docs/error-handling.md` (original snapshot capture, single writer, RAII guard, chained panic hook, explicit restore). `testing::contract` defensively calls `restore` even if `apply` fails. Actual restoration logic awaits F002+.
- **Backpressure:** Well specified in `docs/concurrency.md` (bounded channels, replaceable slider previews, 40 ms debounce, reliable shutdown/restore path, transition generations). Implementation awaits F002/F007/F008.
- **Determinism:** All current tests (`ramp.rs`, `smoke.rs`, `t0000`–`t0002`) are deterministic with pinned `proptest` ChaCha seed `42`, `failure_persistence: None`, `FakeClock`, and `FakeGamma`. No real sleeps, network, or hardware access.

## Redundancies & Over-Engineering to Cut

1. **Duplicate prose across docs and skills:** Core constraints ("max 300 lines / ~50 per function", "no unwrap/expect/panic", "one gamma writer", "traits only for multiple impls + Clock", "every finding becomes an eval") are restated across `AGENTS.md`, `conventions.md`, `antipatterns.md`, `principles.md`, `error-handling.md`, `concurrency.md`, `testing.md`, and `.claude/skills/*/SKILL.md`. Keep canonical rules in `AGENTS.md` + owning doc and have other files link rather than repeat.
2. **Two overlapping status files (`docs/progress.md` and `docs/handoff.md`):** Already drifting out of sync (1 test vs 8 tests). Merge initialization status into `docs/progress.md` and retire or trim `docs/handoff.md` after setup.
3. **Speculative traits in `docs/research/platform-apis.md`:** Do not implement `DisplayTopologyWatcher`, `ConfigRepository`, `AutostartPort`, or `SolarCalculator` as traits unless multiple real implementations exist. Use concrete types and functions.
4. **Heavy process docs before first feature:** 13 markdown docs + 6 skills for ~200 lines of Rust stubs. Avoid adding any more process docs until real code creates a demonstrated need.
