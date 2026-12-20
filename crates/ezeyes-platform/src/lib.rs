//! Native display and gamma adapters.

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_gdi;

#[cfg(target_os = "windows")]
pub use windows::WindowsGamma;
