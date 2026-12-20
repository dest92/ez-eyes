//! Isolated Win32 GDI FFI wrapper for per-display gamma ramps.
// Justified: calling Win32 GDI gamma and monitor enumeration APIs requires `unsafe`.
#![allow(unsafe_code)]
#![deny(clippy::undocumented_unsafe_blocks)]

use ezeyes_core::Error;

/// Fixed Win32 GDI gamma ramp layout: 3 channels x 256 `u16` entries (1536 bytes).
pub(crate) const GDI_RAMP_LEN: usize = 256;

/// Raw RGB gamma lookup table in Win32 GDI memory layout.
pub(crate) type RawRamp = [[u16; GDI_RAMP_LEN]; 3];

pub(crate) fn enum_display_names() -> Result<Vec<String>, Error> {
    Err(Error::Unsupported)
}

pub(crate) fn get_gamma_ramp(_device: &str) -> Result<RawRamp, Error> {
    Err(Error::Unsupported)
}

pub(crate) fn set_gamma_ramp(_device: &str, _ramp: &RawRamp) -> Result<(), Error> {
    Err(Error::Unsupported)
}
