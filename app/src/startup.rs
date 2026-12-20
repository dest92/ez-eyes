//! Pure startup mode parsing, second-launch policy, and gamma reset helper.

use ezeyes_core::{Error, Gamma, Ramp};
use std::time::Duration;

/// Minimum interval between consecutive focus-event notifications (rate limit).
pub const FOCUS_MIN_INTERVAL: Duration = Duration::from_millis(500);

/// Action selected from command-line arguments (excluding `argv[0]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMode {
    Version,
    Reset,
    Run { open_window: bool },
    UnknownArg,
}

/// Action selected after checking single-instance ownership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceAction {
    Start,
    SignalFocusAndExit,
    ExitSilently,
}

/// Parses CLI arguments into a [`LaunchMode`].
/// Defaults to opening the settings window; `--minimized` starts tray-only.
/// Rejects any unknown flag or positional argument with [`LaunchMode::UnknownArg`].
#[must_use]
pub fn parse_args(args: &[&str]) -> LaunchMode {
    let mut version = false;
    let mut reset = false;
    let mut minimized = false;
    for &arg in args {
        match arg {
            "--version" | "-V" => version = true,
            "--reset" => reset = true,
            "--minimized" => minimized = true,
            _ => return LaunchMode::UnknownArg,
        }
    }
    if version {
        LaunchMode::Version
    } else if reset {
        LaunchMode::Reset
    } else {
        LaunchMode::Run {
            open_window: !minimized,
        }
    }
}

/// Returns `true` when `--reset` is safe to execute (no other instance owns the lock).
#[must_use]
pub const fn reset_allowed(is_single: bool) -> bool {
    is_single
}

/// Returns `true` when a focus notification may be emitted without violating `min_interval`.
#[must_use]
pub fn should_emit_focus(last: Option<Duration>, now: Duration, min_interval: Duration) -> bool {
    last.is_none_or(|prev| now.saturating_sub(prev) >= min_interval)
}

/// Decides what the current process should do given single-instance ownership.
#[must_use]
pub const fn instance_action(is_single: bool, open_window: bool) -> InstanceAction {
    if is_single {
        InstanceAction::Start
    } else if open_window {
        InstanceAction::SignalFocusAndExit
    } else {
        InstanceAction::ExitSilently
    }
}

/// Writes exact linear identity ramps to every display returned by `backend`.
///
/// # Errors
/// Propagates the first [`Error`] returned by `displays()` or `apply()`.
pub fn reset_displays(backend: &mut impl Gamma, ramp_len: usize) -> Result<usize, Error> {
    let mut ids = backend.displays()?;
    ids.sort_unstable();
    ids.dedup();
    let identity = Ramp::identity(ramp_len);
    for &id in &ids {
        backend.apply(id, &identity)?;
    }
    Ok(ids.len())
}
