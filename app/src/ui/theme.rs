//! Warm, low-blue design tokens, custom `iced::Theme` palettes, and component styles.

use ezeyes_core::{Tone, kelvin_to_rgb};
use iced::theme::{Custom, Palette};
use iced::widget::{button, container, slider, toggler};
use iced::{Background, Border, Color, Font, Shadow, Theme, color};

/// Embedded OFL display-serif subset (Cormorant Garamond Regular, Latin + digits + punctuation).
pub const DISPLAY_FONT_BYTES: &[u8] =
    include_bytes!("../../../assets/cormorant-garamond-subset.ttf");

/// Display serif font for the large Kelvin numeral.
pub const DISPLAY_FONT: Font = Font::with_name("Cormorant Garamond");

/// Large numeral size in logical pixels at `1.0x`.
pub const NUMERAL_SIZE: f32 = 46.0;

/// Theme polarity. Dark-first minimizes glare when opened at night.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Dark,
    Light,
}

/// Core semantic color tokens shared by both dark and light variants.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub surface: Color,
    pub surface_raised: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_warm: Color,
    pub danger: Color,
    pub border: Color,
}

/// Dark-first warm charcoal palette (low-blue, no pure black/white).
pub const DARK: Tokens = Tokens {
    surface: color!(0x001E_1A16),
    surface_raised: color!(0x002A_241E),
    text: color!(0x00E8_DDD0),
    text_muted: color!(0x00B5_A492),
    accent: color!(0x00D9_9A4E),
    accent_warm: color!(0x00E5_A95C),
    danger: color!(0x00DF_7A6A),
    border: color!(0x007D_6E5E),
};

/// Light warm-paper palette (low-blue, no pure black/white).
pub const LIGHT: Tokens = Tokens {
    surface: color!(0x00F4_ECE1),
    surface_raised: color!(0x00EA_E0D2),
    text: color!(0x0028_2018),
    text_muted: color!(0x0063_5446),
    accent: color!(0x008C_5013),
    accent_warm: color!(0x0078_430E),
    danger: color!(0x00A1_352A),
    border: color!(0x008A_7967),
};

/// Base spatial unit in logical pixels.
pub const BASE_UNIT: f32 = 4.0;
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;

/// Ascending spacing scale, all multiples of [`BASE_UNIT`].
pub const SPACING: [f32; 5] = [SPACE_XS, SPACE_SM, SPACE_MD, SPACE_LG, SPACE_XL];

pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 8.0;
pub const RADIUS_LG: f32 = 12.0;
pub const RADIUS_PILL: f32 = 999.0;

/// Ascending corner radius scale.
pub const RADII: [f32; 4] = [RADIUS_SM, RADIUS_MD, RADIUS_LG, RADIUS_PILL];

/// System-font typography scale in logical pixels at `1.0x`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeScale {
    pub caption: f32,
    pub body: f32,
    pub label: f32,
    pub heading: f32,
}

pub const TYPE_SCALE: TypeScale = TypeScale {
    caption: 12.0,
    body: 14.0,
    label: 14.0,
    heading: 18.0,
};

/// Short eased transition durations in milliseconds.
pub const MOTION_FAST_MS: u16 = 120;
pub const MOTION_NORMAL_MS: u16 = 200;

/// Returns `0` when the user prefers reduced motion, otherwise `base_ms`.
#[must_use]
pub const fn effective_motion_ms(base_ms: u16, reduced_motion: bool) -> u16 {
    if reduced_motion { 0 } else { base_ms }
}

/// Returns the semantic token set for `variant`.
#[must_use]
pub const fn tokens(variant: Variant) -> Tokens {
    match variant {
        Variant::Dark => DARK,
        Variant::Light => LIGHT,
    }
}

/// Builds an [`iced::theme::Palette`] from the semantic tokens for `variant`.
#[must_use]
pub const fn palette(variant: Variant) -> Palette {
    let t = tokens(variant);
    Palette {
        background: t.surface,
        text: t.text,
        primary: t.accent,
        success: t.accent,
        warning: t.accent_warm,
        danger: t.danger,
    }
}

