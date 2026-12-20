//! Deterministic tests for the F009 design system tokens, WCAG contrast, and Iced styles.

use ezeyes::ui::theme::{
    self, BASE_UNIT, DARK, LIGHT, MOTION_FAST_MS, MOTION_NORMAL_MS, RADII, SPACING, TYPE_SCALE,
    Tokens, Variant, effective_motion_ms, iced_theme, palette, preset_chip_style,
    section_card_style, slider_style, toggle_style, tone_swatch_color,
};
use ezeyes_core::{Tone, kelvin_to_rgb};
use iced::Color;
use iced::widget::{button, slider, toggler};

fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.040_45 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(color: Color) -> f32 {
    0.2126 * srgb_to_linear(color.r)
        + 0.7152 * srgb_to_linear(color.g)
        + 0.0722 * srgb_to_linear(color.b)
}

fn contrast_ratio(a: Color, b: Color) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn all_role_colors(tokens: &Tokens) -> [(&'static str, Color); 8] {
    [
        ("surface", tokens.surface),
        ("surface_raised", tokens.surface_raised),
        ("text", tokens.text),
        ("text_muted", tokens.text_muted),
        ("accent", tokens.accent),
        ("accent_warm", tokens.accent_warm),
        ("danger", tokens.danger),
        ("border", tokens.border),
    ]
}

fn is_pure_extreme(color: Color) -> bool {
    let is_black = color.r <= 0.001 && color.g <= 0.001 && color.b <= 0.001;
    let is_white = color.r >= 0.999 && color.g >= 0.999 && color.b >= 0.999;
    is_black || is_white
}

// AC1: Dark and light UI role tokens forbid pure black and pure white.
#[test]
fn theme_forbids_pure_black_and_white() {
    for (variant_name, tokens) in [("dark", &DARK), ("light", &LIGHT)] {
        for (name, color) in all_role_colors(tokens) {
            assert!(
                !is_pure_extreme(color),
                "{variant_name}.{name} must not be pure black or pure white: {color:?}"
            );
        }
    }
}

// AC2: All neutral and accent tokens are warm-biased and low-blue (B <= R).
#[test]
fn theme_colors_are_warm_and_low_blue() {
    for (variant_name, tokens) in [("dark", &DARK), ("light", &LIGHT)] {
        for (name, color) in all_role_colors(tokens) {
            assert!(
                color.b <= color.r,
                "{variant_name}.{name} must keep blue <= red for low-blue warmth: {color:?}"
            );
            assert!(
                color.r >= color.g && color.g >= color.b,
                "{variant_name}.{name} must stay warm-neutral/amber/terracotta (R >= G >= B): {color:?}"
            );
        }
    }
}

// AC3: Body text pairs achieve WCAG 2.1 AA contrast >= 4.5:1.
#[test]
fn theme_body_text_meets_wcag_aa() {
    for (variant_name, tokens) in [("dark", &DARK), ("light", &LIGHT)] {
        let pairs = [
            ("text on surface", tokens.text, tokens.surface),
            ("text on surface_raised", tokens.text, tokens.surface_raised),
            ("text_muted on surface", tokens.text_muted, tokens.surface),
            (
                "text_muted on surface_raised",
                tokens.text_muted,
                tokens.surface_raised,
            ),
            ("danger on surface", tokens.danger, tokens.surface),
            (
                "danger on surface_raised",
                tokens.danger,
                tokens.surface_raised,
            ),
            ("accent on surface", tokens.accent, tokens.surface),
            (
                "accent on surface_raised",
                tokens.accent,
                tokens.surface_raised,
            ),
            ("surface on accent", tokens.surface, tokens.accent),
            ("surface on accent_warm", tokens.surface, tokens.accent_warm),
        ];
        for (label, fg, bg) in pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 4.5,
                "{variant_name} {label} contrast {ratio:.2}:1 is below WCAG AA 4.5:1"
            );
        }
    }
}

// AC4: Non-text UI borders, focus indicators, and controls achieve WCAG 2.1 >= 3.0:1.
#[test]
fn theme_ui_elements_meet_wcag_aa_large() {
    for (variant_name, tokens) in [("dark", &DARK), ("light", &LIGHT)] {
        let pairs = [
            ("border on surface", tokens.border, tokens.surface),
            (
                "border on surface_raised",
                tokens.border,
                tokens.surface_raised,
            ),
            ("accent_warm on surface", tokens.accent_warm, tokens.surface),
            (
                "accent_warm on surface_raised",
                tokens.accent_warm,
                tokens.surface_raised,
            ),
        ];
        for (label, fg, bg) in pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 3.0,
                "{variant_name} {label} contrast {ratio:.2}:1 is below WCAG UI 3.0:1"
            );
        }
    }
}

