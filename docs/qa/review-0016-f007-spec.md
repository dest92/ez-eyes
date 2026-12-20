# QA Spec Review 0016 — F007 (`f007-schedule-config.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Spec:** `F:/Trabajo/ezeyes-dev1-f007/docs/specs/f007-schedule-config.md`
- **Checked against:** `docs/specs/TEMPLATE.md`, `docs/sdlc.md`, `docs/concurrency.md`, `docs/error-handling.md`, `docs/testing.md`, `docs/research/blue-light-science.md` §5.2, and ultraminimalism rules.

## Verdict: **APPROVED**

Clean, minimal, deterministic spec that keeps `ezeyes-core` dependency-free (private TOML DTOs + `TryFrom` in `app/src/config.rs`), reuses `F001`'s `Tone::interpolate` (mired + smoothstep) and `F002`'s `Engine::apply_if_current`, and covers midnight wrap, clock jumps, cancellation, and corrupt-config fallback cleanly.

## Findings (Non-blocking)

| ID | Severity | Location | Finding | Action |
| --- | --- | --- | --- | --- |
| F7-01 | `nit` | `AC11` (Notes) | Atomic `save` uses temp file + rename. With Windows prioritized, confirm saving **over an existing** `config.toml` succeeds cleanly on Windows. | Cover overwrite in `config_roundtrips_toml` (save twice to same path). |
| F7-02 | `nit` | Notes (`RawConfig`) | `docs/research/platform-apis.md` §4.4 suggests `schema_version: u32` for future config migrations. | Optional: include `schema_version: u32` (default `1`) in `RawConfig`, or defer until schema changes. |
| F7-03 | `nit` | Notes (`app/src/lib.rs`) | Exposing `config` via `app/src/lib.rs` for tests adds a small lib target to `app`. | Acceptable if kept minimal; verify `just architecture` passes. |

## Checklist

- Filename `f007-schedule-config.md`: lowercase `fNNN-slug.md`. **OK**
- Template compliance (`Status`, `US`, `Given/When/Then`, `Out of scope`, `Notes`). **OK**
- Every AC (`AC1`–`AC15`) mapped to a concrete deterministic test name. **OK**
- Transitions: mired + smoothstep easing reused from F001; `45 min` default within research `45–60 min`. **OK**
- Determinism: `FakeClock`, explicit `utc_offset_secs`, no sleeps/threads, isolated temp dirs. **OK**
- Error handling: typed `ScheduleError` and `ConfigError`, no panics on corrupt/invalid TOML, fallback to defaults. **OK**
- Minimalism: zero new deps in `ezeyes-core`, zero speculative traits, `directories` (`MIT OR Apache-2.0`) compatible with `deny.toml`. **OK**
