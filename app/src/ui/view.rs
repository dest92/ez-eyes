//! Declarative Iced presentation for the settings window using `ui::theme` tokens.

use crate::ui::theme::{self, Variant};
use crate::ui::{Msg, State, view_model};
use ezeyes_core::Preset;
use iced::widget::{button, column, container, row, slider, text, toggler};
use iced::{Alignment, Element, Length, Size};

/// Fixed compact settings window size in logical pixels.
pub const WINDOW_SIZE: Size = Size::new(400.0, 320.0);

/// Renders the compact settings window from the pure UI [`State`].
pub fn settings_view(state: &State) -> Element<'_, Msg> {
    let variant = Variant::default();
    let tokens = theme::tokens(variant);
    let vm = view_model(state);

    let confirmed_text = match (vm.confirmed_kelvin, vm.confirmed_brightness_pct) {
        (Some(k), Some(b)) => format!("Applied: {k} K · {b}%"),
        _ => "Applied: original display".to_string(),
    };

    let status_line = text(format!("Status: {}  |  {confirmed_text}", vm.status))
        .size(theme::TYPE_SCALE.caption)
        .color(tokens.text_muted);

    let header = column![
        text("ezeyes")
            .size(theme::TYPE_SCALE.heading)
            .color(tokens.text),
        status_line,
    ]
    .spacing(theme::SPACE_XS);

    let toggle = row![
        toggler(vm.enabled)
            .label(if vm.enabled {
                "Filter on"
            } else {
                "Filter paused"
            })
            .on_toggle(Msg::SetEnabled)
            .style(move |_theme, status| theme::toggle_style(variant, status)),
        text(format!("Preset: {}", vm.selected_label))
            .size(theme::TYPE_SCALE.caption)
            .color(tokens.text_muted),
    ]
    .spacing(theme::SPACE_LG)
    .align_y(Alignment::Center);

    let presets = container(
        row![
            preset_btn(variant, "Day", Preset::Day, vm.selected_label == "Day"),
            preset_btn(
                variant,
                "Evening",
                Preset::Evening,
                vm.selected_label == "Evening"
            ),
            preset_btn(
                variant,
                "Night",
                Preset::Night,
                vm.selected_label == "Night"
            ),
            preset_btn(
                variant,
                "Late night",
                Preset::LateNight,
                vm.selected_label == "Late night"
            ),
        ]
        .spacing(theme::SPACE_SM),
    )
    .padding(theme::SPACE_SM)
    .style(move |_theme| theme::section_card_style(variant));

    let sliders = container(
        column![
            kelvin_slider(variant, vm.draft_kelvin),
            brightness_slider(variant, vm.draft_brightness_pct),
        ]
        .spacing(theme::SPACE_MD),
    )
    .padding(theme::SPACE_MD)
    .style(move |_theme| theme::section_card_style(variant));

    let mut content = column![header, toggle, presets, sliders]
        .spacing(theme::SPACE_MD)
        .padding(theme::SPACE_LG)
        .width(Length::Fill);

    if let Some(err) = vm.error {
        content = content.push(
            text(format!("Error: {err}"))
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.danger),
        );
    }

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn kelvin_slider(variant: Variant, kelvin: u16) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    column![
        row![
            text("Warmth")
                .size(theme::TYPE_SCALE.body)
                .color(tokens.text)
                .width(Length::Fill),
            text(format!("{kelvin} K"))
                .size(theme::TYPE_SCALE.label)
                .color(tokens.text),
        ]
        .align_y(Alignment::Center),
        slider(1000..=6500, kelvin, Msg::KelvinChanged)
            .step(50_u16)
            .on_release(Msg::SliderReleased)
            .style(move |_theme, status| theme::slider_style(variant, status)),
    ]
    .spacing(theme::SPACE_XS)
    .into()
}

fn brightness_slider(variant: Variant, pct: u8) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    column![
        row![
            text("Brightness")
                .size(theme::TYPE_SCALE.body)
                .color(tokens.text)
                .width(Length::Fill),
            text(format!("{pct}%"))
                .size(theme::TYPE_SCALE.label)
                .color(tokens.text),
        ]
        .align_y(Alignment::Center),
        slider(15..=100, pct, |v| {
            Msg::BrightnessChanged(f32::from(v) / 100.0)
        })
        .step(1_u8)
        .on_release(Msg::SliderReleased)
        .style(move |_theme, status| theme::slider_style(variant, status)),
    ]
    .spacing(theme::SPACE_XS)
    .into()
}

fn preset_btn(
    variant: Variant,
    label: &'static str,
    preset: Preset,
    selected: bool,
) -> Element<'static, Msg> {
    button(text(label).size(theme::TYPE_SCALE.caption))
        .padding([theme::SPACE_SM, theme::SPACE_MD])
        .style(move |_theme, status| theme::preset_chip_style(variant, selected, status))
        .on_press(Msg::SelectPreset(preset))
        .into()
}
