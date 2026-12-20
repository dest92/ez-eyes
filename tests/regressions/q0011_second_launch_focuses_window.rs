//! Issue: launching a second ezeyes instance exited silently without focusing settings.
//! Root cause: single-instance check returned immediately with no IPC focus signal.
//! Fixed in: fix/first-run-window (signals running instance to open/focus settings).

use ezeyes::startup::{InstanceAction, instance_action};

#[test]
fn q0011_second_launch_focuses_window() {
    assert_eq!(instance_action(true, true), InstanceAction::Start);
    assert_eq!(instance_action(true, false), InstanceAction::Start);
    assert_eq!(
        instance_action(false, true),
        InstanceAction::SignalFocusAndExit
    );
    assert_eq!(instance_action(false, false), InstanceAction::ExitSilently);
}
