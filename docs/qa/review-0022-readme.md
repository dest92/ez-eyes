# QA Review 0022 — `docs/readme` (`README.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (quick review before merge)
- **Branch / Tree:** `docs/readme` in `F:/Trabajo/ezeyes-readme` (`git diff main...HEAD -- README.md`)

## Verdict: **PASS**

Crisp, clean, ultra-minimal 51-line README with accurate CI badge URL, valid relative links (`LICENSE`, `docs/research/*.md`, `AGENTS.md`, `docs/`), and honest no-medical-claims framing. Ready to merge (see minor precision nits below).

## Checks

- **CI badge URL:** `https://github.com/dest92/ez-eyes/actions/workflows/ci.yml/badge.svg` matches `.github/workflows/ci.yml`. **OK**
- **Linked paths:** `LICENSE`, `docs/research/blue-light-science.md`, `docs/research/platform-apis.md`, `AGENTS.md`, `docs/` all exist. **OK**
- **Screenshot placeholder:** HTML comment `<!-- screenshot: docs/assets/ui.png -->` (not a broken image). **OK**
- **Line endings / English:** Clean LF, English-only. **OK**

## Findings (Non-blocking)

| ID | Severity | Line | Description | Suggested Fix |
| --- | --- | --- | --- | --- |
| RD-01 | `nit` | `README.md:21-27` | Presets table lists research *ranges* (`80–100%`, `55–70%`, `30–45%`, `15–25%`) rather than the actual defaults in `crates/ezeyes-core/src/preset.rs` (`100%`, `65%`, `40%`, `20%`, Custom `1000–6500 K` / `15–100%`). | Optional: list the exact defaults alongside or instead of ranges. |
| RD-02 | `nit` | `README.md:31` | Says `Windows — working` (accurate once `feat/f008-ui` merges; on `main`, `app/src/main.rs` is still empty until F008 lands). | Merge after `feat/f008-ui`, or note "backend ready" until F008 lands. |
| RD-03 | `nit` | `README.md:41-42` | Uses `cargo build --release -p ezeyes` and `./target/release/ezeyes`. | Optional: add `--locked` and note `ezeyes.exe` on Windows. |
