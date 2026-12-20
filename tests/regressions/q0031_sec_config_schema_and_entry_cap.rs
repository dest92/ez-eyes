//! Security finding SEC-009: `schema_version` ignored and schedule entries uncapped.
//! Verifies unsupported schema versions and excessive schedule entries are rejected.

use ezeyes::config::{self, Config, ConfigError};
use ezeyes_core::{MAX_SCHEDULE_ENTRIES, Preset, Schedule, ScheduleEntry, ScheduleError, TimeOfDay};
use std::fs;
use std::path::PathBuf;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(ezeyes_platform::temp_file_name(tag, 1));
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create temp dir: {e}"));
        Self(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn q0031_sec_config_schema_and_entry_cap() {
    let dir = TempDir::new("ezeyes-q0031");
    let path = dir.0.join("config.toml");
    let bad_schema = r#"
schema_version = 99
enabled = true

[custom_tone]
kelvin = 6500
brightness = 1.0

[schedule]
transition_minutes = 45

[[schedule.entries]]
hour = 7
minute = 0
preset = "day"
"#;
    fs::write(&path, bad_schema).unwrap_or_else(|e| panic!("write config: {e}"));

    let err = config::load(&path);
    assert!(
        matches!(err, Err(ConfigError::UnsupportedSchema { version: 99, .. })),
        "expected UnsupportedSchema, got {err:?}"
    );
    let (loaded, warn) = config::load_or_default(&path);
    assert_eq!(loaded, Config::default());
    assert!(matches!(warn, Some(ConfigError::UnsupportedSchema { .. })));

    let mut entries = Vec::with_capacity(MAX_SCHEDULE_ENTRIES + 1);
    for idx in 0..=MAX_SCHEDULE_ENTRIES {
        let hour = u8::try_from(idx / 60).unwrap_or(0);
        let minute = u8::try_from(idx % 60).unwrap_or(0);
        let Ok(start) = TimeOfDay::new(hour, minute) else {
            panic!("valid time");
        };
        entries.push(ScheduleEntry {
            start,
            preset: Preset::Day,
        });
    }
    assert_eq!(
        Schedule::new(entries, 30),
        Err(ScheduleError::TooManyEntries)
    );
}
