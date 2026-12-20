//! Deterministic evals for app/tray icon assets and embedded RGBA buffers (F010).

use ezeyes::ui::icon::{ICON_SIZE, app_icon_rgba};

const EXPECTED_SIZES: [u32; 7] = [16, 20, 24, 32, 48, 64, 256];
const ICO_BYTES: &[u8] = include_bytes!("../../assets/icon.ico");
const ACTIVE_32_RGBA: &[u8] = include_bytes!("../../assets/icon-32.rgba");
const PAUSED_32_RGBA: &[u8] = include_bytes!("../../assets/icon-paused-32.rgba");
const PNG_SIG: &[u8] = b"\x89PNG\r\n\x1a\n";

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    let arr: [u8; 2] = slice.try_into().ok()?;
    Some(u16::from_le_bytes(arr))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    let arr: [u8; 4] = slice.try_into().ok()?;
    Some(u32::from_le_bytes(arr))
}

fn read_u32_be(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    let arr: [u8; 4] = slice.try_into().ok()?;
    Some(u32::from_be_bytes(arr))
}

fn png_dimensions(png: &[u8]) -> Option<(u32, u32)> {
    if png.get(0..8)? != PNG_SIG || png.get(12..16)? != b"IHDR" {
        return None;
    }
    let width = read_u32_be(png, 16)?;
    let height = read_u32_be(png, 20)?;
    Some((width, height))
}

#[test]
fn embedded_rgba_sizes_and_distinct_states() {
    assert_eq!(ICON_SIZE, 32);
    let expected_len = (ICON_SIZE * ICON_SIZE * 4) as usize;

    let active = app_icon_rgba(false);
    let paused = app_icon_rgba(true);

    assert_eq!(active.len(), expected_len);
    assert_eq!(paused.len(), expected_len);
    assert_ne!(active, paused, "active and paused icons must differ");
    assert_eq!(
        active.as_slice(),
        ACTIVE_32_RGBA,
        "runtime active icon must match committed assets/icon-32.rgba"
    );
    assert_eq!(
        paused.as_slice(),
        PAUSED_32_RGBA,
        "runtime paused icon must match committed assets/icon-paused-32.rgba"
    );

    let has_amber = |rgba: &[u8]| {
        rgba.as_chunks::<4>()
            .0
            .iter()
            .any(|&[r, g, _, a]| a > 128 && r > 200 && g > 140)
    };
    assert!(
        has_amber(&active),
        "active icon should contain warm amber sun pixels"
    );
    assert!(
        !has_amber(&paused),
        "paused icon must have zero amber fill pixels"
    );
}

#[test]
fn ico_contains_expected_sizes() {
    assert_eq!(read_u16_le(ICO_BYTES, 0), Some(0), "ICO reserved must be 0");
    assert_eq!(
        read_u16_le(ICO_BYTES, 2),
        Some(1),
        "ICO type must be 1 (icon)"
    );
    let count = read_u16_le(ICO_BYTES, 4).unwrap_or(0);
    assert_eq!(usize::from(count), EXPECTED_SIZES.len());

    let mut found_sizes = Vec::new();
    for i in 0..usize::from(count) {
        let entry_offset = 6 + i * 16;
        let width_byte = ICO_BYTES.get(entry_offset).copied().unwrap_or(0);
        let height_byte = ICO_BYTES.get(entry_offset + 1).copied().unwrap_or(0);
        let declared_w = if width_byte == 0 {
            256
        } else {
            u32::from(width_byte)
        };
        let declared_h = if height_byte == 0 {
            256
        } else {
            u32::from(height_byte)
        };
        assert_eq!(declared_w, declared_h, "ICO entry {i} must be square");

        let byte_size = read_u32_le(ICO_BYTES, entry_offset + 8).unwrap_or(0) as usize;
        let data_offset = read_u32_le(ICO_BYTES, entry_offset + 12).unwrap_or(0) as usize;
        let payload = ICO_BYTES
            .get(data_offset..data_offset + byte_size)
            .unwrap_or(&[]);

        assert_eq!(
            png_dimensions(payload),
            Some((declared_w, declared_h)),
            "ICO entry {declared_w}px payload PNG IHDR must match declared dimensions"
        );
        found_sizes.push(declared_w);
    }

    assert_eq!(found_sizes.as_slice(), EXPECTED_SIZES.as_slice());
}

#[test]
fn standalone_pngs_match_expected_dimensions() {
    let pngs: [(u32, &[u8]); 7] = [
        (16, include_bytes!("../../assets/icon-16.png")),
        (20, include_bytes!("../../assets/icon-20.png")),
        (24, include_bytes!("../../assets/icon-24.png")),
        (32, include_bytes!("../../assets/icon-32.png")),
        (48, include_bytes!("../../assets/icon-48.png")),
        (64, include_bytes!("../../assets/icon-64.png")),
        (256, include_bytes!("../../assets/icon-256.png")),
    ];
    for (size, bytes) in pngs {
        assert_eq!(
            png_dimensions(bytes),
            Some((size, size)),
            "assets/icon-{size}.png must decode to {size}x{size}"
        );
    }
    let paused_32 = include_bytes!("../../assets/icon-paused-32.png");
    assert_eq!(png_dimensions(paused_32), Some((32, 32)));
}
