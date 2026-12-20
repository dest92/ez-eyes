//! Issue: status showed 'Preset: Custom' when Evening was selected but limited by Windows.
//! Root cause: `view_model` derived `selected_label` from `state.confirmed` (degraded effective tone).
//! Fixed in: fix/tray-labels (derives label from target `draft_tone()` + `limited` / `scheduled`).

use ezeyes::config::Config;
use ezeyes::ui::{Msg, State, update, view_model};
use ezeyes_core::{Preset, Tone};

#[test]
fn q0021_label_uses_target_when_limited() {
    let mut state = State::new(Config::default());
    let _ = update(&mut state, Msg::SelectPreset(Preset::Evening));
    let generation = state.generation;

    // Simulate Windows limiting Evening (3500K/65%) to 4099K/76%.
    let Ok(degraded) = Tone::new(4099, 0.76) else {
        panic!("valid degraded tone");
    };
    let _ = update(
        &mut state,
        Msg::WriterApplied {
            tone: degraded,
            generation,
            limited: true,
        },
    );
    let vm = view_model(&state);
    assert_eq!(vm.selected_label, "Evening · limited");
    assert_eq!(vm.active_chip, Some("Evening"));
    assert_eq!(vm.confirmed_kelvin, Some(4099));
}
