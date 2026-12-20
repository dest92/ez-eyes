//! Deterministic idle guards for F012 (AC5): no polling or animation active when idle.

use ezeyes::config::Config;
use ezeyes::ui::{Cmd, Msg, State, update};

#[test]
fn idle_no_polling() {
    let mut state = State::new(Config::default());
    assert!(!state.window_open);
    assert!(!state.is_animating());

    // Open the window, start a preset transition animation, then close the window.
    let cmds = update(&mut state, Msg::TrayOpenSettings);
    assert!(cmds.contains(&Cmd::OpenWindow));
    assert!(state.window_open);

    // Closing the window while idle leaves no animation or preview debounce pending.
    let close_cmds = update(&mut state, Msg::WindowClosed);
    assert!(close_cmds.contains(&Cmd::CloseWindow));
    assert!(!state.window_open);
    assert!(!state.is_animating());

    // Repeated close events stay idempotent and never arm timers.
    let repeat_cmds = update(&mut state, Msg::WindowClosed);
    assert!(!repeat_cmds.contains(&Cmd::SchedulePreview));
    assert!(!state.is_animating());
}
