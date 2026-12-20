//! Issue: hovering an unselected preset chip showed the accent border, looking active.
//! Root cause: `preset_chip_style` used `accent_warm` and `2.0` border width for unselected hover/press.
//! Fixed in: fix/tray-labels (only active chips use accent color and thicker border).

use ezeyes::ui::theme::{self, Variant, preset_chip_style};
use iced::widget::button;

#[test]
fn q0022_only_active_chip_uses_accent() {
    for variant in [Variant::Dark, Variant::Light] {
        let t = theme::tokens(variant);
        let selected = preset_chip_style(variant, true, button::Status::Active);
        assert!(selected.border.color == t.accent || selected.border.color == t.accent_warm);
        assert!(selected.border.width > 1.0);

        for status in [
            button::Status::Active,
            button::Status::Hovered,
            button::Status::Pressed,
            button::Status::Disabled,
        ] {
            let idle = preset_chip_style(variant, false, status);
            assert_ne!(
                idle.border.color, t.accent,
                "unselected chip in {status:?} must not use accent border"
            );
            assert_ne!(
                idle.border.color, t.accent_warm,
                "unselected chip in {status:?} must not use accent_warm border"
            );
            assert!(
                idle.border.width < selected.border.width,
                "unselected chip in {status:?} must have thinner border than selected"
            );
        }
    }
}
