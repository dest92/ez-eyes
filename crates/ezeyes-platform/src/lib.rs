//! Native display and gamma adapters.

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_gdi;

#[cfg(target_os = "windows")]
pub use windows::WindowsGamma;
#[cfg(target_os = "windows")]
pub use windows_gdi::local_utc_offset_secs;

/// Fallback local UTC offset (seconds) for platforms without an OS query yet.
#[cfg(not(target_os = "windows"))]
#[must_use]
pub const fn local_utc_offset_secs() -> i32 {
    0
}

#[cfg(target_os = "linux")]
pub mod x11;
