# Progress and continuity

## 2026-12-20 — Harness initialization

- Harness and compilable scaffolding are in place. Product capabilities remain unimplemented. See [architecture](architecture.md), [ADR-0001](adr/0001-stack.md) and [file ownership](team.md). Initial branch `main` has no commits; initialization and QA fixes are requested without a commit.
- [QA review 0001](qa/review-0001.md) identified harness, documentation and contract gaps. Architecture addressed R06 (documentation), R08, R09 and the assigned redundancies. Independent integration review remains pending.
- Local Windows x86_64 MSVC (stable Rust 1.98.1) verification after QA fixes:

| Command | Result |
| --- | --- |
| `cargo fmt --check` | Pass (exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass (exit 0) |
| `cargo test --workspace` | 10 passed (5 regression, 4 core, 1 smoke), 0 failed, 0 ignored |
| `cargo test --locked --workspace --all-features` | 10 passed, 0 failed, 0 ignored |
| `cargo test --locked -p ezeyes-core` | 2 passed, 0 failed (default features) |

Earlier `just check-all` including cargo-deny passed using temporary tool directories (just 1.60.0, cargo-deny 0.22.3). These commands are still absent from the standard PATH; setup instructions are in [AGENTS.md](../AGENTS.md#commands). The final full integration gate and remote Windows/Linux/macOS matrix require fresh evidence. Native gamma tests await implementation.

## Handoff and next feature

- Retain `ezeyes-core/testing` as a test-support feature and leave it disabled in normal release builds. The app regression target uses `tests/regressions/main.rs`. See [testing](testing.md) for the dev-dependencies, deterministic commands and snapshot policy. Native adapters use the shared contract through a platform dev-dependency when needed.
- Before implementing native contracts, establish how to obtain per-display ramp length and observable baseline/restoration (including Wayland protocol confirmation). Define civil and monotonic time inputs for clock/scheduler work.
- Next: [F001](features.json). QA R04 is explicitly deferred to F001: validate `Ramp` construction or document its raw DTO boundary and validate there. Add `q0004_ramp_rejects_ragged_channels` with invalid-length coverage when fixing it. R04 remains open until that eval passes.

## Future handoffs

- Issue/feature, date, agent and worktree/branch or commit.
- Scope, exclusions, owner, inputs, changed files, acceptance criteria and ADR references.
- Exact commands, results, environment, independent evidence, pending checks and regression eval IDs.
- Blocker (if any), work state and next owner/action.
