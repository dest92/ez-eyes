//! Quiet Dusk horizon sun hero: pure visual/animation math and `iced::widget::canvas`.

use crate::ui::Msg;
use crate::ui::theme::{self, Variant};
use ezeyes_core::{MAX_BRIGHTNESS, MAX_KELVIN, MIN_BRIGHTNESS, MIN_KELVIN, Tone, kelvin_to_rgb};
use iced::widget::canvas::{self, Canvas, Geometry, Path, gradient};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, mouse};

/// Duration of the single orchestrated sun rise/set transition in milliseconds.
pub const ANIM_MS: u32 = 250;

/// Hero canvas height in logical pixels; horizon sits right at the bottom edge.
pub const HERO_HEIGHT: f32 = 184.0;

/// Pure visual parameters driving the dusk sky and sun disc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroVisual {
    pub rgb: [f32; 3],
    /// `0.0` (sunk below the horizon) to `1.0` (high above the horizon).
    pub elevation: f32,
    /// `0.0` (paused/dim) to `1.0` (full bright sun glow). Only the sun glows.
    pub glow: f32,
    /// `0.0` (cool/daylight) to `1.0` (warmest dusk/night), drives sky tint strength.
    pub warmth: f32,
}

/// Maps color temperature directly to sun elevation along the horizon.
/// - `6500 K` (Day) -> `1.00` (fully above horizon)
/// - `5800 K` (Soft) -> `0.87` (slightly lower)
/// - `3500 K` (Evening) -> `0.45` (half set across the horizon line)
/// - `2700 K` (Night) -> `0.31` (mostly set)
/// - `1900 K` (Late night) -> `0.16` (warm sliver above the line)
#[must_use]
pub fn sun_elevation(kelvin: u16) -> f32 {
    let clamped = kelvin.clamp(MIN_KELVIN, MAX_KELVIN);
    (f32::from(clamped - MIN_KELVIN) / f32::from(MAX_KELVIN - MIN_KELVIN)).clamp(0.0, 1.0)
}

/// Computes the sun's LUT color, horizon elevation, glow, and sky warmth from `tone` and `enabled`.
#[must_use]
pub fn hero_visual(tone: Tone, enabled: bool) -> HeroVisual {
    let rgb = kelvin_to_rgb(tone.kelvin()).map(|c| c.clamp(0.0, 1.0));
    let elevation = sun_elevation(tone.kelvin());
    let warmth = (1.0 - elevation).clamp(0.0, 1.0);
    let b_norm =
        ((tone.brightness() - MIN_BRIGHTNESS) / (MAX_BRIGHTNESS - MIN_BRIGHTNESS)).clamp(0.0, 1.0);
    let glow = if enabled {
        0.22_f32.mul_add(1.0, 0.78 * b_norm).clamp(0.0, 1.0)
    } else {
        0.10
    };
    HeroVisual {
        rgb,
        elevation,
        glow,
        warmth,
    }
}

/// Pure eased mired interpolation for the sun rise/set transition.
/// Collapses to instant `to` when `duration_ms == 0` (reduced motion).
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "ANIM_MS and elapsed_ms are small millisecond counts exact in f32"
)]
pub fn anim_tone(from: Tone, to: Tone, elapsed_ms: u32, duration_ms: u32) -> Tone {
    if duration_ms == 0 || elapsed_ms >= duration_ms {
        return to;
    }
    if elapsed_ms == 0 {
        return from;
    }
    let t = (elapsed_ms as f32 / duration_ms as f32).clamp(0.0, 1.0);
    Tone::interpolate(from, to, t)
}

/// Builds the Quiet Dusk horizon canvas element.
#[must_use]
pub fn view<'a>(tone: Tone, enabled: bool, variant: Variant) -> Element<'a, Msg> {
    let visual = hero_visual(tone, enabled);
    Canvas::new(HorizonProgram { visual, variant })
        .width(Length::Fill)
        .height(Length::Fixed(HERO_HEIGHT))
        .into()
}

struct HorizonProgram {
    visual: HeroVisual,
    variant: Variant,
}

