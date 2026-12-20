# Review 0041 — P0 fix: tray "Open settings" reopen after window close

- **Branch:** `fix/tray-reopen` (`F:/Trabajo/ezeyes-perf`)
- **Commit:** `169e7da` (`fix(app): guard window::Id on close events and keep MsgBridge receiver`)
- **Diff:** `main...HEAD`
- **Verdict:** **PASS**

## Root cause & fix verification

| Check | Status | Notes |
| --- | --- | --- |
| ID-guarded close requests | OK | `AppMsg::CloseReq(id)` only delegates to `update_ui(app, Msg::WindowClosed)` when `app.window_id == Some(id)`. |
| ID-guarded close events | OK | `AppMsg::Closed(id)` clears `app.window_id` and `app.ui.window_open` only when `app.window_id == Some(id)`, preventing a stale close event from closing a freshly reopened window. `trim_working_set()` runs only when `app.window_id.is_none()`. |
| `MsgBridge` receiver kept | OK | `MsgBridge(Arc<Mutex<async_mpsc::Receiver<Msg>>>)` never calls `.take()`. `MsgBridge::stream` polls the shared receiver via `stream::unfold` + `poll_fn`, so restarting the subscription never drops future tray messages. |
| No idle memory / CPU regression | OK | Zero new threads, zero polling loops, `idle_no_polling` passes. `bg::install_panic_hook` moved out of `main.rs` cleanly. |
| Safety / lints / limits | OK | No `unwrap`, `expect`, or panic in production code. `app/src/main.rs` is `297` lines (passes `file-size` <= 300). |
| `q0042` eval fails without fix | OK | `q0042_close_events_guarded_by_window_id_and_no_take` fails on `main` (untyped `close_events()`, missing `app.window_id == Some(id)` guard, and `g.take()` present). |

## Automated gates executed
All passed (exit `0`):
- `cargo fmt --check --manifest-path F:/Trabajo/ezeyes-perf/Cargo.toml`
- `cargo clippy --locked --manifest-path F:/Trabajo/ezeyes-perf/Cargo.toml --workspace --all-targets --all-features -- -D warnings`
- `cargo test --locked --manifest-path F:/Trabajo/ezeyes-perf/Cargo.toml --workspace --all-features` (including all 4 `q0042` tests and `idle_no_polling`; hardware/budget tests remained `#[ignore]`)
- `python F:/Trabajo/ezeyes-perf/scripts/check.py file-size` -> `OK`
- `python F:/Trabajo/ezeyes-perf/scripts/check.py architecture` -> `OK`

## Findings

| ID | Severity | File | Description | Recommendation |
| --- | --- | --- | --- | --- |
| TR-01 | Nit | `tests/regressions/q0042_tray_reopens_after_close.rs` | `q0042_close_events_guarded_by_window_id_and_no_take` asserts `!main_src.contains("g.take()")`, while `MsgBridge` now lives in `app/src/bg.rs`. | Optional follow-up: check `bg.rs` too or drop the string check in favor of the behavioral restart test. |
| TR-02 | Nit | `app/src/main.rs` | File is `297/300` lines after extracting `install_panic_hook`. | Fine for this hotfix; keep an eye on the ceiling on the next `main.rs` change. |
| TR-03 | Nit | git history | `169e7da` bundles the fix and `q0042` in one commit rather than a separate test-first commit. | Acceptable for an urgent P0 hotfix; `q0042` demonstrably fails against `main`. |

## Summary
Minimal, correct fix for the stale `window_id` close race and single-shot `MsgBridge` receiver drop. Ready to merge.
