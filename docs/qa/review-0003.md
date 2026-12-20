# QA Review 0003 — Commit `e594d77` (SDD, TDD & Review-Before-Push)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before push, following [.claude/skills/qa-review-checklist/SKILL.md](../../.claude/skills/qa-review-checklist/SKILL.md))
- **Scope:** Local commit `e594d77` on `chore/harness-scaffolding` (inspected via `git show e594d77`; no `git checkout` performed).
- **Files in commit:** `AGENTS.md`, `docs/sdlc.md`, `docs/specs/TEMPLATE.md` (`+29/-6`).

## Verdict: **PASS**

Commit `e594d77` is clean, minimal, English-only, and ready to push. No blockers or major issues. Three minor doc-alignment follow-ups are recommended for consistency across [qa-review-checklist](../../.claude/skills/qa-review-checklist/SKILL.md), [team.md](../../docs/team.md), and [testing.md](../../docs/testing.md).

## Strengths

- **Minimalism:** Adds only a 21-line spec template ([TEMPLATE.md](../../docs/specs/TEMPLATE.md)) and tight surgical edits to [AGENTS.md](../../AGENTS.md) and [docs/sdlc.md](../../docs/sdlc.md).
- **Clarity:** Unambiguous workflow: Issue -> Spec (SDD) -> Branch -> TDD (red first) -> Local verification -> Review before push -> Push + merge.
- **Consistency with repo conventions:** English-only, LF line endings, valid relative links (`specs/TEMPLATE.md`, `../features.json`), no redundant process docs.

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| S01 | `minor` | [.claude/skills/qa-review-checklist/SKILL.md](../../.claude/skills/qa-review-checklist/SKILL.md#L8-L11) | Does not mention checking the approved spec (`docs/specs/<issue>-<slug>.md`), verifying AC-to-test mapping written before code (TDD), or stating that `PASS` is required before pushing. | Add spec + AC-mapping verification to step 1 and note the pre-push gate in step 4. | N/A (doc-only) |
| S02 | `minor` | [docs/team.md](../../docs/team.md#L22-L42) | File ownership omits `docs/specs/` (who authors vs who approves), and the handoff diagram does not indicate review-before-push. | Assign `docs/specs/` authorship/ownership (e.g., Architect or Issue owner) and QA approval; label the `Q -> C` edge `passing evidence (push allowed)`. | N/A (doc-only) |
| S03 | `minor` | [docs/testing.md](../../docs/testing.md#L1-L20) | Does not mention mapping `docs/specs/` Given/When/Then acceptance criteria to test layers or writing failing AC tests first (TDD red step). | Add one sentence linking spec ACs to the pyramid and TDD step in [sdlc.md](../../docs/sdlc.md). | N/A (doc-only) |
| S04 | `nit` | [docs/sdlc.md](../../docs/sdlc.md#L6-L11) | Step 2 (Spec) precedes step 3 (Branch), leaving minor ambiguity about whether the approved spec is written on the base branch or committed on the feature branch. | Optionally note "commit the approved spec on the feature branch before code" or order Branch before Spec. | N/A (doc-only) |
| S05 | `nit` | [docs/sdlc.md](../../docs/sdlc.md#L24) | Definition of Done combines "`just check-all` and the CI matrix pass" (applies at merge, after push). Clear enough in context, no change required unless confusion arises. | Optional: clarify "CI matrix passes after push (before merge)". | N/A (doc-only) |
