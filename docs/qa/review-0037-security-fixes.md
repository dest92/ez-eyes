# QA Code Review 0037 — `fix/security-0001` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Branch:** `F:/Trabajo/ezeyes-secfix` (`fix/security-0001`, `git diff main...HEAD`)
- **Reference:** `docs/security/review-0001.md` (`SEC-001`–`SEC-017`)

## Verdict: **PASS**

All 17 security findings (`SEC-001`–`SEC-017`) are genuinely and minimally fixed with strict red-before-fix TDD commit ordering across all 14 regression evals (`q0025`–`q0038`), `single-instance` (plus legacy `winapi` / `thiserror 1.0`) removed, `cargo deny --locked check` green (`advisories ok, bans ok, licenses ok, sources ok`), and full-workspace host + Linux + macOS Clippy all passing. Ready to merge.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features --target x86_64-unknown-linux-gnu -- -D warnings` | `0` | Clean (`21.04s`) |
| `cargo clippy --locked --workspace --all-targets --all-features --target aarch64-apple-darwin -- -D warnings` | `0` | Clean (`15.05s`) |
| `cargo test --locked --workspace --all-features` | `0` | Pass (`regressions`: 33 incl. `q0025`–`q0038`, `config`: 5, `icon`: 3, `smoke`: 1, `theme`: 9, `ui`: 10, `ui_redesign`: 6, `worker`: 2, core + platform green) |
| `cargo deny --locked check` | `0` | `advisories ok, bans ok, licenses ok, sources ok` |
| `python scripts/check.py` (all 6 checks) | `0` | `file-size`, `architecture`, `just-recipes`, `line-endings`, `spec-names`, `toolchain`: all OK |

## Finding -> Eval Traceability

| Finding | Severity | Fix Commit | Eval (Red Commit) | Status |
| --- | --- | --- | --- | --- |
| SEC-001 | Medium | `aa45d37` | `q0025_sec_unlock_system_path` (`c3fb261`) | **FIXED** (`GetSystemDirectoryW` + `\reg.exe`, static args) |
| SEC-002 | Medium | `6deb6fc` | `q0028_sec_wayland_temp_unpredictable` (`42eb543`) | **FIXED** (`XDG_RUNTIME_DIR`, randomized suffix, `create_new`, `0o600`, immediate unlink) |
| SEC-003 | Medium | `f482b11` | `q0029_sec_config_rejects_oversized` (`8675af2`) | **FIXED** (`is_file()` + `Read::take(MAX_CONFIG_BYTES + 1)`) |
| SEC-004 | Medium | `91d9fa6` | `q0036_sec_single_instance_scoped` (`4d2bfd2`) | **FIXED** (native `Local\` mutex on Win32, `0o600` lockfile on Unix; `single-instance` removed) |
| SEC-005 | Low | `aa45d37` | `q0027_sec_monitor_enum_safety_guard` (`c3fb261`) | **FIXED** (`# Safety` doc + `catch_unwind` returning `BOOL(0)`) |
| SEC-006 | Low | `aa45d37` | `q0026_sec_unlock_checks_exit_code` (`c3fb261`) | **FIXED** (`ShellExecuteExW` + `SW_SHOWNORMAL` + `GetExitCodeProcess == 0`) |
| SEC-007 | Low | `91d9fa6` | `q0035_sec_focus_rate_limit` (`4d2bfd2`) | **FIXED** (`ERROR_ALREADY_EXISTS` check + `500 ms` rate limit) |
| SEC-008 | Low | `f482b11` | `q0030_sec_config_save_no_predictable_tmp` (`8675af2`) | **FIXED** (`create_new` + randomized temp filename, cleanup on write error) |
| SEC-009 | Low | `f482b11` | `q0031_sec_config_schema_and_entry_cap` (`8675af2`) | **FIXED** (`schema_version` check + entry cap) |
| SEC-010 | Low | `9a81a7c` | `q0033_sec_tone_interpolate_nan` (`de459df`) | **FIXED** (non-finite `t` guard) |
| SEC-011 | Low | `9a81a7c` | `q0034_sec_panic_shutdown_wakes` (`de459df`) | **FIXED** (bounded `wait_timeout` prevents lost wakeup) |
| SEC-012 | Low | `a45c45a` | `q0038_sec_deny_policy_allows_reviewed` (`929fd78`) | **FIXED** (`BSL-1.0` & `MPL-2.0` justified in `deny.toml`; `cargo deny` passes) |
| SEC-013 | Low | `91d9fa6` | `q0037_sec_cli_strict_and_reset_guard` (`4d2bfd2`) | **FIXED** (rejects unknown CLI flags + guards `--reset` with single-instance) |
| SEC-014..016 | Info | `95c7ef5` | Defense-in-depth | **FIXED** (interior NUL check, `TIME_ZONE_ID_INVALID`, macOS display count cap) |
| SEC-017 | Info | `95c7ef5` | Workspace lints | **FIXED** (`unsafe_op_in_unsafe_fn`, `undocumented_unsafe_blocks`, `multiple_unsafe_ops_per_block`, `missing_safety_doc`) |

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| SF-01 | `nit` | `crates/ezeyes-platform/src/windows_gdi.rs:290` | `WaitForSingleObject(proc.0, 60_000)` runs synchronously if invoked on the UI thread via `Cmd::UnlockFullRange`. | Acceptable for an explicit UAC action; optional follow-up to run on a worker thread. |
