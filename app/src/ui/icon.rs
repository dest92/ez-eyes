//! Procedural geometric app icon matching `docs/design-system.md` §9.
//! Zero embedded image files to keep the release binary small.

/// Square icon dimension in pixels (crisp at 16, 20, 24, and 32 px).
pub const ICON_SIZE: u32 = 32;

const AMBER: [u8; 4] = [0xD9, 0x9A, 0x4E, 0xFF]; // theme::DARK.accent
const CHARCOAL: [u8; 4] = [0x1E, 0x1A, 0x16, 0xFF]; // theme::DARK.surface
const TAUPE: [u8; 4] = [0xB5, 0xA4, 0x92, 0xFF]; // theme::DARK.text_muted
const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

/// Generates an RGBA buffer of [`ICON_SIZE`] x [`ICON_SIZE`] pixels.
/// - `paused = false`: solid warm amber circle with charcoal contrast ring & horizon cut.
/// - `paused = true`: hollow muted-taupe ring with a 45° diagonal slash (shape-distinct).
#[must_use]
pub fn app_icon_rgba(paused: bool) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((ICON_SIZE * ICON_SIZE * 4) as usize);
    let center = 15.5_f32;
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            #[expect(clippy::cast_precision_loss, reason = "ICON_SIZE is 32, exact in f32")]
            let (dx, dy) = (x as f32 - center, y as f32 - center);
            let dist = dx.hypot(dy);
            let pixel = if paused {
                paused_pixel(dx, dy, dist)
            } else {
                active_pixel(dy, dist)
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    rgba
}

fn active_pixel(dy: f32, dist: f32) -> [u8; 4] {
    if dist > 13.0 {
        TRANSPARENT
    } else if dist > 11.2 || (dy > 3.2 && dy < 5.0 && dist < 10.5) {
        CHARCOAL
    } else {
        AMBER
    }
}

fn paused_pixel(dx: f32, dy: f32, dist: f32) -> [u8; 4] {
    let on_ring = (8.2..=12.4).contains(&dist);
    let on_slash = (dx + dy).abs() <= 1.8 && dist <= 12.2;
    if on_ring || on_slash {
        TAUPE
    } else if (6.8..=13.6).contains(&dist) {
        CHARCOAL
    } else {
        TRANSPARENT
    }
}
