//! Gradient track sliders for Warmth (1000 K -> 6500 K) and Brightness (dark -> light).

use crate::ui::Msg;
use crate::ui::theme::{self, Variant};
use ezeyes_core::{MAX_KELVIN, MIN_KELVIN, Tone, kelvin_to_rgb};
use iced::widget::canvas::{self, Canvas, Geometry, Path, gradient};
use iced::widget::{column, row, slider, stack, text};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Theme, mouse,
};

/// Warmth gradient stops ordered left (`1000 K` warm) -> right (`6500 K` cool) per F11-01.
#[must_use]
pub fn warmth_stops() -> [Color; 6] {
    let ks = [MIN_KELVIN, 2100, 3200, 4300, 5400, MAX_KELVIN];
    ks.map(|k| {
        let [r, g, b] = kelvin_to_rgb(k);
        Color::from_rgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
    })
}

/// Brightness gradient stops ordered left (dimmed) -> right (full tone hue).
#[must_use]
pub fn brightness_stops(tone: Tone) -> [Color; 2] {
    let [r, g, b] = kelvin_to_rgb(tone.kelvin());
    let dark = Color::from_rgb(
        (r * 0.15).clamp(0.0, 1.0),
        (g * 0.15).clamp(0.0, 1.0),
        (b * 0.15).clamp(0.0, 1.0),
    );
    let bright = Color::from_rgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0));
    [dark, bright]
}

/// Renders the Warmth slider with a cool-to-warm LUT gradient track matching slider direction.
#[must_use]
pub fn warmth_slider(variant: Variant, kelvin: u16) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    let stops = warmth_stops().to_vec();
    let track = Canvas::new(TrackProgram { stops })
        .width(Length::Fill)
        .height(Length::Fixed(18.0));
    let control = slider(1000..=6500, kelvin, Msg::KelvinChanged)
        .step(50_u16)
        .on_release(Msg::SliderReleased)
        .style(move |_theme, status| transparent_rail_style(variant, status));

    column![
        row![
            text("Warmth")
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.text_muted)
                .width(Length::Fill),
            text(format!("{kelvin} K"))
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.text),
        ]
        .align_y(Alignment::Center),
        stack![track, control],
    ]
    .spacing(theme::SPACE_XS)
    .into()
}

/// Renders the Brightness slider with a dark-to-light gradient track tinted by the current tone.
#[must_use]
pub fn brightness_slider(variant: Variant, tone: Tone, pct: u8) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    let stops = brightness_stops(tone).to_vec();
    let track = Canvas::new(TrackProgram { stops })
        .width(Length::Fill)
        .height(Length::Fixed(18.0));
    let control = slider(15..=100, pct, |v| {
        Msg::BrightnessChanged(f32::from(v) / 100.0)
    })
    .step(1_u8)
    .on_release(Msg::SliderReleased)
    .style(move |_theme, status| transparent_rail_style(variant, status));

    column![
        row![
            text("Brightness")
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.text_muted)
                .width(Length::Fill),
            text(format!("{pct}%"))
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.text),
        ]
        .align_y(Alignment::Center),
        stack![track, control],
    ]
    .spacing(theme::SPACE_XS)
    .into()
}

struct TrackProgram {
    stops: Vec<Color>,
}

impl canvas::Program<Msg> for TrackProgram {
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
        let h = 5.0_f32;
        let y = (bounds.height - h) * 0.5;
        let denom = self.stops.len().saturating_sub(1).max(1);
        let mut grad = gradient::Linear::new(Point::new(0.0, y), Point::new(bounds.width, y));
        for (idx, &color) in self.stops.iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "stop count is <= 6")]
            let offset = idx as f32 / denom as f32;
            grad = grad.add_stop(offset, color);
        }
        let path = Path::rounded_rectangle(
            Point::new(0.0, y),
            iced::Size::new(bounds.width, h),
            (theme::RADIUS_PILL).into(),
        );
        frame.fill(&path, grad);
        vec![frame.into_geometry()]
    }
}

fn transparent_rail_style(variant: Variant, status: slider::Status) -> slider::Style {
    let t = theme::tokens(variant);
    let (handle_bg, handle_border) = match status {
        slider::Status::Active => (t.surface, t.text),
        slider::Status::Hovered => (t.surface_raised, t.accent_warm),
        slider::Status::Dragged => (t.accent, t.text),
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(Color::TRANSPARENT),
                Background::Color(Color::TRANSPARENT),
            ),
            width: 5.0,
            border: Border::default(),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 7.0 },
            background: Background::Color(handle_bg),
            border_width: 2.0,
            border_color: handle_border,
        },
    }
}
