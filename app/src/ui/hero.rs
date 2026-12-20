//! Quiet Dusk horizon sun hero: pure visual/animation math and `iced::widget::canvas`.

use crate::ui::Msg;
use crate::ui::theme::{self, Variant};
use ezeyes_core::{MAX_BRIGHTNESS, MAX_KELVIN, MIN_BRIGHTNESS, MIN_KELVIN, Tone, kelvin_to_rgb};
use iced::widget::canvas::{self, Canvas, Geometry, Path, gradient};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, mouse};

/// Duration of the single orchestrated sun rise/set transition in milliseconds.
pub const ANIM_MS: u32 = 250;

/// Pure visual parameters driving the dusk sky and sun disc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroVisual {
    pub rgb: [f32; 3],
    /// `0.0` (sunk low behind the horizon) to `1.0` (high in the sky).
    pub elevation: f32,
    /// `0.0` (paused/dim) to `1.0` (full bright sun glow). Only the sun glows.
    pub glow: f32,
}

/// Computes the sun's LUT color, horizon elevation, and glow intensity from `tone` and `enabled`.
#[must_use]
pub fn hero_visual(tone: Tone, enabled: bool) -> HeroVisual {
    let rgb = kelvin_to_rgb(tone.kelvin()).map(|c| c.clamp(0.0, 1.0));
    let k_norm = (f32::from(tone.kelvin().saturating_sub(MIN_KELVIN))
        / f32::from(MAX_KELVIN - MIN_KELVIN))
    .clamp(0.0, 1.0);
    let b_norm =
        ((tone.brightness() - MIN_BRIGHTNESS) / (MAX_BRIGHTNESS - MIN_BRIGHTNESS)).clamp(0.0, 1.0);
    let elevation = 0.55_f32.mul_add(k_norm, 0.45 * b_norm).clamp(0.0, 1.0);
    let glow = if enabled {
        0.15_f32.mul_add(1.0, 0.85 * b_norm).clamp(0.0, 1.0)
    } else {
        0.08
    };
    HeroVisual {
        rgb,
        elevation,
        glow,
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
        .height(Length::Fixed(210.0))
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
        let horizon_y = h * 0.78;
        let tokens = theme::tokens(self.variant);
        let sun_color = Color::from_rgb(self.visual.rgb[0], self.visual.rgb[1], self.visual.rgb[2]);

        draw_sky(
            &mut frame,
            w,
            horizon_y,
            tokens.surface,
            sun_color,
            self.visual.glow,
        );
        draw_grain(&mut frame, w, horizon_y);
        draw_sun(&mut frame, w, horizon_y, sun_color, self.visual);
        draw_ground(&mut frame, w, h, horizon_y, tokens.surface, tokens.border);

        vec![frame.into_geometry()]
    }
}

fn draw_sky(
    frame: &mut canvas::Frame,
    w: f32,
    horizon_y: f32,
    surface: Color,
    sun: Color,
    glow: f32,
) {
    let tint = 0.22 * glow;
    let horizon_tint = Color::from_rgb(
        surface.r.mul_add(1.0 - tint, sun.r * tint),
        surface.g.mul_add(1.0 - tint, sun.g * tint),
        surface.b.mul_add(1.0 - tint, sun.b * tint),
    );
    let sky = gradient::Linear::new(Point::new(0.0, 0.0), Point::new(0.0, horizon_y))
        .add_stop(0.0, surface)
        .add_stop(1.0, horizon_tint);
    frame.fill_rectangle(Point::ORIGIN, Size::new(w, horizon_y), sky);
}

fn draw_sun(frame: &mut canvas::Frame, w: f32, horizon_y: f32, sun: Color, vis: HeroVisual) {
    let cx = w * 0.5;
    let radius = 40.0_f32;
    let low_y = horizon_y + radius * 0.22;
    let high_y = horizon_y * 0.42;
    let cy = low_y + (high_y - low_y) * vis.elevation;
    let center = Point::new(cx, cy);

    // Only the sun glows: soft layered radial halo scaled by brightness.
    let layers = 14_u32;
    let max_r = radius * 1.6_f32.mul_add(vis.glow, 1.8);
    for i in (0..layers).rev() {
        #[expect(clippy::cast_precision_loss, reason = "layers is 14")]
        let frac = (i + 1) as f32 / layers as f32;
        let r = radius + (max_r - radius) * frac;
        let alpha = 0.048 * vis.glow * (1.0 - frac).powi(2);
        frame.fill(&Path::circle(center, r), Color { a: alpha, ..sun });
    }

    // Main sun disc + subtle upper sunlit warmth.
    frame.fill(&Path::circle(center, radius), Color { a: 0.92, ..sun });
    frame.fill(
        &Path::circle(Point::new(cx, cy - radius * 0.14), radius * 0.80),
        Color {
            a: 0.25,
            ..Color::from_rgb(1.0, 0.95, 0.86)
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
            .with_color(Color { a: 0.45, ..border }),
    );
}

fn draw_grain(frame: &mut canvas::Frame, w: f32, horizon_y: f32) {
    // Ultra-subtle deterministic static speckles for paper/dusk depth (no drop shadows).
    let mut seed: u32 = 0x9E37_79B9;
    let count = 90_u32;
    let grain = Color::from_rgba(0.91, 0.86, 0.80, 0.032);
    for _ in 0..count {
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