impl canvas::Program<Msg> for HorizonProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let horizon_y = (h - 2.0).max(1.0);
        let tokens = theme::tokens(self.variant);
        let sun_color = Color::from_rgb(self.visual.rgb[0], self.visual.rgb[1], self.visual.rgb[2]);

        draw_sky(
            &mut frame,
            w,
            horizon_y,
            tokens.surface,
            sun_color,
            self.visual,
        );
        draw_grain(&mut frame, w, horizon_y);
        draw_sun(&mut frame, w, horizon_y, sun_color, self.visual);
        // Painting ground after sun clips the lower disc and halo cleanly at the horizon line.
        draw_ground(&mut frame, w, h, horizon_y, tokens.surface, tokens.border);

        vec![frame.into_geometry()]
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let k = t.clamp(0.0, 1.0);
    Color::from_rgb(
        a.r.mul_add(1.0 - k, b.r * k),
        a.g.mul_add(1.0 - k, b.g * k),
        a.b.mul_add(1.0 - k, b.b * k),
    )
}

fn draw_sky(
    frame: &mut canvas::Frame,
    w: f32,
    horizon_y: f32,
    surface: Color,
    sun: Color,
    vis: HeroVisual,
) {
    // Deep warm-dark zenith tinted softly toward a real dusk band at the horizon.
    let zenith = mix(surface, Color::from_rgb(0.05, 0.04, 0.035), 0.55);
    let tint_strength = 0.14_f32.mul_add(1.0, 0.28 * vis.warmth) * (0.35 + 0.65 * vis.glow);
    let mid_sky = mix(zenith, sun, tint_strength * 0.30);
    let horizon_band = mix(surface, sun, tint_strength);
    let sky = gradient::Linear::new(Point::new(0.0, 0.0), Point::new(0.0, horizon_y))
        .add_stop(0.0, zenith)
        .add_stop(0.58, mid_sky)
        .add_stop(1.0, horizon_band);
    frame.fill_rectangle(Point::ORIGIN, Size::new(w, horizon_y), sky);
}

fn draw_sun(frame: &mut canvas::Frame, w: f32, horizon_y: f32, sun: Color, vis: HeroVisual) {
    let cx = w * 0.5;
    let radius = 42.0_f32;
    // Day (1.0): full disc above horizon. Evening (0.45): half set. Late night (0.16): warm arc.
    let low_y = horizon_y + radius * 0.96;
    let high_y = horizon_y - radius - 18.0;
    let cy = low_y + (high_y - low_y) * vis.elevation;
    let center = Point::new(cx, cy);

    // 64 ultra-thin cubic-falloff layers avoid 8-bit banding rings in tiny-skia.
    let layers = 64_u32;
    let max_r = radius * 1.5_f32.mul_add(vis.glow, 2.3);
    for i in (0..layers).rev() {
        #[expect(clippy::cast_precision_loss, reason = "layers is 64")]
        let frac = (i + 1) as f32 / layers as f32;
        let r = radius + (max_r - radius) * frac;
        let falloff = (1.0 - frac).powi(3);
        let alpha = 0.0115 * vis.glow * falloff;
        frame.fill(&Path::circle(center, r), Color { a: alpha, ..sun });
    }

    // Crisp sun disc with soft inner luminance shift toward the top edge.
    frame.fill(&Path::circle(center, radius), Color { a: 0.96, ..sun });
    let highlight = mix(sun, Color::from_rgb(1.0, 0.96, 0.89), 0.35);
    frame.fill(
        &Path::circle(Point::new(cx, cy - radius * 0.16), radius * 0.72),
        Color {
            a: 0.22 * vis.glow,
            ..highlight
        },
    );
}

fn draw_ground(
    frame: &mut canvas::Frame,
    w: f32,
    h: f32,
    horizon_y: f32,
    surface: Color,
    border: Color,
) {
    let ground_h = (h - horizon_y).max(0.0);
    frame.fill_rectangle(Point::new(0.0, horizon_y), Size::new(w, ground_h), surface);
    let line = Path::line(Point::new(0.0, horizon_y), Point::new(w, horizon_y));
    frame.stroke(
        &line,
        canvas::Stroke::default()
            .with_width(1.0)
            .with_color(Color { a: 0.55, ..border }),
    );
}

fn draw_grain(frame: &mut canvas::Frame, w: f32, horizon_y: f32) {
    // Ultra-subtle deterministic static speckles for dusk/paper depth.
    let mut seed: u32 = 0x9E37_79B9;
    let grain = Color::from_rgba(0.92, 0.86, 0.78, 0.028);
    for _ in 0..140_u32 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let rx = f32::from((seed >> 16) as u16) / f32::from(u16::MAX);
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let ry = f32::from((seed >> 16) as u16) / f32::from(u16::MAX);
        frame.fill_rectangle(
            Point::new(rx * w, ry * horizon_y),
            Size::new(1.5, 1.5),
            grain,
        );
    }
}
