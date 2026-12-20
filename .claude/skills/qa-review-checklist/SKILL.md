---
name: qa-review-checklist
description: Independently review an ezeyes change and produce reproducible acceptance and regression evidence.
---

# Review and QA

1. Read the approved spec in `docs/specs/` and check every acceptance criterion maps to a test written before the code (TDD). Read the issue contract, [definition of Done](../../../docs/sdlc.md#definition-of-done), and relevant docs from [AGENTS.md](../../../AGENTS.md). Inspect the diff from its base.
2. Run `just check-all` and execute applicable [test levels](../../../docs/testing.md). Verify the normal entry point and relevant error paths.
3. Enforce the [mandatory regression rule](../../../AGENTS.md#hard-constraints) using the [regression convention](../../../tests/regressions/README.md). Confirm before-fix failure and after-fix success evidence for each applicable finding.
4. Record a PASS/FAIL report in [docs/qa](../../../docs/qa/), with severity, file/line, reproduction, eval ID, commands, exit codes, environment and pending evidence. A PASS is required before any push.
