# QA Code Review 0017 — `feat/f007-schedule` (Before Merge)

- **Date:** 2026-12-20
- **Reviewer:** QA (code review before merge, following `.claude/skills/qa-review-checklist/SKILL.md`)
- **Worktree / Commits:** `F:/Trabajo/ezeyes-dev1-f007` (`af82585` spec -> `50f24a2` red tests -> `da1ccd7` core schedule -> `2cf7dc8` app config -> `55ef245` docs -> `656e335` fmt)
- **Base:** `main` (`diff main...HEAD`)

## Verdict: **PASS**

Clean, minimal, deterministic implementation of `F007`. `ezeyes-core` stays dependency-free, `app/src/config.rs` uses private TOML DTOs with typed fallback errors and atomic writes, and all gates (including `spec-names`) pass. Ready to merge.

## TDD Evidence

- `af82585`: approved spec committed first.
- `50f24a2`: tests only (`app/tests/config.rs`, `crates/ezeyes-core/tests/schedule.rs` — zero production code).
- `da1ccd7` + `2cf7dc8`: core and app implementations.

## Gates

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo fmt --all -- --check` | `0` | Clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `0` | Clean |
| `cargo test --locked --workspace --all-features` | `0` | 60 passed (`config`: 5, `regressions`: 5, `smoke`: 1, `engine`: 9, `engine_failures`: 8, `presets`: 12, `q0004`: 1, `ramp`: 4, `schedule`: 10, `windows::tests`: 5), 0 failed, 2 ignored |
| `python scripts/check.py file-size` | `0` | `file-size: OK` (`schedule.rs`: 289, `config.rs`: 261) |
| `python scripts/check.py architecture` | `0` | `architecture: OK` |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py line-endings` | `0` | `line-endings: OK` |
| `python scripts/check.py spec-names` | `0` | `spec-names: OK` |

## Findings

| ID | Severity | File:Line | Description | Proposed Fix | Required Eval |
| --- | --- | --- | --- | --- | --- |
| F7C-01 | `nit` | `app/src/config.rs:116-119` | `fs::remove_file(&tmp)` runs on `rename` error, not on partial `fs::write` error. | Optional: remove `tmp` on `fs::write` failure too. | N/A |
| F7C-02 | `nit` | `app/src/config.rs:116` | `path.with_extension("toml.tmp")` assumes `.toml` extension. | Fine for `config.toml`; no change needed. | N/A |
| F7C-03 | `nit` | `crates/ezeyes-core/src/schedule.rs:289` | At 289 / 300 lines. | Split before adding future schedule functionality. | N/A |

## Hard Rules Checklist

- English-only, <= 300 lines/file, zero `unsafe`, no `unwrap`/`expect`/`panic`/`indexing_slicing`: **OK**
- `ezeyes-core` dependency-free (`serde`, `toml`, `directories`, `thiserror` only in `app`): **OK**
- Determinism (`FakeClock`, Euclidean UTC offset wrap, clock jump handling, generation cancel, isolated temp dirs): **OK**
- Config error handling (corrupt TOML & invalid domain values -> `Config::default()` + typed `ConfigError`, never panics): **OK**
- Minimalism (reuses F001 `Tone::interpolate` & F002 `Engine::apply_if_current`, includes `schema_version = 1`): **OK**
