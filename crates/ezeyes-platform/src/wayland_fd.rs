//! Unpredictable, private temporary file descriptor helper for Wayland gamma uploads.

use std::fs::{File, OpenOptions, remove_file};
use std::io::{ErrorKind, Seek, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use ezeyes_core::Error;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn wayland_temp_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map_or_else(std::env::temp_dir, PathBuf::from)
}

pub(crate) fn write_temp_fd(bytes: &[u8]) -> Result<File, Error> {
    const MAX_ATTEMPTS: usize = 16;
    let dir = wayland_temp_dir();
    let mut file = None;
    for _ in 0..MAX_ATTEMPTS {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(crate::temp_file_name("ezeyes-gamma", seq));
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
        {
            Ok(opened) => {
                let _ = remove_file(&path);
                file = Some(opened);
                break;
            }
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(Error::Unsupported),
        }
    }
    let mut file = file.ok_or(Error::Unsupported)?;
    file.write_all(bytes).map_err(|_| Error::Unsupported)?;
    file.rewind().map_err(|_| Error::Unsupported)?;
    Ok(file)
}
