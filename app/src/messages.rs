//! Centralized catalog of user-facing errors, statuses, and notices.
//! All user-visible strings originate here via exhaustive matches (no wildcards).

use crate::config::ConfigError;
use ezeyes_core::{EngineError, Error, ToneError};

/// Typed user-facing message or status notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    DisplayUnsupported,
    DisplayNotFound,
    DisplayBadRamp,
    RestoreFailed,
    ShuttingDown,
    ToneKelvinRange,
    ToneBrightnessRange,
    ConfigNoDir,
    ConfigIo,
    ConfigNotFile,
    ConfigTooLarge,
    ConfigUnsupportedSchema,
    ConfigParse,
    ConfigSerialize,
    ConfigInvalidTone,
    ConfigInvalidSchedule,
    WriterBusy,
    SingleInstanceFailed,
    UnlockFailed,
    TrayFailed,
    ResetFailed,
    ResetUnsupported,
    ResetInstanceActive,
    UnknownCliArg,
    UnlockEnabled,
    UnlockAction,
    WindowsLimited,
    FilterOn,
    FilterPaused,
    AppliedOriginal,
    FollowingSchedule,
    ManualMode,
    TrayTooltip,
    TrayDay,
    TraySoft,
    TrayEvening,
    TrayNight,
    TrayLateNight,
    TrayTogglePause,
    TrayOpenSettings,
    TrayQuit,
}

impl Notice {
    /// Returns the short, plain English text shown to the user.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::DisplayUnsupported => "Your display rejected this filter level",
            Self::DisplayNotFound => "No display was found",
            Self::DisplayBadRamp => "Could not build display settings",
            Self::RestoreFailed => "Could not restore original display colors",
            Self::ShuttingDown => "Filter is shutting down",
            Self::ToneKelvinRange => "Color temperature is out of range",
            Self::ToneBrightnessRange => "Brightness is out of range",
            Self::ConfigNoDir => "Could not find the settings folder",
            Self::ConfigIo => "Could not read or save settings",
            Self::ConfigNotFile => "Settings path is not a regular file; using defaults",
            Self::ConfigTooLarge => "Settings file is too large; using defaults",
            Self::ConfigUnsupportedSchema => "Settings version is unsupported; using defaults",
            Self::ConfigParse => "Saved settings could not be read; using defaults",
            Self::ConfigSerialize => "Could not save settings",
            Self::ConfigInvalidTone => "Saved tone was invalid; using defaults",
            Self::ConfigInvalidSchedule => "Saved schedule was invalid; using defaults",
            Self::WriterBusy => "Filter is busy; please try again",
            Self::SingleInstanceFailed => "Could not check if ezeyes is already running",
            Self::UnlockFailed => "Could not request administrator permission",
            Self::TrayFailed => "Could not create the system tray icon",
            Self::ResetFailed => "Could not reset display colors",
            Self::ResetUnsupported => "Reset is currently available on Windows only",
            Self::ResetInstanceActive => "Close the running ezeyes instance before running --reset",
            Self::UnknownCliArg => "Unknown argument. Supported: --minimized, --reset, --version",
            Self::UnlockEnabled => "Full range enabled — sign out and back in to apply",
            Self::UnlockAction => "Unlock full range",
            Self::WindowsLimited => "Windows limits this filter ·",
            Self::FilterOn => "Filter on",
            Self::FilterPaused => "Filter paused",
            Self::AppliedOriginal => "Applied: original display",
            Self::FollowingSchedule => "Following schedule",
            Self::ManualMode => "Manual",
            Self::TrayTooltip => "ezeyes",
            Self::TrayDay => "Day (6500 K)",
            Self::TraySoft => "Soft (5800 K)",
            Self::TrayEvening => "Evening (3500 K)",
            Self::TrayNight => "Night (2700 K)",
            Self::TrayLateNight => "Late night (1900 K)",
            Self::TrayTogglePause => "Pause / Resume",
            Self::TrayOpenSettings => "Open settings",
            Self::TrayQuit => "Quit",
        }
    }
}

/// Maps a [`ezeyes_core::Error`] to a user-facing [`Notice`].
#[must_use]
pub const fn from_gamma_error(err: &Error) -> Notice {
    match err {
        Error::Unsupported => Notice::DisplayUnsupported,
        Error::NoDisplay => Notice::DisplayNotFound,
        Error::BadRamp => Notice::DisplayBadRamp,
    }
}

/// Maps a [`ToneError`] to a user-facing [`Notice`].
#[must_use]
pub const fn from_tone_error(err: &ToneError) -> Notice {
    match err {
        ToneError::KelvinOutOfRange => Notice::ToneKelvinRange,
        ToneError::BrightnessOutOfRange => Notice::ToneBrightnessRange,
    }
}

/// Maps an [`EngineError`] to a user-facing [`Notice`].
#[must_use]
pub const fn from_engine_error(err: &EngineError) -> Notice {
    match err {
        EngineError::Backend { source, .. } | EngineError::PartialApply { source, .. } => {
            from_gamma_error(source)
        }
        EngineError::RestoreFailed { .. } => Notice::RestoreFailed,
        EngineError::ShutDown => Notice::ShuttingDown,
    }
}

/// Maps a [`ConfigError`] to a user-facing [`Notice`].
#[must_use]
pub const fn from_config_error(err: &ConfigError) -> Notice {
    match err {
        ConfigError::NoConfigDir => Notice::ConfigNoDir,
        ConfigError::Io { .. } => Notice::ConfigIo,
        ConfigError::NotRegularFile { .. } => Notice::ConfigNotFile,
        ConfigError::TooLarge { .. } => Notice::ConfigTooLarge,
        ConfigError::UnsupportedSchema { .. } => Notice::ConfigUnsupportedSchema,
        ConfigError::Parse { .. } => Notice::ConfigParse,
        ConfigError::Serialize { .. } => Notice::ConfigSerialize,
        ConfigError::InvalidTone { .. } => Notice::ConfigInvalidTone,
        ConfigError::InvalidSchedule { .. } => Notice::ConfigInvalidSchedule,
    }
}
