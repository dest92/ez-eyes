# Development lifecycle

## Issue workflow

1. **Issue.** The Orchestrator assigns a small task from [features.json](features.json) with observable behavior, exact acceptance checks, scope, owned files and dependencies. The Architect records design decisions. QA confirms the acceptance criteria.
2. **Spec (SDD).** On the feature branch, before any code, write `docs/specs/<issue>-<slug>.md` from the [spec template](specs/TEMPLATE.md): user stories (`As a <user>, I want <goal>, so that <benefit>`) with numbered Given/When/Then acceptance criteria, out-of-scope items and the tests that will prove each criterion. QA approves the spec before implementation starts.
   Spec filenames must be lowercase (`fNNN-slug.md`, except `TEMPLATE.md`); always rename specs with `git mv` to avoid data loss on case-insensitive filesystems.
3. **Branch.** Create `feat/<issue>-<slug>`, `fix/<issue>-<slug>` or `chore/<issue>-<slug>` from the latest integrated state. Follow the [team coordination rules](team.md). Inspect status and run `just init`.
4. **TDD.** Write one failing test per acceptance criterion first (red), implement the smallest complete solution and refactor with green tests. Apply the [mandatory regression rule](../AGENTS.md#hard-constraints) to bugs and findings using the [regression template](../tests/regressions/README.md).
5. **Local verification.** Run `just fmt`, `just check-all`, `just cross` (Linux/macOS clippy from any host) and task-specific checks. Fix recoverable failures, rerun gates and record actual commands, outcomes and environment.
6. **Review before push.** No branch is pushed before review: the Reviewer checks the diff against the spec and QA reproduces acceptance and regression evidence. Persist reports under [docs/qa/](qa/) and return findings to the Implementer.
7. **Merge + push.** Only after a PASS review, the Orchestrator merges the branch into `main` and pushes `main` (no pull requests). Use atomic [Conventional Commits](https://www.conventionalcommits.org/) (`feat(core): validate presets`, `fix(platform): restore captured ramp`).

## State and continuity

`features.json` records behavior, state, dependencies and verification for every capability. States are `not_started`, `active`, `blocked`, `passing`. Only independent verification with evidence permits the passing state. A regression creates a linked issue and blocks closure until verified again. Record changes to acceptance criteria as scope decisions.

The issue is the work contract. Update [progress.md](progress.md) at role/session boundaries using its handoff format.

## Definition of Done

- [ ] An approved spec exists and every acceptance criterion maps to a test that was written before the code.
- [ ] Acceptance behavior works within scope and relevant tests cover it.
- [ ] Platform-facing changes are verified on a real machine with production values (every preset, not only mild samples) through the opt-in hardware evals before a platform is called working.
- [ ] The mandatory regression rule is satisfied and its evals pass.
- [ ] `just check-all` and the CI matrix pass. Follow the [testing strategy](testing.md) for applicable test levels and hardware evidence.
- [ ] Independent review and QA verify normal entry points and applicable invariants. Record commands, exit codes, environment and evidence, including relevant performance measurements.
- [ ] Docs/ADR/status updated, diff reviewed, temporary/debug artifacts removed, workers stopped, startup reproducible.
- [ ] Orchestrator confirms acceptance and integrates through an authorized commit/merge.

## Harness improvement

Classify failures by cause (specification, context, environment, verification or continuity). Fix the cause and apply the regression rule. Retrospectives evaluate setup time, retries, QA false positives, coordination costs and performance. Keep one authoritative location per rule and link to it. Add process documentation only when demonstrated need warrants it.

Design informed by [Learn Harness Engineering](https://github.com/walkinglabs/learn-harness-engineering/tree/fe2c4ebd2010aa877b504e141437729296c934e8), particularly repository knowledge, persistent state, verification, maker/checker separation and worktree coordination. Local gates and review drive feedback; issues and Git provide shared state.
