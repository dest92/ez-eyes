//! Issue: status showed 'Preset: Custom' when applied tone equaled a preset (e.g. Day) on schedule.
//! Root cause: `view_model` checked only `state.selected` (initialized to `Custom`) and ignored source.
//! Fixed in: fix/ui-polish (adds pure `preset_label(tone, follow_schedule)`).

use ezeyes::ui::preset_label;
use ezeyes_core::Tone;

#[test]
fn q0013_preset_label_matches_tone() {
    assert_eq!(preset_label(Tone::DAY, false), "Day · no filter");
    assert_eq!(preset_label(Tone::DAY, true), "Day · no filter · scheduled");
    assert_eq!(preset_label(Tone::SOFT, false), "Soft");
    assert_eq!(preset_label(Tone::SOFT, true), "Soft · scheduled");
    assert_eq!(preset_label(Tone::EVENING, true), "Evening · scheduled");
    assert_eq!(preset_label(Tone::NIGHT, false), "Night");
    assert_eq!(preset_label(Tone::LATE_NIGHT, false), "Late night");

    let Ok(custom) = Tone::new(3200, 0.72) else {
        panic!("valid custom tone");
    };
    assert_eq!(preset_label(custom, false), "Custom");
    assert_eq!(preset_label(custom, true), "Custom · scheduled");
}
