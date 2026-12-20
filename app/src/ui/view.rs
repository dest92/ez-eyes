//! Quiet Dusk horizon settings window (`460 x 560`): sky sun hero, unboxed
//! horizon presets, serif Kelvin numeral, gradient sliders, and quiet footer.

use crate::messages::Notice;
use crate::ui::theme::{self, Variant};
use crate::ui::{Msg, State, hero, horizon_presets, slider_track, view_model};
use iced::widget::{button, column, container, row, stack, text, toggler};
use iced::{Alignment, Element, Length, Padding, Size};

/// Quiet Dusk settings window size in logical pixels.
pub const WINDOW_SIZE: Size = Size::new(460.0, 560.0);

/// Renders the Quiet Dusk settings window from the pure UI [`State`].
#[must_use]
pub fn settings_view(state: &State) -> Element<'_, Msg> {
    let variant = Variant::default();
    let vm = view_model(state);
    let display_tone = state.display_tone();
    let hero_zone = stack![
        hero::view(display_tone, vm.enabled, variant),
        sky_header(variant, vm.enabled),
    ];
    let ground = column![
        horizon_presets::view(variant, vm.active_chip),
        numeral_readout(
            variant,
            vm.draft_kelvin,
            vm.draft_brightness_pct,
            &vm.selected_label
        ),
        sliders_section(
            variant,
            display_tone,
            vm.draft_kelvin,
            vm.draft_brightness_pct
        ),
        footer_section(
            variant,
            &vm.schedule_line,
            vm.limited,
            vm.unlock_notice,
            vm.error
        ),
    ]
    .spacing(theme::SPACE_MD)
    .padding(Padding::from([theme::SPACE_SM, theme::SPACE_XL]).bottom(theme::SPACE_LG))
    .width(Length::Fill);

    container(
        column![hero_zone, ground]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn sky_header(variant: Variant, enabled: bool) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    row![
        text("ezeyes")
            .size(theme::TYPE_SCALE.body)
            .color(tokens.text_muted)
            .width(Length::Fill),
        toggler(enabled)
            .label(if enabled {
                Notice::FilterOn.text()
            } else {
                Notice::FilterPaused.text()
            })
            .on_toggle(Msg::SetEnabled)
            .style(move |_theme, status| theme::toggle_style(variant, status)),
    ]
    .padding([theme::SPACE_MD, theme::SPACE_LG])
    .align_y(Alignment::Center)
    .into()
}

fn numeral_readout(
    variant: Variant,
    kelvin: u16,
    brightness_pct: u8,
    selected_label: &str,
) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    column![
        row![
            text(format!("{kelvin} K"))
                .font(theme::DISPLAY_FONT)
                .size(theme::NUMERAL_SIZE)
                .color(tokens.text),
            text(format!("{brightness_pct}%"))
                .size(theme::TYPE_SCALE.body)
                .color(tokens.text_muted),
        ]
        .spacing(theme::SPACE_SM)
        .align_y(Alignment::End),
        text(selected_label.to_string())
            .size(theme::TYPE_SCALE.caption)
            .color(tokens.text_muted),
    ]
    .spacing(theme::SPACE_XS)
    .align_x(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn sliders_section(
    variant: Variant,
    tone: ezeyes_core::Tone,
    kelvin: u16,
    brightness_pct: u8,
) -> Element<'static, Msg> {
    column![
        slider_track::warmth_slider(variant, kelvin),
        slider_track::brightness_slider(variant, tone, brightness_pct),
    ]
    .spacing(theme::SPACE_MD)
    .width(Length::Fill)
    .into()
}

fn footer_section(
    variant: Variant,
    schedule_line: &str,
    limited: bool,
    unlock_notice: Option<String>,
    error: Option<String>,
) -> Element<'static, Msg> {
    let tokens = theme::tokens(variant);
    let mut col = column![
        text(schedule_line.to_string())
            .size(theme::TYPE_SCALE.caption)
            .color(tokens.text_muted),
    ]
    .spacing(theme::SPACE_XS)
    .align_x(Alignment::Center)
    .width(Length::Fill);

    if let Some(note) = unlock_notice {
        col = col.push(
            text(note)
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.text_muted),
        );
    } else if limited {
        let unlock_btn = button(
            text(Notice::UnlockAction.text())
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.accent_warm),
        )
        .padding([theme::SPACE_XS, theme::SPACE_SM])
        .style(move |_theme, status| theme::preset_chip_style(variant, false, status))
        .on_press(Msg::UnlockFullRange);
        col = col.push(
            row![
                text(Notice::WindowsLimited.text())
                    .size(theme::TYPE_SCALE.caption)
                    .color(tokens.text_muted),
                unlock_btn,
            ]
            .spacing(theme::SPACE_XS)
            .align_y(Alignment::Center),
        );
    }

    if let Some(err) = error {
        col = col.push(
            text(err)
                .size(theme::TYPE_SCALE.caption)
                .color(tokens.danger),
        );
    }
    col.into()
}
