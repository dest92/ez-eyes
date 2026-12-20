//! Declarative Iced presentation for the settings window (no business logic).

use crate::style;
use ezeyes::ui::{Msg, State, view_model};
use ezeyes_core::Preset;
use iced::widget::{button, column, container, row, slider, text, toggler};
use iced::{Alignment, Element, Length};

/// Renders the compact settings window from the pure UI [`State`].
pub fn settings_view(state: &State) -> Element<'_, Msg> {
    let vm = view_model(state);

    let confirmed_text = match (vm.confirmed_kelvin, vm.confirmed_brightness_pct) {
        (Some(k), Some(b)) => format!("Applied: {k} K · {b}%"),
        _ => "Applied: original display".to_string(),
    };

    let status_line =
        text(format!("Status: {}  |  {confirmed_text}", vm.status)).size(style::FONT_BODY);

    let presets = row![
        preset_btn("Day", Preset::Day),
        preset_btn("Evening", Preset::Evening),
        preset_btn("Night", Preset::Night),
        preset_btn("Late night", Preset::LateNight),
    ]
    .spacing(style::SPACE_SM);

    let toggle = row![
        toggler(vm.enabled)
            .label(if vm.enabled {
                "Filter On"
            } else {
                "Filter Off"
            })
            .on_toggle(Msg::SetEnabled),
        text(format!("Preset: {}", vm.selected_label)).size(style::FONT_CAPTION),
    ]
    .spacing(style::SPACE_LG)
    .align_y(Alignment::Center);

    let mut content = column![
        text("ezeyes").size(style::FONT_TITLE),
        status_line,
        toggle,
        presets,
        kelvin_slider(vm.draft_kelvin),
        brightness_slider(vm.draft_brightness_pct),
    ]
    .spacing(style::SPACE_MD)
    .padding(style::PAD_WINDOW)
    .width(Length::Fill);

    if let Some(err) = vm.error {
        content = content.push(text(format!("Error: {err}")).size(style::FONT_CAPTION));
    }

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn kelvin_slider(kelvin: u16) -> Element<'static, Msg> {
    column![
        text(format!("Color temperature: {kelvin} K")).size(style::FONT_BODY),
        slider(1000..=6500, kelvin, Msg::KelvinChanged)
            .step(50_u16)
            .on_release(Msg::SliderReleased),
    ]
    .spacing(style::SPACE_XS)
    .into()
}

fn brightness_slider(pct: u8) -> Element<'static, Msg> {
    column![
        text(format!("Brightness: {pct}%")).size(style::FONT_BODY),
        slider(15..=100, pct, |v| {
            Msg::BrightnessChanged(f32::from(v) / 100.0)
        })
        .step(1_u8)
        .on_release(Msg::SliderReleased),
    ]
    .spacing(style::SPACE_XS)
    .into()
}

fn preset_btn(label: &'static str, preset: Preset) -> Element<'static, Msg> {
    button(text(label).size(style::FONT_CAPTION))
        .on_press(Msg::SelectPreset(preset))
        .into()
}
