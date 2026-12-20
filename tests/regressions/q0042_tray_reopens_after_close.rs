//! Regression eval q0042: tray Open settings must reopen the window after closing.
//!
//! Covers:
//! 1. Pure `update()` cycle: Open -> Close -> Open always emits `Cmd::OpenWindow`.
//! 2. Single-thread executor (`pool_size(1)`) delivers repeated tray messages while idle.
//! 3. `app/src/main.rs` must not emit a duplicate `Msg::WindowClosed` from `close_events()`,
//!    which can race with a fast reopen and immediately close the newly opened window.

use ezeyes::config::Config;
use ezeyes::ui::{Cmd, Msg, State, update};
use iced::futures::StreamExt;
use iced::futures::channel::mpsc as async_mpsc;
use iced::futures::executor::ThreadPoolBuilder;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn q0042_update_reopens_after_close_repeatedly() {
    let mut state = State::new(Config::default());
    for _ in 0..3 {
        let open_cmds = update(&mut state, Msg::TrayOpenSettings);
        assert_eq!(open_cmds, vec![Cmd::OpenWindow]);
        assert!(state.window_open);

        let close_cmds = update(&mut state, Msg::WindowClosed);
        assert_eq!(close_cmds, vec![Cmd::CloseWindow]);
        assert!(!state.window_open);
    }

    let reopen_cmds = update(&mut state, Msg::TrayOpenSettings);
    assert_eq!(reopen_cmds, vec![Cmd::OpenWindow]);
    assert!(state.window_open);
}

#[test]
fn q0042_single_thread_executor_delivers_tray_messages_while_idle() -> Result<(), String> {
    let pool = ThreadPoolBuilder::new()
        .pool_size(1)
        .stack_size(128 * 1024)
        .create()
        .map_err(|err| format!("failed to create single-thread executor: {err}"))?;

    let (mut tx, mut rx) = async_mpsc::channel::<Msg>(64);
    let (done_tx, done_rx) = mpsc::channel::<Vec<Msg>>();

    pool.spawn_ok(async move {
        let mut received = Vec::new();
        while let Some(msg) = rx.next().await {
            received.push(msg);
            if received.len() == 3 {
                break;
            }
        }
        let _ = done_tx.send(received);
    });

    assert!(tx.try_send(Msg::TrayOpenSettings).is_ok());
    assert!(tx.try_send(Msg::WindowClosed).is_ok());
    assert!(tx.try_send(Msg::TrayOpenSettings).is_ok());

    let msgs = done_rx
        .recv_timeout(Duration::from_secs(2))
        .map_err(|err| format!("single-thread executor stalled delivering tray messages: {err}"))?;
    assert_eq!(
        msgs,
        vec![
            Msg::TrayOpenSettings,
            Msg::WindowClosed,
            Msg::TrayOpenSettings
        ]
    );
    Ok(())
}

#[test]
fn q0042_close_events_guarded_by_window_id_and_no_take() {
    let main_src = include_str!("../../app/src/main.rs");
    assert!(
        main_src.contains("window::close_events().map(AppMsg::Closed)"),
        "main.rs must observe window::close_events() so OS/CloseMainWindow closes clear window_id"
    );
    assert!(
        main_src.contains("AppMsg::Closed(id)") && main_src.contains("app.window_id == Some(id)"),
        "AppMsg::Closed must only clear window_id/window_open when id matches the active window"
    );
    assert!(
        !main_src.contains("g.take()"),
        "MsgBridge must not consume the receiver with .take() on subscription start"
    );
}

#[test]
fn q0042_shared_receiver_survives_subscription_restart() -> Result<(), String> {
    use iced::futures::{Stream, stream};
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::task::Poll;

    let (mut tx, rx) = async_mpsc::channel::<Msg>(16);
    let shared = Arc::new(Mutex::new(rx));
    let make_stream = || {
        let rx = Arc::clone(&shared);
        stream::poll_fn(move |cx| {
            let Ok(mut guard) = rx.lock() else {
                return Poll::Ready(None);
            };
            Pin::new(&mut *guard).as_mut().poll_next(cx)
        })
    };

    assert!(tx.try_send(Msg::TrayOpenSettings).is_ok());
    let pool = ThreadPoolBuilder::new()
        .pool_size(1)
        .stack_size(128 * 1024)
        .create()
        .map_err(|err| format!("pool create failed: {err}"))?;

    // First stream receives one message, then is dropped (simulating subscription teardown).
    let (tx1, rx1) = mpsc::channel();
    let mut s1 = make_stream();
    pool.spawn_ok(async move {
        let _ = tx1.send(s1.next().await);
    });
    assert_eq!(
        rx1.recv_timeout(Duration::from_secs(2)),
        Ok(Some(Msg::TrayOpenSettings))
    );

    // Second stream created from the same shared receiver still gets subsequent tray messages.
    assert!(tx.try_send(Msg::TrayOpenSettings).is_ok());
    let (tx2, rx2) = mpsc::channel();
    let mut s2 = make_stream();
    pool.spawn_ok(async move {
        let _ = tx2.send(s2.next().await);
    });
    assert_eq!(
        rx2.recv_timeout(Duration::from_secs(2)),
        Ok(Some(Msg::TrayOpenSettings))
    );
    Ok(())
}
