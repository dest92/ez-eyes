//! Native display and gamma adapters.

pub mod macos;

#[cfg(target_os = "linux")]
pub mod wayland;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_gdi;

#[cfg(target_os = "windows")]
pub use windows::WindowsGamma;
#[cfg(target_os = "windows")]
pub use windows_gdi::{FocusEvent, local_utc_offset_secs, signal_focus_window};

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

#[cfg(target_os = "linux")]
pub mod x11;
