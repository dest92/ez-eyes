//! Declarative Iced presentation for the settings window using `ui::theme` tokens.

use crate::messages::Notice;
use crate::ui::theme::{self, Variant};
use crate::ui::{Msg, State, view_model};
use ezeyes_core::Preset;
use iced::widget::{button, column, container, row, slider, text, toggler};
use iced::{Alignment, Element, Length, Size};

/// Fixed compact settings window size in logical pixels.
pub const WINDOW_SIZE: Size = Size::new(440.0, 350.0);

/// Renders the compact settings window from the pure UI [`State`].
pub fn settings_view(state: &State) -> Element<'_, Msg> {
    let variant = Variant::default();
    let tokens = theme::tokens(variant);
    let vm = view_model(state);

    let toggle = row![
        toggler(vm.enabled)
            .label(if vm.enabled {
                Notice::FilterOn.text()
            } else {
                Notice::FilterPaused.text()
            })
            .on_toggle(Msg::SetEnabled)
            .style(move |_theme, status| theme::toggle_style(variant, status)),
        text(format!("Preset: {}", vm.selected_label))
            .size(theme::TYPE_SCALE.caption)
            .color(tokens.text_muted),
    ]
    .spacing(theme::SPACE_LG)
    .align_y(Alignment::Center);

    let mut content = column![
        header_section(variant, &vm),
        toggle,
        text(vm.schedule_line)
            .size(theme::TYPE_SCALE.caption)
            .color(tokens.text_muted),
        presets_card(variant, vm.active_chip),
        sliders_card(variant, vm.draft_kelvin, vm.draft_brightness_pct),
    ]
    .spacing(theme::SPACE_MD)
    .padding(theme::SPACE_LG)
    .width(Length::Fill);

    if let Some(footer) = limited_notice(variant, vm.limited, vm.unlock_notice) {
        content = content.push(footer);
    }

    if let Some(err) = vm.error {
        content = content.push(
            text(err)
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.danger),
        );
    }

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn limited_notice(
    variant: Variant,
    limited: bool,
    unlock_notice: Option<String>,
) -> Option<Element<'static, Msg>> {
    let tokens = theme::tokens(variant);
    if let Some(note) = unlock_notice {
        return Some(
            text(note)
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.text_muted)
                .into(),
        );
    }
    if !limited {
        return None;
    }
    let unlock_btn = button(
        text(Notice::UnlockAction.text())
            .size(theme::TYPE_SCALE.caption)
            .color(tokens.accent_warm),
    )
    .padding([theme::SPACE_XS, theme::SPACE_SM])
    .style(move |_theme, status| theme::preset_chip_style(variant, false, status))
    .on_press(Msg::UnlockFullRange);
    Some(
        row![
            text(Notice::WindowsLimited.text())
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.text_muted),
            unlock_btn,
        ]
        .spacing(theme::SPACE_XS)
        .align_y(Alignment::Center)
        .into(),
    )
}

fn header_section(variant: Variant, vm: &crate::ui::ViewModel) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    let confirmed_text = match (vm.confirmed_kelvin, vm.confirmed_brightness_pct) {
        (Some(k), Some(b)) => format!("Applied: {k} K · {b}%"),
        _ => Notice::AppliedOriginal.text().to_string(),
    };
    column![
        text("ezeyes")
            .size(theme::TYPE_SCALE.heading)
            .color(tokens.text),
        text(format!("Status: {}  |  {confirmed_text}", vm.status))
            .size(theme::TYPE_SCALE.caption)
            .color(tokens.text_muted),
    ]
    .spacing(theme::SPACE_XS)
    .into()
}

fn presets_card(variant: Variant, active_chip: Option<&'static str>) -> Element<'static, Msg> {
    container(
        row![
            preset_btn(variant, "Day", Preset::Day, active_chip == Some("Day")),
            preset_btn(variant, "Soft", Preset::Soft, active_chip == Some("Soft")),
            preset_btn(
                variant,
                "Evening",
                Preset::Evening,
                active_chip == Some("Evening")
            ),
            preset_btn(
                variant,
                "Night",
                Preset::Night,
                active_chip == Some("Night")
            ),
            preset_btn(
                variant,
                "Late night",
                Preset::LateNight,
                active_chip == Some("Late night")
            ),
        ]
        .spacing(theme::SPACE_XS),
    )
    .padding(theme::SPACE_SM)
    .style(move |_theme| theme::section_card_style(variant))
    .into()
}

fn sliders_card(variant: Variant, kelvin: u16, brightness_pct: u8) -> Element<'static, Msg> {
    container(
        column![
            kelvin_slider(variant, kelvin),
            brightness_slider(variant, brightness_pct),
        ]
        .spacing(theme::SPACE_MD),
    )
    .padding(theme::SPACE_MD)
    .style(move |_theme| theme::section_card_style(variant))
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
    let text_label = if selected {
        format!("✓ {label}")
    } else {
        label.to_string()
    };
    button(text(text_label).size(theme::TYPE_SCALE.caption))
        .padding([theme::SPACE_SM, theme::SPACE_SM])
        .style(move |_theme, status| theme::preset_chip_style(variant, selected, status))
        .on_press(Msg::SelectPreset(preset))
        .into()
}
