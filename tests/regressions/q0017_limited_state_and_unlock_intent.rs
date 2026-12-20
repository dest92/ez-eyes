//! Issue P0: UI did not indicate when Windows limited the filter or offer full-range unlock.
//! Root cause: `ViewModel` lacked `limited` state and `UnlockFullRange` intent.
//! Fixed in: fix/gamma-range.

use ezeyes::config::Config;
use ezeyes::ui::{Cmd, Msg, State, update, view_model};
use ezeyes_core::Preset;

#[test]
fn q0017_limited_state_and_unlock_intent() {
    let mut state = State::new(Config::default());
    let _ = update(&mut state, Msg::SelectPreset(Preset::Night));
    let generation = state.generation;

    let _ = update(
        &mut state,
        Msg::WriterApplied {
            tone: Preset::Evening.tone(),
            generation,
            limited: true,
        },
    );
    let vm = view_model(&state);
    assert!(vm.limited);
    assert_eq!(vm.confirmed_kelvin, Some(Preset::Evening.tone().kelvin()));
    assert_eq!(vm.error, None);

    let cmds = update(&mut state, Msg::UnlockFullRange);
    assert_eq!(cmds, vec![Cmd::UnlockFullRange]);

    let _ = update(&mut state, Msg::UnlockResult(Ok(())));
    let vm = view_model(&state);
    assert!(
        vm.unlock_notice
            .as_deref()
            .is_some_and(|s| s.contains("sign out"))
    );

    // Non-limited apply clears the flag.
    let _ = update(
        &mut state,
        Msg::WriterApplied {
            tone: Preset::Night.tone(),
            generation: generation + 1,
            limited: false,
        },
    );
    assert!(!view_model(&state).limited);
}
