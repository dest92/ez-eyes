# Review 0040 — F013 Windows release installer & workflow

- **Branch:** `feat/release-installer` (`F:/Trabajo/ezeyes-release`)
- **Commits:** `69f053f` (`docs(spec): approve F013 Windows release spec`), `e546988` (merge `main`), `7fce16c` (`feat(release): Windows installer and tag-triggered GitHub Release (F013)`)
- **Diff:** `main...HEAD` (7 files changed, `+383` lines)
- **Spec:** `docs/specs/f013-windows-release.md` (approved in `docs/qa/review-0039-f013-spec.md`)
- **Verdict:** **PASS**

## Verification

### Automated gates (`scripts/check.py`)
All executed checks exited `0`:
- `release`: OK
- `file-size`: OK
- `architecture`: OK
- `just-recipes`: OK
- `line-endings`: OK
- `spec-names`: OK
- `toolchain`: OK

### Local installer artifact
- Confirmed `F:/Trabajo/ezeyes-release/target/installer/ezeyes-setup-0.1.0.exe` exists: `3,421,853` bytes (`3.26 MiB`).

## Checklist

| Area | Status | Notes |
| --- | --- | --- |
| `.github/workflows/release.yml` — trigger | OK | `push: tags: ['v*.*.*']`. |
| `.github/workflows/release.yml` — permissions & secrets | OK | `permissions: contents: write` only; uses only `${{ github.token }}` (`GH_TOKEN`), no extra secrets. |
| `.github/workflows/release.yml` — pinned actions & toolchain | OK | `actions/checkout@v4`, `dtolnay/rust-toolchain@1.100.1` (matches `rust-toolchain.toml`), `Swatinem/rust-cache@v2`, `actions/setup-python@v5`, `taiki-e/install-action@v2`. |
| `.github/workflows/release.yml` — tag/version check & build | OK | Verifies git tag `vX.Y.Z` matches workspace version via `scripts/check.py` (`check.workspace_version()`). Runs gates (`fmt-check`, `check`, `lint`, `deterministic`, `size-check`, `architecture`, `just-recipes`, `line-endings`, `spec-names`, `toolchain`, `deny`, `python scripts/check.py release`). Builds with `cargo build --locked --release -p ezeyes`. |
| `.github/workflows/release.yml` — Inno Setup & artifacts | OK | Checks preinstalled `ISCC.exe` (PATH / `Program Files (x86)` / `%LOCALAPPDATA%`) with `choco install innosetup -y` fallback. Outputs `dist/ezeyes-setup-<ver>.exe`, `dist/ezeyes-<ver>-windows-x64.exe`, and UTF-8 no-BOM LF `dist/SHA256SUMS.txt`. |
| `.github/workflows/release.yml` — GitHub Release | OK | `gh release create "v$ver"` with all 3 artifacts, `--title "ezeyes v$ver"`, and `--notes-file docs/release-notes/$ver.md`. Ready for first tag push. |
| `packaging/windows/ezeyes.iss` — per-user & AppId | OK | Fixed `AppId={{7B2E9A3D-4F18-4C6B-9E51-8A3D2F6C0E41}`, `DefaultDirName={localappdata}\Programs\ezeyes`, `PrivilegesRequired=lowest`, `LicenseFile=..\..\LICENSE`, `SetupIconFile=..\..\assets\icon.ico`, `CloseApplications=yes`, English (default) and Spanish languages. |
| `packaging/windows/ezeyes.iss` — autostart | OK | Opt-in, **default OFF** (`Flags: unchecked`). Writes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value `ezeyes` -> `"{app}\ezeyes.exe" --minimized` with `Flags: uninsdeletevalue`. |
| `packaging/windows/ezeyes.iss` — upgrade & uninstall | OK | `PrepareToInstall` stops running `ezeyes.exe` hidden before overwriting. `[UninstallRun]` stops `ezeyes.exe` then runs `"{app}\ezeyes.exe" --reset` hidden; `CurUninstallStepChanged(usUninstall)` deletes the `HKCU` Run value. |
| `docs/release-notes/0.1.0.md` | OK | Accurate presets (`Day 6500K/100%`, `Soft 5800K/100%`, `Evening 3500K/65%`, `Night 2700K/40%`, `Late night 1900K/20%`, `Custom 1000–6500K`), links `docs/research/blue-light-science.md`, non-medical framing, documents installer/portable/`SHA256SUMS.txt`, unsigned SmartScreen warning ("More info" -> "Run anyway"), and known limits. |
| Spec nits (`F13-01`, `F13-02`, `F13-03`) | OK | All resolved from `review-0039-f013-spec.md`. |

## Findings

| ID | Severity | File | Description | Recommendation |
| --- | --- | --- | --- | --- |
| F13C-01 | Nit | `packaging/windows/ezeyes.iss` | `PrepareToInstall` and `[UninstallRun]` invoke `taskkill.exe /F /IM ezeyes.exe`, which skips `Drop`. | Acceptable because uninstall immediately runs `"{app}\ezeyes.exe" --reset` and upgrade launches the new binary; no change required. |
| F13C-02 | Nit | `.github/workflows/release.yml` | Runs individual `just` recipes instead of `just check-all` so it can also run `python scripts/check.py release`. | Fine as-is; avoids duplicating `check-all` logic if `release` is kept separate from CI PR gates. |

## Summary
Clean, minimal, first-run-ready Windows release pipeline and installer matching approved spec `f013-windows-release.md`. Ready to merge and tag.
