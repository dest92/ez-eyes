//! TOML configuration persistence with typed error reporting and safe defaults.

#[path = "config_io.rs"]
mod config_io;

use directories::ProjectDirs;
use ezeyes_core::{
    MAX_SCHEDULE_ENTRIES, Preset, Schedule, ScheduleEntry, ScheduleError, TimeOfDay, Tone,
    ToneError,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Current configuration schema version.
pub const SCHEMA_VERSION: u32 = 1;
/// Maximum allowed configuration file size (64 KiB).
pub const MAX_CONFIG_BYTES: usize = 64 * 1024;

/// User configuration persisted to `config.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub custom_tone: Tone,
    pub schedule: Schedule,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            custom_tone: Tone::DAY,
            schedule: Schedule::default(),
        }
    }
}

/// Typed errors returned when resolving, reading, validating, or writing configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("could not determine OS config directory")]
    NoConfigDir,
    #[error("config IO error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("config at {path} is not a regular file")]
    NotRegularFile { path: PathBuf },
    #[error("config at {path} exceeds {limit} bytes")]
    TooLarge { path: PathBuf, limit: usize },
    #[error("unsupported config schema version {version} at {path}")]
    UnsupportedSchema { path: PathBuf, version: u32 },
    #[error("corrupt TOML config at {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("failed to serialize config: {source}")]
    Serialize {
        #[source]
        source: toml::ser::Error,
    },
    #[error("invalid tone in config at {path}: {reason:?}")]
    InvalidTone { path: PathBuf, reason: ToneError },
    #[error("invalid schedule in config at {path}: {reason:?}")]
    InvalidSchedule {
        path: PathBuf,
        reason: ScheduleError,
    },
}

/// Returns the platform-standard configuration file path (`.../ezeyes/config.toml`).
///
/// # Errors
/// Returns [`ConfigError::NoConfigDir`] when the OS config directory cannot be resolved.
pub fn default_path() -> Result<PathBuf, ConfigError> {
    let dirs = ProjectDirs::from("", "", "ezeyes").ok_or(ConfigError::NoConfigDir)?;
    Ok(dirs.config_dir().join("config.toml"))
}

/// Loads and validates a configuration file strictly.
///
/// # Errors
/// Returns a typed [`ConfigError`] on IO failure, corrupt TOML, or invalid domain values.
pub fn load(path: &Path) -> Result<Config, ConfigError> {
    let contents = config_io::read_bounded(path)?;
    let raw: RawConfig = toml::from_str(&contents).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })?;
    raw.into_domain(path)
}

/// Loads configuration, falling back to [`Config::default()`] when missing or invalid.
/// Missing files return no error; corrupt or invalid files return the error for reporting.
#[must_use]
pub fn load_or_default(path: &Path) -> (Config, Option<ConfigError>) {
    match load(path) {
        Ok(cfg) => (cfg, None),
        Err(ConfigError::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
            (Config::default(), None)
        }
        Err(err) => (Config::default(), Some(err)),
    }
}

/// Serializes and atomically writes `config` to `path`, creating missing parent directories.
///
/// # Errors
/// Returns [`ConfigError::Serialize`] or [`ConfigError::Io`] if writing fails.
pub fn save(path: &Path, config: &Config) -> Result<(), ConfigError> {
    let raw = RawConfig::from_domain(config);
    let body = toml::to_string_pretty(&raw).map_err(|source| ConfigError::Serialize { source })?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(dir) = parent {
        fs::create_dir_all(dir).map_err(|source| ConfigError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
    }
    let tmp_dir = parent.unwrap_or_else(|| Path::new("."));
    let tmp = config_io::write_unique_temp(tmp_dir, body.as_bytes())?;
    if let Err(source) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(ConfigError::Io {
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}

const fn default_schema_version() -> u32 {
    SCHEMA_VERSION
}

#[derive(Debug, Serialize, Deserialize)]
struct RawConfig {
    #[serde(default = "default_schema_version")]
    schema_version: u32,
    enabled: bool,
    custom_tone: RawTone,
    schedule: RawSchedule,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct RawTone {
    kelvin: u16,
    brightness: f32,
}

#[derive(Debug, Serialize, Deserialize)]
struct RawSchedule {
    transition_minutes: u16,
    entries: Vec<RawEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RawEntry {
    hour: u8,
    minute: u8,
    preset: RawPreset,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_tone: Option<RawTone>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RawPreset {
    Day,
    Soft,
    Evening,
    Night,
    LateNight,
    Custom,
}

impl RawTone {
    const fn from_domain(tone: Tone) -> Self {
        Self {
            kelvin: tone.kelvin(),
            brightness: tone.brightness(),
        }
    }

    fn into_domain(self, path: &Path) -> Result<Tone, ConfigError> {
        Tone::new(self.kelvin, self.brightness).map_err(|reason| ConfigError::InvalidTone {
            path: path.to_path_buf(),
            reason,
        })
    }
}

impl RawConfig {
    fn from_domain(config: &Config) -> Self {
        let entries = config
            .schedule
            .entries()
            .iter()
            .map(|entry| {
                let (preset, custom_tone) = match entry.preset {
                    Preset::Day => (RawPreset::Day, None),
                    Preset::Soft => (RawPreset::Soft, None),
                    Preset::Evening => (RawPreset::Evening, None),
                    Preset::Night => (RawPreset::Night, None),
                    Preset::LateNight => (RawPreset::LateNight, None),
                    Preset::Custom(tone) => (RawPreset::Custom, Some(RawTone::from_domain(tone))),
                };
                RawEntry {
                    hour: entry.start.hour(),
                    minute: entry.start.minute(),
                    preset,
                    custom_tone,
                }
            })
            .collect();
        Self {
            schema_version: SCHEMA_VERSION,
            enabled: config.enabled,
            custom_tone: RawTone::from_domain(config.custom_tone),
            schedule: RawSchedule {
                transition_minutes: config.schedule.transition_minutes(),
                entries,
            },
        }
    }

    fn into_domain(self, path: &Path) -> Result<Config, ConfigError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ConfigError::UnsupportedSchema {
                path: path.to_path_buf(),
                version: self.schema_version,
            });
        }
        if self.schedule.entries.len() > MAX_SCHEDULE_ENTRIES {
            return Err(ConfigError::InvalidSchedule {
                path: path.to_path_buf(),
                reason: ScheduleError::TooManyEntries,
            });
        }
        let custom_tone = self.custom_tone.into_domain(path)?;
        let mut entries = Vec::with_capacity(self.schedule.entries.len());
        for raw in self.schedule.entries {
            let start = TimeOfDay::new(raw.hour, raw.minute).map_err(|reason| {
                ConfigError::InvalidSchedule {
                    path: path.to_path_buf(),
                    reason,
                }
            })?;
            let preset = match raw.preset {
                RawPreset::Day => Preset::Day,
                RawPreset::Soft => Preset::Soft,
                RawPreset::Evening => Preset::Evening,
                RawPreset::Night => Preset::Night,
                RawPreset::LateNight => Preset::LateNight,
                RawPreset::Custom => {
                    let tone = match raw.custom_tone {
                        Some(t) => t.into_domain(path)?,
                        None => custom_tone,
                    };
                    Preset::Custom(tone)
                }
            };
            entries.push(ScheduleEntry { start, preset });
        }
        let schedule =
            Schedule::new(entries, self.schedule.transition_minutes).map_err(|reason| {
                ConfigError::InvalidSchedule {
                    path: path.to_path_buf(),
                    reason,
                }
            })?;
        Ok(Config {
            enabled: self.enabled,
            custom_tone,
            schedule,
        })
    }
}
