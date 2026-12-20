# f013: Windows installer and GitHub Release workflow

Feature: F013 (planned in [features.json](../features.json)) · Status: draft

## User stories

- **US1.** As a Windows user without administrator privileges, I want to install `ezeyes` per-user via a standard setup executable (`ezeyes-setup-<ver>.exe`) with Start Menu access and an optional "Start with Windows" entry, so that I can install and launch it easily without UAC prompts.
- **US2.** As a Spanish- or English-speaking Windows user, I want to choose English or Spanish during installation, so that the setup wizard is readable in my preferred language while the repository stays English.
- **US3.** As a Windows user uninstalling `ezeyes`, I want the uninstaller to close any running instance, restore default gamma ramps via `ezeyes --reset`, and remove the autostart registry entry, so that my display is never left tinted and no stale startup entry remains.
- **US4.** As a maintainer, I want a tagged GitHub Actions workflow (`v*.*.*`) to validate release gates, build the installer and portable binary, compute `SHA256SUMS.txt`, and publish a GitHub Release with release notes, so that releases are reproducible and shareable.
- **US5.** As a developer, I want a local `just installer` recipe and a deterministic `scripts/check.py release` eval, so that version drift, unpinned toolchains, and unlocked builds are caught before tagging a release.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | `packaging/windows/ezeyes.iss` is compiled with Inno Setup 6 (`ISCC`) | The resulting `ezeyes-setup-0.1.0.exe` runs on Windows | Installs per-user to `{localappdata}\Programs\ezeyes` with `PrivilegesRequired=lowest` (no admin prompt), uses `assets/icon.ico`, keeps a fixed `AppId` GUID, displays the MIT `LICENSE` page, and creates a Start Menu shortcut | Manual Windows install smoke + `scripts/check.py release` static assertions |
| AC2 | US1 | User enables the optional "Start with Windows" task during setup | Setup finishes | Writes an `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value named `ezeyes` pointing to `"{app}\ezeyes.exe" --minimized`; unchecked leaves the key absent | Manual Windows install smoke + inspect `ezeyes.iss` `[Tasks]`/`[Registry]` |
| AC3 | US2 | `packaging/windows/ezeyes.iss` defines `[Languages]` | Setup launches | Offers English (default) and Spanish (`spanish` built-in Inno Setup translation) for installer UI strings only; all repository docs and code remain English | Manual Windows install language picker check + inspect `ezeyes.iss` |
| AC4 | US3 | `ezeyes.exe` is running with an active gamma tint and the `HKCU` Run value exists | User runs the uninstaller | Uninstaller terminates running `ezeyes.exe` (via `taskkill /F /IM ezeyes.exe` or equivalent), invokes `"{app}\ezeyes.exe" --reset` to restore identity gamma ramps, and removes the `HKCU` Run value before deleting files | Manual Windows uninstall smoke + inspect `ezeyes.iss` `[UninstallRun]`/`[Code]` |
| AC5 | US4 | A tag matching `v*.*.*` is pushed to GitHub | `.github/workflows/release.yml` runs on `windows-latest` | Uses only `permissions: contents: write`, pins the Rust toolchain matching `rust-toolchain.toml` (`1.100.1`), runs the CI-compatible subset of `just check-all` gates, and builds with `cargo build --locked --release -p ezeyes` | `scripts/check.py release` + GitHub Actions dry review (no push/tag in this task) |
| AC6 | US4 | Release build succeeds in `.github/workflows/release.yml` | Packaging and publishing steps execute | Finds preinstalled `ISCC` (or runs `choco install innosetup -y`), builds `ezeyes-setup-<ver>.exe`, copies portable `ezeyes-<ver>-windows-x64.exe`, generates `SHA256SUMS.txt` for both executables, and calls `gh release create` using `docs/release-notes/<ver>.md` | Workflow inspection + `scripts/check.py release` |
| AC7 | US4 | `docs/release-notes/0.1.0.md` exists | Maintainer prepares release `0.1.0` | Documents features, link to `docs/research/blue-light-science.md`, install steps (installer + portable), SmartScreen note (unsigned: "More info" -> "Run anyway"), and known limits (Windows-first; Linux/macOS experimental; optional gamma range unlock) | File review + `scripts/check.py release` |
| AC8 | US5 | Developer runs `just installer` locally on Windows | `ISCC` is on `PATH` (or in standard Inno Setup 6 install dir) | Builds release binary (`--locked`) and compiles `packaging/windows/ezeyes.iss` passing workspace version; if `ISCC` is missing, exits non-zero with a clear install hint | `just installer` (if ISCC present) + `just --list` |
| AC9 | US5 | `Cargo.toml` workspace version is `0.1.0` | `python scripts/check.py release` runs | Passes when `.iss` version matches `Cargo.toml`, `release.yml` pins the exact toolchain and passes `--locked`, permissions are `contents: write` only, and `docs/release-notes/0.1.0.md` exists; fails with an actionable message on any mismatch | `python scripts/check.py release` (positive and negative unit cases or verified failure) |

## Out of scope

- Code signing certificates (Authenticode) and EV signing; SmartScreen warning is documented in release notes.
- Pushing commits, creating Git tags, or publishing an actual GitHub Release during this task.
- Linux (`.deb`/`.AppImage`/`.flatpak`) and macOS (`.dmg`/`.app`) installers.
- Auto-updater inside the application.
- Translating the `ezeyes` application UI itself (only the Inno Setup installer offers English + Spanish).

## Notes

- **Version source:** `[workspace.package].version` in `Cargo.toml` is already `0.1.0`; `ezeyes.iss` uses `#ifndef AppVersion` defaulting to `"0.1.0"` and accepts `/DAppVersion=<ver>` from `just installer` and `release.yml`.
- **Single-instance & reset:** `app/src/main.rs` already supports `--minimized` (via `startup::parse_args`) and `--reset` (restores identity gamma ramps when no other instance is running, which is why the uninstaller closes `ezeyes.exe` before invoking `--reset`).
- **Assets:** `assets/icon.ico` and `LICENSE` (MIT) already exist at the repository root.
- **Line endings:** All committed text files must use LF (`scripts/check.py line-endings`), including `packaging/windows/ezeyes.iss` and `.github/workflows/release.yml`.
- **Toolchain pinning:** `rust-toolchain.toml` pins `1.100.1`; `.github/workflows/release.yml` must use that exact version (matching `scripts/check.py toolchain` intent).
