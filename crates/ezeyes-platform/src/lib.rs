//! Native display and gamma adapters.

mod instance;
pub mod macos;

#[cfg(unix)]
pub use instance::SingleInstance;
pub use instance::{WINDOWS_SINGLE_INSTANCE_NAME, unix_lock_path};

#[cfg(target_os = "linux")]
pub mod wayland;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_gdi;
#[cfg(all(test, target_os = "windows"))]
mod windows_hw_presets;
#[cfg(target_os = "windows")]
mod windows_mem;

#[cfg(target_os = "windows")]
pub use windows::WindowsGamma;
#[cfg(target_os = "windows")]
pub use windows_gdi::{
    FocusEvent, SingleInstance, local_utc_offset_secs, signal_focus_window, unlock_gamma_range,
};
#[cfg(target_os = "windows")]
pub use windows_mem::trim_working_set;

/// Fallback local UTC offset (seconds) for platforms without an OS query yet.
#[cfg(not(target_os = "windows"))]
#[must_use]
pub const fn local_utc_offset_secs() -> i32 {
    0
}

/// Fallback focus-event stub for platforms without IPC wired yet.
#[cfg(not(target_os = "windows"))]
pub struct FocusEvent;

#[cfg(not(target_os = "windows"))]
impl FocusEvent {
    #[must_use]
    pub const fn create() -> Option<Self> {
        None
    }

    #[must_use]
    pub const fn wait(&self) -> bool {
        false
    }
}

/// Fallback focus signal stub for platforms without IPC wired yet.
#[cfg(not(target_os = "windows"))]
#[must_use]
pub const fn signal_focus_window() -> bool {
    false
}

/// Fallback stub for Windows `GdiIccGammaRange` elevation unlock.
///
/// # Errors
///
/// Always returns [`ezeyes_core::Error::Unsupported`] on non-Windows platforms.
#[cfg(not(target_os = "windows"))]
pub const fn unlock_gamma_range() -> Result<(), ezeyes_core::Error> {
    Err(ezeyes_core::Error::Unsupported)
}

/// No-op working-set trim hint on non-Windows platforms.
#[cfg(not(target_os = "windows"))]
pub const fn trim_working_set() {}

/// Resolves `reg.exe` under the Windows system directory, rejecting empty or NUL-containing paths.
///
/// # Errors
/// Returns [`ezeyes_core::Error::Unsupported`] if `system_dir` is empty, blank, or contains `\0`.
pub fn format_reg_exe_path(system_dir: &str) -> Result<String, ezeyes_core::Error> {
    let trimmed = system_dir.trim_end_matches(['\\', '/']);
    if trimmed.trim().is_empty() || trimmed.contains('\0') {
        return Err(ezeyes_core::Error::Unsupported);
    }
    Ok(format!("{trimmed}\\reg.exe"))
}

/// Checks a Win32 child process exit code, treating only `0` as success.
///
/// # Errors
/// Returns [`ezeyes_core::Error::Unsupported`] for any non-zero exit code.
pub const fn check_exit_code(code: u32) -> Result<(), ezeyes_core::Error> {
    if code == 0 {
        Ok(())
    } else {
        Err(ezeyes_core::Error::Unsupported)
    }
}

/// Generates an unpredictable temporary filename using a randomized hash suffix.
#[must_use]
pub fn temp_file_name(prefix: &str, seq: u64) -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::BuildHasher;

    let rand_a = RandomState::new().hash_one(seq);
    let rand_b = RandomState::new().hash_one((std::process::id(), seq));
    format!("{prefix}-{rand_a:016x}{rand_b:016x}")
}

#[cfg(target_os = "linux")]
pub mod x11;
