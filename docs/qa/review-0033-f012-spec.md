# QA Spec Review 0033 — F012 (`f012-idle-memory.md`)

- **Date:** 2026-12-20
- **Reviewer:** QA (SDD spec gate)
- **Files reviewed:** `F:/Trabajo/ezeyes-perf/docs/specs/f012-idle-memory.md`, `docs/perf.md`, `scripts/measure_perf.ps1`

## Verdict: **APPROVED**

Textbook Rust Performance Book workflow (measure -> isolate bottlenecks -> optimize individually -> guard with budget eval), crisp numeric ACs (`AC1`–`AC7`), honest separation of Working Set trimming vs Private Bytes, safe measurement script (refuses if `ezeyes` running, kills only its own PID, always runs `--reset` in `finally`), and strict adherence to `panic = "unwind"` and release-profile invariants.

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| F12-01 | `nit` | `scripts/measure_perf.ps1:150` | Refuses cleanly if `ezeyes` is running, stops only its own PID, and resets gamma in `finally`. Also note `$ExePath --reset` runs even if `Start-Process` failed (harmless). | Optional: guard `--reset` with `if ($null -ne $proc)` if desired. |
| F12-02 | `nit` | `scripts/measure_perf.ps1:92` | `Format-MB` divides by `1MB` (binary MiB) while labeling `MB`; `docs/perf.md` correctly writes `MiB`. | Optional: label `MiB` in script table output for consistency. |

## Checklist

- Measurable numeric ACs (`<= 3.50 MiB` idle private, `<= 10.00 MiB` WS, `<= 12` threads, `<= 0.1%` CPU, post-close targets): **OK**
- Rust Perf Book methodology (baseline recorded, individual experiments table, opt-in guard `q0024` + deterministic `idle_no_polling`): **OK**
- Honesty on WS trimming vs Private Bytes (`docs/perf.md`): **OK**
- Script safety (single-instance check, own PID only, `--reset` in `finally`): **OK**
- Preserves `panic = "unwind"` and `lto = "fat"` release profile: **OK**
