//! Issue P0: raw debug error strings leaked into the UI without a single message catalog.
//! Root cause: error strings were scattered inline across worker, UI, and main.
//! Fixed in: fix/gamma-range (centralized exhaustive `app/src/messages.rs`).

use ezeyes::config::ConfigError;
use ezeyes::messages::{
    Notice, from_config_error, from_engine_error, from_gamma_error, from_tone_error,
};
use ezeyes_core::{EngineError, Error, ToneError};
use std::io;
use std::path::PathBuf;

fn assert_plain(msg: &str) {
    assert!(!msg.trim().is_empty(), "message must not be empty");
    for forbidden in ["{", "}", "::", "Unsupported", "BadRamp", "NoDisplay"] {
        assert!(
            !msg.contains(forbidden),
            "message {msg:?} contains raw debug token {forbidden:?}"
        );
    }
}

fn check_config_errors() {
    let path = PathBuf::from("config.toml");
    let config_errors = [
        ConfigError::NoConfigDir,
        ConfigError::Io {
            path: path.clone(),
            source: io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
        },
        ConfigError::InvalidTone {
            path: path.clone(),
            reason: ToneError::KelvinOutOfRange,
        },
        ConfigError::InvalidSchedule {
            path,
            reason: ezeyes_core::ScheduleError::EmptySchedule,
        },
    ];
    for err in &config_errors {
        assert_plain(from_config_error(err).text());
    }
}

#[test]
fn q0018_every_error_has_a_message() {
    for err in [Error::Unsupported, Error::NoDisplay, Error::BadRamp] {
        assert_plain(from_gamma_error(&err).text());
    }
    for err in [ToneError::KelvinOutOfRange, ToneError::BrightnessOutOfRange] {
        assert_plain(from_tone_error(&err).text());
    }
    let engine_errors = [
        EngineError::Backend {
            display: None,
            source: Error::Unsupported,
        },
        EngineError::Backend {
            display: Some(1),
            source: Error::NoDisplay,
        },
        EngineError::PartialApply {
            failed_display: 1,
            source: Error::BadRamp,
            rollback_failures: Vec::new(),
        },
        EngineError::RestoreFailed {
            failures: Vec::new(),
        },
        EngineError::ShutDown,
    ];
    for err in &engine_errors {
        assert_plain(from_engine_error(err).text());
    }
    check_config_errors();
    for notice in [
        Notice::WriterBusy,
        Notice::SingleInstanceFailed,
        Notice::UnlockFailed,
        Notice::UnlockEnabled,
        Notice::WindowsLimited,
        Notice::FilterOn,
        Notice::FilterPaused,
        Notice::FollowingSchedule,
        Notice::ManualMode,
        Notice::TrayTooltip,
        Notice::TrayDay,
        Notice::TrayEvening,
        Notice::TrayNight,
        Notice::TrayLateNight,
        Notice::TrayTogglePause,
        Notice::TrayOpenSettings,
        Notice::TrayQuit,
    ] {
        assert_plain(notice.text());
    }
}
