# QA Code Review 0027 — `fix/gamma-range` & `docs/real-machine-gate` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Branch 1 / Commits:** `fix/gamma-range` in `F:/Trabajo/ezeyes-f008` (`e6cebef` evals `q0016`/`q0017` -> `f2c11a2` eval `q0018` -> `519dfff` fix)
- **Branch 2 / Commit:** `docs/real-machine-gate` in `F:/Trabajo/ezeyes` (`717e479`)

## Verdict: **PASS** (both branches ready to merge)

Clean, safe, well-tested fix for stock Windows `SetDeviceGammaRamp` rejection: binary-search degradation (`FALLBACK_STEPS = 6`) to the strongest accepted blend, clear `limited` state with explicit user-initiated UAC unlock (`ShellExecuteW` `runas`, zero silent HKLM writes, zero injection surface), exhaustive centralized `Notice` catalog (no wildcards), and strict TDD eval ordering (`e6cebef` / `f2c11a2` before `519dfff`). `docs/real-machine-gate` (`717e479`) adds one crisp, accurate DoD line.

## Gates (`fix/gamma-range`)

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 93 passed (`regressions`: 16 incl. `q0016`/`q0017`/`q0018`, `config`: 5, `smoke`: 1, `theme`: 9, `ui`: 10, `worker`: 2, `engine`: 9, `engine_failures`: 8, `presets`: 12, `q0004`: 1, `ramp`: 4, `schedule`: 10, `windows::tests`: 5), 0 failed, 6 ignored (`q0019` verified on user's real Windows display by orchestrator) |
| `python scripts/check.py` (all 5 checks) | `0` | `file-size`, `architecture`, `just-recipes`, `line-endings`, `spec-names`: all OK |

## Verification Checklist

- **Eval order (red before fix):** `e6cebef` (`q0016`, `q0017`) and `f2c11a2` (`q0018`) strictly precede `519dfff`. **OK**
- **Binary-search degradation (`app/src/worker_fallback.rs`):** 6 steps over `Tone::interpolate(Tone::DAY, target, mid)`, stops on `ApplyOutcome::Idle` or non-`Unsupported` error, reports `limited: true` on best accepted blend or `Notice::DisplayUnsupported` if none accepted. **OK**
- **UAC unlock (`crates/ezeyes-platform/src/windows_gdi.rs`):** Never writes HKLM silently (only on explicit `Msg::UnlockFullRange`), uses static `w!(...)` UTF-16 literals (zero injection), checks `result.0 as usize > 32` so cancelled UAC maps to `Err(Error::Unsupported)` -> `Notice::UnlockFailed`, `// SAFETY:` documented. **OK**
- **Centralized message catalog (`app/src/messages.rs`):** All 5 `match` functions (`text`, `from_gamma_error`, `from_tone_error`, `from_engine_error`, `from_config_error`) are exhaustive with zero wildcard arms. **OK**
- **`docs/real-machine-gate` (`717e479`):** One concise DoD line requiring real-machine verification with production values (every preset) before calling a platform working. **OK**

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| GR-01 | `minor` | `crates/ezeyes-platform/src/windows_gdi.rs:195-202` | `ShellExecuteW > 32` confirms `reg.exe` launched (and catches cancelled UAC), not its exit code. | Acceptable for v1; optionally switch to `ShellExecuteExW` + exit-code wait if launch-succeeded-but-reg-failed ever arises. |
| GR-02 | `nit` | `app/src/ui/view.rs:84-86` | Overrides `text(...).color(tokens.accent_warm)` inside `button(...).style(preset_chip_style)`. | Uses theme token; fine as-is. |
