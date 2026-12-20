//! Embedded app and tray icons generated from `assets/icon.svg` and
//! `assets/icon-paused.svg` by `scripts/gen_icon.py`.

/// Square icon dimension in pixels (32x32, crisp for window & tray).
pub const ICON_SIZE: u32 = 32;

const ACTIVE_RGBA: &[u8] = include_bytes!("../../../assets/icon-32.rgba");
const PAUSED_RGBA: &[u8] = include_bytes!("../../../assets/icon-paused-32.rgba");

/// Returns the embedded RGBA buffer of [`ICON_SIZE`] x [`ICON_SIZE`] pixels.
/// - `paused = false`: warm amber setting sun inside a soft eye.
/// - `paused = true`: muted taupe hollow outline with a 45° diagonal slash.
#[must_use]
pub fn app_icon_rgba(paused: bool) -> Vec<u8> {
    if paused {
        PAUSED_RGBA.to_vec()
    } else {
        ACTIVE_RGBA.to_vec()
    }
}
