# Team and agent coordination

| Role | Deliverable and authority |
| --- | --- |
| Orchestrator | Prioritize, assign owners/worktrees, resolve dependencies and coordinate integration |
| Architect / Tech Lead | Architecture, harness, contracts, ADRs and complex implementation |
| Researcher | Sourced research, tradeoffs and open questions |
| Implementer / Tooling | Scoped implementation and development tooling |
| Testing | Testing strategy, regression conventions and test support |
| Reviewer | Independent diff review and findings |
| QA | Independent behavioral validation and verdict |

## Current tool assignment (transient)

| Roles | Tool |
| --- | --- |
| Orchestrator | Claude |
| Architect, Testing | codex (separate sessions) |
| Implementer / Tooling | agy |
| Researcher, Reviewer, QA | omp (separate sessions) |

## Current file ownership

- Architecture: `AGENTS.md`, `CLAUDE.md`, architecture/conventions/principles/antipatterns/error-handling/concurrency/SDLC/team docs and ADRs, `.claude/skills/`, workspace members and crate layout, shared feature and progress records.
- Tooling: `.github/workflows/`, `justfile`, `scripts/`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `rust-toolchain.toml`, `.editorconfig`, `.gitignore`.
- Testing: `docs/testing.md`, eval/regression convention and template, Clock and fake gamma test support, proptest/insta setup. Coordinate any manifest changes that affect the shared workspace with Architecture.
- Implementers: author `docs/specs/<issue>-<slug>.md` for their issue; QA approves it before code.
- Researchers: `docs/research/*.md`, including their English translations.

Implementers cannot approve their own changes. The Orchestrator owns integration, respects QA blockers and follows user decisions.

## Role handoff

```mermaid
flowchart LR
    C[Orchestrator: issue] --> I[Researcher]
    I --> A[Architect]
    A --> M[Implementer]
    M --> R[Reviewer]
    R -->|findings| M
    R -->|approved| Q[QA]
    Q -->|failure| M
    Q -->|PASS: push allowed| C
```

One active task per Implementer. Parallel work requires stable contracts, disjoint ownership and separate worktrees. Integrate sequentially and rerun gates. Resolve overlapping ownership before editing and preserve other agents' changes.

Record work in the issue and [progress.md](progress.md) using the [SDLC](sdlc.md). Escalate product decisions or incompatible contracts to the Orchestrator or Architect.
