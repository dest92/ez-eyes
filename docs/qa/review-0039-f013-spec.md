# QA Spec Review 0039 — F013 (`f013-windows-release.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-release/docs/specs/f013-windows-release.md`

## Verdict: **APPROVED** (with non-blocking implementation nits below)

Clean, minimal, testable Windows release spec: per-user Inno Setup installer (`PrivilegesRequired=lowest`, no admin), fixed `AppId`, Start Menu shortcut, optional `--minimized` autostart, uninstaller that stops `ezeyes.exe` -> runs `--reset` -> removes `HKCU` Run value, minimal-permission `release.yml` (`contents: write` only, pinned `1.100.1`, `--locked`, `SHA256SUMS.txt`), SmartScreen unsigned note, and deterministic `scripts/check.py release` eval.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Action during Implementation |
| --- | --- | --- | --- | --- |
| F13-01 | `nit` | `AC2` | Make sure the optional autostart task is **unchecked by default** (`Flags: unchecked` in `[Tasks]`). | Confirm `Flags: unchecked` in `ezeyes.iss`. |
| F13-02 | `nit` | `AC1` / `AC4` | Upgrade-in-place behavior should explicitly close a running `ezeyes.exe` before overwriting the binary (same `AppId` + `CloseApplications=yes` or `PrepareToInstall`). | Ensure upgrade-in-place closes running `ezeyes.exe` cleanly so file replacement never fails. |
| F13-03 | `nit` | `AC5` / `AC6` | Pin GitHub Actions by full SHA or version tags (matching `ci.yml`), use `GITHUB_TOKEN` only, and assert the git tag (`v*.*.*`) matches `Cargo.toml` version in `release.yml`. | Include tag-vs-version check in `release.yml`. |

## Checklist

- Filename `f013-windows-release.md`: lowercase `fNNN-slug.md`. **OK**
- Per-user, no admin, fixed `AppId`, Start Menu, MIT `LICENSE`, `assets/icon.ico`: **OK**
- Uninstaller closes app, runs `--reset`, removes `HKCU` Run value: **OK**
- Supply-chain safety (`contents: write` only, no extra secrets, pinned toolchain, `--locked`, `SHA256SUMS.txt`): **OK**
- SmartScreen unsigned note in `docs/release-notes/0.1.0.md`: **OK**
- Testable ACs + `scripts/check.py release` eval: **OK**
