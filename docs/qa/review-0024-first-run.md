# QA Code Review 0024 — `fix/first-run-window` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Branch / Commits:** `fix/first-run-window` in `F:/Trabajo/ezeyes-f008` (`35c7627` evals `q0010`–`q0012` -> `83ff168` fix)
- **Base:** `main` (`git diff main...HEAD`)

## Verdict: **PASS**

Clean, minimal, zero-idle-CPU fix using a Win32 session-local named auto-reset event (`Local\ezeyes-focus-event`) for second-launch focus IPC — no ports, no firewall prompts, no leftover files, no busy loops, no `unwrap`/`expect`/`panic`, and compiler-enforced `// SAFETY:` comments. Proper TDD eval order (`35c7627` before `83ff168`) and all gates green. Ready to merge.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 87 passed (`regressions`: 10 incl. `q0010`/`q0011`/`q0012`, `config`: 5, `smoke`: 1, `theme`: 9, `ui`: 10, `worker`: 2, `engine`: 9, `engine_failures`: 8, `presets`: 12, `q0004`: 1, `ramp`: 4, `schedule`: 10, `windows::tests`: 5), 0 failed, 5 ignored |
| `python scripts/check.py file-size` | `0` | `file-size: OK` |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |
| `python scripts/check.py spec-names` | `0` | `spec-names: OK` |

## Verification Checklist

- **Eval order (red before fix):** `35c7627` (`q0010_launch_opens_settings`, `q0011_second_launch_focuses_window`, `q0012_reset_applies_identity`) precedes `83ff168`. **OK**
- **Open on launch / `--minimized`:** `parse_args` defaults to `open_window: true`; `--minimized` starts tray-only. **OK**
- **Second-launch IPC (`FocusEvent`):** Named Win32 auto-reset event (`CreateEventW` / `OpenEventW` / `SetEvent` / `WaitForSingleObject(INFINITE)`), RAII `CloseHandle` on `Drop`, `unsafe impl Send` justified, woke cleanly on shutdown via `signal_focus_window()`. Zero idle CPU, zero `unwrap`. **OK**
- **`--reset` recovery:** Writes exact linear identity ramps to all deduplicated sorted displays via `startup::reset_displays`. **OK**

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| FR-01 | `nit` | `app/src/main.rs:91` | `run_reset` applies linear identity ramps (expected recovery fallback after forced termination when the in-memory baseline snapshot is lost). | Matches `docs/research/platform-apis.md` §5.2; no change needed. |
