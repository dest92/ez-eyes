//! Five unboxed preset items resting cleanly along the Quiet Dusk horizon line.

use crate::ui::Msg;
use crate::ui::theme::{self, Variant};
use ezeyes_core::Preset;
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow};

/// Pure view model for one preset item in the horizon row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresetItem {
    pub preset: Preset,
    pub name: &'static str,
    pub kelvin: u16,
    pub swatch: Color,
    pub active: bool,
}

/// Builds the 5 horizon preset items (`Day`, `Soft`, `Evening`, `Night`, `Late night`).
#[must_use]
pub fn preset_items(active_chip: Option<&str>) -> [PresetItem; 5] {
    [
        item(Preset::Day, "Day", active_chip),
        item(Preset::Soft, "Soft", active_chip),
        item(Preset::Evening, "Evening", active_chip),
        item(Preset::Night, "Night", active_chip),
        item(Preset::LateNight, "Late night", active_chip),
    ]
}

fn item(preset: Preset, name: &'static str, active_chip: Option<&str>) -> PresetItem {
    let tone = preset.tone();
    PresetItem {
        preset,
        name,
        kelvin: tone.kelvin(),
        swatch: theme::tone_swatch_color(tone),
        active: active_chip == Some(name),
    }
}

/// Renders the unboxed horizontal row of 5 preset items along the horizon.
#[must_use]
pub fn view(variant: Variant, active_chip: Option<&str>) -> Element<'static, Msg> {
    let items = preset_items(active_chip);
    let row_items = items
        .into_iter()
        .fold(row![].spacing(theme::SPACE_XS), |r, it| {
            r.push(render_item(variant, it))
        });
    container(row_items)
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .into()
}

fn render_item(variant: Variant, it: PresetItem) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    let label_text = if it.active {
        format!("✓ {}", it.name)
    } else {
        it.name.to_string()
    };
    let label_color = if it.active {
        tokens.accent_warm
    } else {
        tokens.text_muted
    };
    let inner = column![
        row![
            swatch_dot(variant, it.swatch, it.active),
            text(label_text)
                .size(theme::TYPE_SCALE.caption)
                .color(label_color),
        ]
        .spacing(theme::SPACE_XS)
        .align_y(Alignment::Center),
        text(format!("{} K", it.kelvin))
            .size(10.0)
            .color(tokens.text_muted),
    ]
    .spacing(2.0)
    .align_x(Alignment::Center);

    let underline = active_underline(variant, it.active);
    button(
        column![inner, underline]
            .spacing(theme::SPACE_XS)
            .align_x(Alignment::Center),
    )
    .width(Length::FillPortion(1))
    .padding([theme::SPACE_SM, theme::SPACE_XS])
    .style(move |_theme, status| unboxed_style(variant, status))
    .on_press(Msg::SelectPreset(it.preset))
    .into()
}

fn active_underline(variant: Variant, active: bool) -> Element<'static, Msg> {
    let bar_color = if active {
        theme::tokens(variant).accent
    } else {
        Color::TRANSPARENT
    };
    container(text(""))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(2.0))
        .style(move |_theme| container::Style {
            background: Some(Background::Color(bar_color)),
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
            text_color: None,
        })
        .into()
}

fn swatch_dot(variant: Variant, swatch: Color, active: bool) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    container(text(""))
        .width(Length::Fixed(10.0))
        .height(Length::Fixed(10.0))
        .style(move |_theme| container::Style {
            background: Some(Background::Color(swatch)),
            border: Border {
                color: Color {
                    a: if active { 0.9 } else { 0.5 },
                    ..tokens.border
                },
                width: 1.0,
                radius: theme::RADIUS_PILL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
            text_color: None,
        })
        .into()
}

fn unboxed_style(variant: Variant, status: button::Status) -> button::Style {
    let tokens = theme::tokens(variant);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => Some(Background::Color(Color {
            a: 0.45,
            ..tokens.surface_raised
        })),
        button::Status::Active | button::Status::Disabled => None,
    };
    button::Style {
        background: bg,
        text_color: tokens.text,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}
