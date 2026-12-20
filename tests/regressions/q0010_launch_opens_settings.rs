//! Issue: launching ezeyes manually showed tray only with no window.
//! Root cause: `boot()` always initialized `window_id: None` without opening settings.
//! Fixed in: fix/first-run-window (default opens window; `--minimized` starts tray-only).

use ezeyes::startup::{LaunchMode, parse_args};

#[test]
fn q0010_launch_opens_settings() {
    assert_eq!(parse_args(&[]), LaunchMode::Run { open_window: true });
    assert_eq!(
        parse_args(&["--minimized"]),
        LaunchMode::Run { open_window: false }
    );
    assert_eq!(parse_args(&["--reset"]), LaunchMode::Reset);
    assert_eq!(parse_args(&["--version"]), LaunchMode::Version);
    assert_eq!(parse_args(&["-V"]), LaunchMode::Version);
}
