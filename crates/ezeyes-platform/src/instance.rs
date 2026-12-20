//! Cross-platform single-instance lock helpers (user/session scoped).

use std::path::{Path, PathBuf};

/// Session-local Windows mutex name used for single-instance enforcement.
pub const WINDOWS_SINGLE_INSTANCE_NAME: &str = "Local\\ezeyes-single-instance";

/// Resolves the Unix single-instance lock file path without using CWD or global sockets.
#[must_use]
pub fn unix_lock_path(
    xdg_runtime_dir: Option<&str>,
    home: Option<&str>,
    fallback_dir: &Path,
) -> PathBuf {
    if let Some(dir) = xdg_runtime_dir.filter(|s| !s.is_empty()) {
        return Path::new(dir).join("ezeyes.lock");
    }
    if let Some(dir) = home.filter(|s| !s.is_empty()) {
        return Path::new(dir)
            .join(".cache")
            .join("ezeyes")
            .join("ezeyes.lock");
    }
    fallback_dir.join("ezeyes.lock")
}

#[cfg(unix)]
mod unix_imp {
    use super::unix_lock_path;
    use ezeyes_core::Error;
    use std::fs::{self, File, OpenOptions, TryLockError};
    use std::os::unix::fs::OpenOptionsExt;

    /// User-scoped advisory file lock guarding single-instance startup on Unix.
    pub struct SingleInstance {
        _file: Option<File>,
        is_single: bool,
    }

    impl SingleInstance {
        /// Attempts to acquire the user-scoped single-instance lock.
        ///
        /// # Errors
        /// Returns [`Error::Unsupported`] if the lock file cannot be opened.
        pub fn acquire() -> Result<Self, Error> {
            let xdg = std::env::var("XDG_RUNTIME_DIR").ok();
            let home = std::env::var("HOME").ok();
            let fallback = std::env::temp_dir();
            let path = unix_lock_path(xdg.as_deref(), home.as_deref(), &fallback);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|_| Error::Unsupported)?;
            }
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .mode(0o600)
                .open(&path)
                .map_err(|_| Error::Unsupported)?;
            match file.try_lock() {
                Ok(()) => Ok(Self {
                    _file: Some(file),
                    is_single: true,
                }),
                Err(TryLockError::WouldBlock) => Ok(Self {
                    _file: None,
                    is_single: false,
                }),
                Err(TryLockError::Error(_)) => Err(Error::Unsupported),
            }
        }

        #[must_use]
        pub const fn is_single(&self) -> bool {
            self.is_single
        }
    }
}

#[cfg(unix)]
pub use unix_imp::SingleInstance;
