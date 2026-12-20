//! Pure startup mode parsing, second-launch policy, and gamma reset helper.

use ezeyes_core::{Error, Gamma, Ramp};

/// Action selected from command-line arguments (excluding `argv[0]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMode {
    Version,
    Reset,
    Run { open_window: bool },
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
#[must_use]
pub fn parse_args(args: &[&str]) -> LaunchMode {
    if args.iter().any(|arg| *arg == "--version" || *arg == "-V") {
        return LaunchMode::Version;
    }
    if args.contains(&"--reset") {
        return LaunchMode::Reset;
    }
    let minimized = args.contains(&"--minimized");
    LaunchMode::Run {
        open_window: !minimized,
    }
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
