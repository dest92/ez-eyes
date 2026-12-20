//! Security finding SEC-003: unbounded `fs::read_to_string` in `config::load`.
//! Verifies oversized configs (> MAX_CONFIG_BYTES) are rejected and fall back to defaults.

use ezeyes::config::{self, Config, ConfigError, MAX_CONFIG_BYTES};
use ezeyes::messages::from_config_error;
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
fn q0029_sec_config_rejects_oversized() {
    let dir = TempDir::new("ezeyes-q0029");
    let path = dir.0.join("config.toml");
    let payload = "a".repeat(MAX_CONFIG_BYTES + 1);
    fs::write(&path, payload).unwrap_or_else(|e| panic!("write oversized config: {e}"));

    let err = config::load(&path);
    assert!(
        matches!(err, Err(ConfigError::TooLarge { .. })),
        "expected TooLarge error, got {err:?}"
    );

    let (loaded, warn) = config::load_or_default(&path);
    assert_eq!(loaded, Config::default());
    let Some(warn) = warn else {
        panic!("expected warning error from load_or_default");
    };
    assert!(!from_config_error(&warn).text().trim().is_empty());
}