// AC5: Built-in preset tone swatches match the core CIE 1931 / Redshift LUT.
#[test]
fn theme_tone_swatches_match_core_lut() {
    let presets = [
        Tone::DAY,
        Tone::SOFT,
        Tone::EVENING,
        Tone::NIGHT,
        Tone::LATE_NIGHT,
    ];
    for tone in presets {
        let swatch = tone_swatch_color(tone);
        let expected = kelvin_to_rgb(tone.kelvin());
        for (idx, (got, exp)) in [swatch.r, swatch.g, swatch.b]
            .into_iter()
            .zip(expected)
            .enumerate()
        {
            assert!(
                (0.0..=1.0).contains(&got),
                "channel {idx} out of [0, 1] for {}K: {got}",
                tone.kelvin()
            );
            assert!(
                (got - exp).abs() <= 1e-3,
                "swatch mismatch for {}K channel {idx}: got {got}, expected {exp}",
                tone.kelvin()
            );
        }
    }
    let day = tone_swatch_color(Tone::DAY);
    assert!((day.r - 1.0).abs() <= f32::EPSILON);
    assert!((day.g - 1.0).abs() <= f32::EPSILON);
    assert!((day.b - 1.0).abs() <= f32::EPSILON);
}

// AC6: Typography, 4px spacing scale, and radii remain valid at 1.0x and 1.5x scaling.
#[test]
fn theme_scales_are_consistent_at_1x_and_1_5x() {
    assert!((BASE_UNIT - 4.0).abs() <= f32::EPSILON);
    let mut prev_space = 0.0_f32;
    for step in SPACING {
        assert!(step > prev_space, "spacing must strictly ascend: {step}");
        let rem = step % BASE_UNIT;
        assert!(
            rem.abs() <= f32::EPSILON,
            "spacing {step} not multiple of 4px"
        );
        prev_space = step;
    }

    let mut prev_radius = -1.0_f32;
    for radius in RADII {
        assert!(radius >= 0.0 && radius > prev_radius, "radii must ascend");
        prev_radius = radius;
    }

    const { assert!(TYPE_SCALE.body >= 12.0, "base body text must be >= 12px") };
    for scale in [1.0_f32, 1.5_f32] {
        let caption = TYPE_SCALE.caption * scale;
        let body = TYPE_SCALE.body * scale;
        let label = TYPE_SCALE.label * scale;
        let heading = TYPE_SCALE.heading * scale;
        assert!(caption < body && body <= label && label < heading);
    }
}

// AC7: Short motion transitions respect reduced-motion preference.
#[test]
fn theme_motion_respects_reduced_motion() {
    const { assert!(MOTION_FAST_MS > 0 && MOTION_FAST_MS <= 180) };
    const { assert!(MOTION_NORMAL_MS >= MOTION_FAST_MS && MOTION_NORMAL_MS <= 300) };
    assert_eq!(effective_motion_ms(MOTION_FAST_MS, false), MOTION_FAST_MS);
    assert_eq!(
        effective_motion_ms(MOTION_NORMAL_MS, false),
        MOTION_NORMAL_MS
    );
    assert_eq!(effective_motion_ms(MOTION_FAST_MS, true), 0);
    assert_eq!(effective_motion_ms(MOTION_NORMAL_MS, true), 0);
}

// AC8: iced::Theme palettes match const role tokens exactly.
#[test]
fn theme_iced_palette_matches_tokens() {
    for (variant, tokens) in [(Variant::Dark, &DARK), (Variant::Light, &LIGHT)] {
        let pal = palette(variant);
        assert_eq!(pal.background, tokens.surface);
        assert_eq!(pal.text, tokens.text);
        assert_eq!(pal.primary, tokens.accent);
        assert_eq!(pal.success, tokens.accent);
        assert_eq!(pal.warning, tokens.accent_warm);
        assert_eq!(pal.danger, tokens.danger);

        let built = iced_theme(variant);
        assert_eq!(built.palette(), pal);
    }
    assert_eq!(Variant::default(), Variant::Dark);
    assert_eq!(theme::tokens(Variant::Dark), DARK);
    assert_eq!(theme::tokens(Variant::Light), LIGHT);
}

// AC9: Component style helpers use theme tokens and distinguish states by border/luminance (CVD-safe).
#[test]
fn theme_component_styles_use_tokens_and_luminance() {
    for variant in [Variant::Dark, Variant::Light] {
        let tok = theme::tokens(variant);
        let idle = preset_chip_style(variant, false, button::Status::Active);
        let selected = preset_chip_style(variant, true, button::Status::Active);
        let hovered = preset_chip_style(variant, false, button::Status::Hovered);
        let disabled = preset_chip_style(variant, false, button::Status::Disabled);

        assert!(
            selected.border.width > idle.border.width,
            "selected preset chip must use thicker border (CVD non-color cue)"
        );
        assert!(
            (relative_luminance(selected.text_color) - relative_luminance(idle.text_color)).abs()
                > 0.1,
            "selected chip must differ meaningfully in luminance as well as color"
        );
        assert_eq!(hovered.border.color, tok.text_muted);
        assert!(hovered.border.width < selected.border.width);
        assert!(contrast_ratio(disabled.text_color, tok.surface_raised) >= 3.0);

        let card = section_card_style(variant);
        assert_eq!(card.border.color, tok.border);
        assert_eq!(card.text_color, Some(tok.text));

        let sl_active = slider_style(variant, slider::Status::Active);
        let sl_drag = slider_style(variant, slider::Status::Dragged);
        assert_ne!(sl_active.handle.background, sl_drag.handle.background);

        let tg_off = toggle_style(variant, toggler::Status::Active { is_toggled: false });
        let tg_on = toggle_style(variant, toggler::Status::Active { is_toggled: true });
        assert_ne!(tg_off.background, tg_on.background);
        assert!(tg_on.background_border_width >= tg_off.background_border_width);
    }
}
