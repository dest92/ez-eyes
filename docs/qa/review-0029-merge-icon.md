# QA Review 0029 — Merge Commit `4ba112a` (`app/src/tray.rs`)

- **Date:** 2026-12-20
- **Reviewer:** QA (quick review before push)
- **Commit:** `4ba112a` in `F:/Trabajo/ezeyes` (`git diff HEAD^1 HEAD -- app/src/tray.rs`)

## Verdict: **PASS**

Clean, minimal, behavior-preserving merge resolution: combines `feat/app-icon`'s paused icon variant (`init(..., paused)` + `set_paused`) with `messages::Notice::TrayFailed`, extracts `build_menu()` (31 lines) and `failed()` (3 lines) so every function stays well under the 50-line limit. Ready to push.

## Findings (Non-blocking)

| ID | Severity | File:Line | Description | Action |
| --- | --- | --- | --- | --- |
| MI-01 | `minor` | `app/src/tray.rs:64-70` | Tray menu labels (`"Day (6500 K)"`, `"Evening (3500 K)"`, `"Night (2700 K)"`, `"Late night (1900 K)"`, `"Pause / Resume"`, `"Open settings"`, `"Quit"`) are inline literals outside `app/src/messages.rs`. Not a regression (they were inline before the merge, and `messages.rs` currently centralizes errors/statuses/notices, matching `view.rs`). | Optional follow-up: move all static UI/tray labels into `messages.rs` when adding i18n or a strict no-inline-strings rule. |
