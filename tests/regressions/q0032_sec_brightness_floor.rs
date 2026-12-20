//! Security invariant: a corrupted config must never bypass the minimum brightness floor
//! and black out the display.

use ezeyes::config::{self, Config, ConfigError};
use ezeyes_core::{MIN_BRIGHTNESS, Tone, ToneError};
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
fn q0032_sec_brightness_floor() {
    for bad in [0.0_f32, 0.05, 0.149, -0.5, f32::NAN, f32::INFINITY] {
        assert_eq!(Tone::new(3500, bad), Err(ToneError::BrightnessOutOfRange));
    }
    let min_ok = Tone::new(1000, MIN_BRIGHTNESS);
    assert!(min_ok.is_ok());

    let dir = TempDir::new("ezeyes-q0032");
    let path = dir.0.join("config.toml");
    let dark_cfg = r#"
schema_version = 1
enabled = true

[custom_tone]
kelvin = 3500
brightness = 0.01

[schedule]
transition_minutes = 45

[[schedule.entries]]
hour = 7
minute = 0
preset = "day"
"#;
    fs::write(&path, dark_cfg).unwrap_or_else(|e| panic!("write dark config: {e}"));
    let (loaded, warn) = config::load_or_default(&path);
    assert_eq!(loaded, Config::default());
    assert!(matches!(warn, Some(ConfigError::InvalidTone { .. })));
    assert!(loaded.custom_tone.brightness() >= MIN_BRIGHTNESS);
}