/// Builds the custom [`iced::Theme`] for `variant`.
#[must_use]
pub fn iced_theme(variant: Variant) -> Theme {
    let name = match variant {
        Variant::Dark => "ezeyes dark",
        Variant::Light => "ezeyes light",
    };
    Theme::Custom(std::sync::Arc::new(Custom::new(
        name.to_owned(),
        palette(variant),
    )))
}

/// Preview swatch color derived from the core CIE 1931 / Redshift Kelvin LUT.
#[must_use]
pub fn tone_swatch_color(tone: Tone) -> Color {
    let [r, g, b] = kelvin_to_rgb(tone.kelvin());
    Color::from_rgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
}

/// Style helper for a flat section card container.
#[must_use]
pub fn section_card_style(variant: Variant) -> container::Style {
    let t = tokens(variant);
    container::Style {
        text_color: Some(t.text),
        background: Some(Background::Color(t.surface_raised)),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: RADIUS_LG.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Style helper for preset chips. Selected state changes both border weight
/// and luminance so status never relies on color alone (CVD-safe).
#[must_use]
pub fn preset_chip_style(
    variant: Variant,
    selected: bool,
    status: button::Status,
) -> button::Style {
    let t = tokens(variant);
    let (bg, fg, border_color, border_width) = if selected {
        match status {
            button::Status::Hovered | button::Status::Pressed => {
                (t.accent_warm, t.surface, t.text, 2.0)
            }
            button::Status::Disabled => (t.surface_raised, t.text_muted, t.border, 2.0),
            button::Status::Active => (t.accent, t.surface, t.accent_warm, 2.0),
        }
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => {
                (t.surface_raised, t.text, t.text_muted, 1.0)
            }
            button::Status::Disabled => (t.surface, t.text_muted, t.border, 1.0),
            button::Status::Active => (t.surface_raised, t.text, t.border, 1.0),
        }
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: border_color,
            width: border_width,
            radius: RADIUS_MD.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Style helper for Kelvin and brightness sliders.
#[must_use]
pub fn slider_style(variant: Variant, status: slider::Status) -> slider::Style {
    let t = tokens(variant);
    let (handle_bg, handle_border) = match status {
        slider::Status::Active => (t.surface, t.accent),
        slider::Status::Hovered => (t.accent_warm, t.text),
        slider::Status::Dragged => (t.accent, t.text),
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (Background::Color(t.accent), Background::Color(t.border)),
            width: 4.0,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: RADIUS_PILL.into(),
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 7.0 },
            background: Background::Color(handle_bg),
            border_width: 2.0,
            border_color: handle_border,
        },
    }
}

/// Style helper for the global enable/pause toggle.
#[must_use]
pub fn toggle_style(variant: Variant, status: toggler::Status) -> toggler::Style {
    let t = tokens(variant);
    let (bg, border_color, border_width, fg) = match status {
        toggler::Status::Active { is_toggled: true } => (t.accent, t.accent_warm, 2.0, t.surface),
        toggler::Status::Hovered { is_toggled: true } => (t.accent_warm, t.text, 2.0, t.surface),
        toggler::Status::Active { is_toggled: false }
        | toggler::Status::Disabled { is_toggled: false } => {
            (t.surface, t.border, 1.0, t.text_muted)
        }
        toggler::Status::Hovered { is_toggled: false } => {
            (t.surface_raised, t.accent_warm, 2.0, t.text)
        }
        toggler::Status::Disabled { is_toggled: true } => {
            (t.surface_raised, t.border, 1.0, t.text_muted)
        }
    };
    toggler::Style {
        background: Background::Color(bg),
        background_border_width: border_width,
        background_border_color: border_color,
        foreground: Background::Color(fg),
        foreground_border_width: 1.0,
        foreground_border_color: border_color,
        text_color: Some(t.text),
        border_radius: Some(RADIUS_PILL.into()),
        padding_ratio: 0.15,
    }
}
