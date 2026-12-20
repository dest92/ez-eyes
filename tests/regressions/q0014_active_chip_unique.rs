//! Issue: active preset chip was not uniquely highlighted with a non-color cue.
//! Root cause: `ViewModel` derived selection from `Preset::Custom(Tone::DAY)` and view relied on style alone.
//! Fixed in: fix/ui-polish (exposes `active_chip` on `ViewModel` and adds check mark cue).

use ezeyes::config::Config;
use ezeyes::ui::{Msg, State, update, view_model};
use ezeyes_core::{Preset, Tone};

#[test]
fn q0014_active_chip_unique() {
    let mut state = State::new(Config::default());
    // Default config custom_tone == Tone::DAY, so exactly the Day chip is active.
    assert_eq!(view_model(&state).active_chip, Some("Day"));

    let _ = update(&mut state, Msg::SelectPreset(Preset::Night));
    assert_eq!(view_model(&state).active_chip, Some("Night"));

    let _ = update(&mut state, Msg::KelvinChanged(3100));
    let Ok(custom) = Tone::new(3100, state.draft_brightness) else {
        panic!("valid custom tone");
    };
    assert_eq!(state.draft_tone(), custom);
    assert_eq!(view_model(&state).active_chip, None);
}
