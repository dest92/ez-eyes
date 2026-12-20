use ezeyes::config::{self, Config, ConfigError};
use ezeyes_core::{Preset, Schedule, ScheduleEntry, TimeOfDay, Tone};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Result<Self, std::io::Error> {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("ezeyes_f007_{label}_{}_{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn config_roundtrips_toml() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new("roundtrip")?;
    let path = dir.path("nested/config.toml");

    let custom = Tone::new(3200, 0.55).map_err(|e| format!("{e:?}"))?;
    let schedule = Schedule::new(
        vec![
            ScheduleEntry {
                start: TimeOfDay::new(8, 15).map_err(|e| format!("{e:?}"))?,
                preset: Preset::Day,
            },
            ScheduleEntry {
                start: TimeOfDay::new(10, 0).map_err(|e| format!("{e:?}"))?,
                preset: Preset::Soft,
            },
            ScheduleEntry {
                start: TimeOfDay::new(19, 30).map_err(|e| format!("{e:?}"))?,
                preset: Preset::Custom(custom),
            },
            ScheduleEntry {
                start: TimeOfDay::new(22, 0).map_err(|e| format!("{e:?}"))?,
                preset: Preset::Night,
            },
        ],
        60,
    )
    .map_err(|e| format!("{e:?}"))?;
    let cfg = Config {
        enabled: false,
        custom_tone: custom,
        schedule,
    };

    config::save(&path, &cfg)?;
    let loaded = config::load(&path)?;
    assert_eq!(loaded, cfg);

    // F7-01: overwriting an existing config.toml succeeds cleanly on Windows.
    let updated = Config {
        enabled: true,
        custom_tone: Tone::EVENING,
        schedule: Schedule::default(),
    };
    config::save(&path, &updated)?;
    assert_eq!(config::load(&path)?, updated);

    // Legacy config without `soft` continues to load unchanged.
    let legacy = dir.path("legacy.toml");
    fs::write(
        &legacy,
        "schema_version = 1\nenabled = true\n[custom_tone]\nkelvin = 6500\nbrightness = 1.0\n[schedule]\ntransition_minutes = 45\n[[schedule.entries]]\nhour = 7\nminute = 0\npreset = \"day\"\n[[schedule.entries]]\nhour = 18\nminute = 0\npreset = \"evening\"\n[[schedule.entries]]\nhour = 21\nminute = 0\npreset = \"night\"\n[[schedule.entries]]\nhour = 23\nminute = 0\npreset = \"late_night\"\n",
    )?;
    assert_eq!(config::load(&legacy)?.schedule, Schedule::default());
    Ok(())
}

#[test]
fn config_missing_file_returns_defaults() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new("missing")?;
    let path = dir.path("does_not_exist.toml");

    let (cfg, warning) = config::load_or_default(&path);
    assert_eq!(cfg, Config::default());
    assert!(warning.is_none());
    assert!(!path.exists());
    Ok(())
}

#[test]
fn config_default_path_uses_directories() -> Result<(), Box<dyn std::error::Error>> {
    let path = config::default_path()?;
    assert_eq!(
        path.file_name().and_then(|n| n.to_str()),
        Some("config.toml")
    );
    Ok(())
}

#[test]
fn config_corrupt_toml_falls_back_with_typed_error() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new("corrupt")?;
    let path = dir.path("config.toml");
    fs::write(&path, "enabled = [broken")?;

    let err = config::load(&path);
    assert!(matches!(err, Err(ConfigError::Parse { .. })));

    let (cfg, warning) = config::load_or_default(&path);
    assert_eq!(cfg, Config::default());
    assert!(matches!(warning, Some(ConfigError::Parse { .. })));
    Ok(())
}

#[test]
fn config_invalid_values_fall_back_with_typed_error() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new("invalid")?;
    let bad_kelvin = dir.path("kelvin.toml");
    fs::write(
        &bad_kelvin,
        "schema_version = 1\nenabled = true\n[custom_tone]\nkelvin = 9000\nbrightness = 0.8\n[schedule]\ntransition_minutes = 45\n[[schedule.entries]]\nhour = 7\nminute = 0\npreset = \"day\"\n",
    )?;
    assert!(matches!(
        config::load(&bad_kelvin),
        Err(ConfigError::InvalidTone { .. })
    ));
    let (cfg, warn) = config::load_or_default(&bad_kelvin);
    assert_eq!(cfg, Config::default());
    assert!(matches!(warn, Some(ConfigError::InvalidTone { .. })));

    let bad_brightness = dir.path("brightness.toml");
    fs::write(
        &bad_brightness,
        "schema_version = 1\nenabled = true\n[custom_tone]\nkelvin = 3500\nbrightness = 0.05\n[schedule]\ntransition_minutes = 45\n[[schedule.entries]]\nhour = 7\nminute = 0\npreset = \"day\"\n",
    )?;
    assert!(matches!(
        config::load(&bad_brightness),
        Err(ConfigError::InvalidTone { .. })
    ));

    let bad_hour = dir.path("hour.toml");
    fs::write(
        &bad_hour,
        "schema_version = 1\nenabled = true\n[custom_tone]\nkelvin = 3500\nbrightness = 0.65\n[schedule]\ntransition_minutes = 45\n[[schedule.entries]]\nhour = 25\nminute = 0\npreset = \"day\"\n",
    )?;
    assert!(matches!(
        config::load(&bad_hour),
        Err(ConfigError::InvalidSchedule { .. })
    ));

    let dup_time = dir.path("dup.toml");
    fs::write(
        &dup_time,
        "schema_version = 1\nenabled = true\n[custom_tone]\nkelvin = 3500\nbrightness = 0.65\n[schedule]\ntransition_minutes = 45\n[[schedule.entries]]\nhour = 7\nminute = 0\npreset = \"day\"\n[[schedule.entries]]\nhour = 7\nminute = 0\npreset = \"evening\"\n",
    )?;
    assert!(matches!(
        config::load(&dup_time),
        Err(ConfigError::InvalidSchedule { .. })
    ));

    let empty_schedule = dir.path("empty.toml");
    fs::write(
        &empty_schedule,
        "schema_version = 1\nenabled = true\n[custom_tone]\nkelvin = 3500\nbrightness = 0.65\n[schedule]\ntransition_minutes = 45\nentries = []\n",
    )?;
    let (cfg, warn) = config::load_or_default(&empty_schedule);
    assert_eq!(cfg, Config::default());
    assert!(matches!(warn, Some(ConfigError::InvalidSchedule { .. })));
    Ok(())
}
