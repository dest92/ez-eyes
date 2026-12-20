//! Security finding SEC-008: `config::save` wrote to predictable `config.toml.tmp`.
//! Verifies an existing file at `config.toml.tmp` is never overwritten or truncated.

use ezeyes::config::{self, Config};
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
fn q0030_sec_config_save_no_predictable_tmp() {
    let dir = TempDir::new("ezeyes-q0030");
    let path = dir.0.join("config.toml");
    let predictable_tmp = dir.0.join("config.toml.tmp");
    let canary = "do-not-touch-canary";
    fs::write(&predictable_tmp, canary).unwrap_or_else(|e| panic!("write canary: {e}"));

    let cfg = Config::default();
    config::save(&path, &cfg).unwrap_or_else(|e| panic!("save config: {e}"));

    let after = fs::read_to_string(&predictable_tmp).unwrap_or_else(|e| panic!("read canary: {e}"));
    assert_eq!(after, canary, "predictable temp file must not be touched");
    assert_eq!(config::load(&path).ok(), Some(cfg));
}
