use ezeyes::config::Config;
use ezeyes::ui::{Cmd, Msg, State, update, view_model};
use ezeyes_core::{Preset, Tone};

#[test]
fn preset_selection_emits_committed_apply() {
    for preset in [
        Preset::Day,
        Preset::Soft,
        Preset::Evening,
        Preset::Night,
        Preset::LateNight,
    ] {
        let mut state = State::new(Config::default());
        let cmds = update(&mut state, Msg::SelectPreset(preset));
        assert!(state.config.enabled);
        assert_eq!(state.confirmed, None);
        assert_eq!(state.pending, Some(preset.tone()));
        assert!(cmds.iter().any(|c| matches!(
            c,
            Cmd::Apply { tone, preview: false, .. } if *tone == preset.tone()
        )));
        assert!(cmds.contains(&Cmd::SaveConfig));
    }
}

#[test]
fn slider_bounds_and_debounce_schedule() {
    let mut state = State::new(Config::default());
    let cmds = update(&mut state, Msg::KelvinChanged(3200));
    assert_eq!(state.draft_kelvin, 3200);
    assert_eq!(state.selected, Preset::Custom(state.draft_tone()));
    assert!(cmds.contains(&Cmd::SchedulePreview));

    let cmds = update(&mut state, Msg::BrightnessChanged(0.55));
    assert!((state.draft_brightness - 0.55).abs() < 1e-6);
    assert!(cmds.contains(&Cmd::SchedulePreview));

    let prev_k = state.draft_kelvin;
    let prev_b = state.draft_brightness;
    assert!(update(&mut state, Msg::KelvinChanged(500)).is_empty());
    assert!(update(&mut state, Msg::KelvinChanged(9000)).is_empty());
    assert!(update(&mut state, Msg::BrightnessChanged(f32::NAN)).is_empty());
    assert!(update(&mut state, Msg::BrightnessChanged(f32::INFINITY)).is_empty());
    assert!(update(&mut state, Msg::BrightnessChanged(0.05)).is_empty());
    assert!(update(&mut state, Msg::BrightnessChanged(1.5)).is_empty());
    assert_eq!(state.draft_kelvin, prev_k);
    assert!((state.draft_brightness - prev_b).abs() < 1e-6);
}

#[test]
fn slider_burst_coalesces_to_latest_on_debounce() {
    let mut state = State::new(Config::default());
    for kelvin in [5000, 4200, 3600, 2900] {
        let cmds = update(&mut state, Msg::KelvinChanged(kelvin));
        assert_eq!(cmds, vec![Cmd::SchedulePreview]);
    }
    let cmds = update(&mut state, Msg::DebounceFired);
    let expected = Tone::new(2900, 1.0);
    assert!(expected.is_ok());
    assert_eq!(cmds.len(), 1);
    assert!(matches!(
        cmds.first(),
        Some(Cmd::Apply { tone, preview: true, .. }) if Ok(*tone) == expected
    ));
    assert!(update(&mut state, Msg::DebounceFired).is_empty());
}

#[test]
fn slider_release_commits_immediately() {
    let mut state = State::new(Config::default());
    let _ = update(&mut state, Msg::KelvinChanged(2700));
    let _ = update(&mut state, Msg::BrightnessChanged(0.40));
    let cmds = update(&mut state, Msg::SliderReleased);
    assert!(cmds.contains(&Cmd::CancelPreview));
    assert!(cmds.contains(&Cmd::SaveConfig));
    assert!(cmds.iter().any(|c| matches!(
        c,
        Cmd::Apply { tone, preview: false, .. } if tone.kelvin() == 2700
    )));
    assert!(update(&mut state, Msg::DebounceFired).is_empty());
}

#[test]
fn toggle_pause_and_resume_preserves_preset() {
    let mut state = State::new(Config::default());
    let _ = update(&mut state, Msg::SelectPreset(Preset::Night));
    let off_cmds = update(&mut state, Msg::SetEnabled(false));
    assert!(!state.config.enabled);
    assert_eq!(state.selected, Preset::Night);
    assert!(off_cmds.contains(&Cmd::Restore));
    assert!(off_cmds.contains(&Cmd::SaveConfig));

    let on_cmds = update(&mut state, Msg::SetEnabled(true));
    assert!(state.config.enabled);
    assert_eq!(state.selected, Preset::Night);
    assert!(on_cmds.iter().any(|c| matches!(
        c,
        Cmd::Apply { tone, preview: false, .. } if *tone == Preset::Night.tone()
    )));
    assert!(on_cmds.contains(&Cmd::SaveConfig));
}

#[test]
fn confirmed_state_updates_and_ignores_stale_generation() {
    let mut state = State::new(Config::default());
    let _ = update(&mut state, Msg::SelectPreset(Preset::Evening));
    let g1 = state.generation;
    let _ = update(&mut state, Msg::SelectPreset(Preset::Night));
    let g2 = state.generation;
    assert!(g2 > g1);

    let _ = update(
        &mut state,
        Msg::WriterApplied {
            tone: Preset::Night.tone(),
            generation: g2,
            limited: false,
        },
    );
    assert_eq!(state.confirmed, Some(Preset::Night.tone()));
    assert_eq!(state.pending, None);
    assert!(state.error.is_none());

    let _ = update(
        &mut state,
        Msg::WriterApplied {
            tone: Preset::Evening.tone(),
            generation: g1,
            limited: false,
        },
    );
    assert_eq!(state.confirmed, Some(Preset::Night.tone()));
}

#[test]
fn writer_failure_preserves_confirmed_and_shows_error() {
    let mut state = State::new(Config::default());
    let _ = update(&mut state, Msg::SelectPreset(Preset::Day));
    let g1 = state.generation;
    let _ = update(
        &mut state,
        Msg::WriterApplied {
            tone: Preset::Day.tone(),
            generation: g1,
            limited: false,
        },
    );
    let _ = update(&mut state, Msg::SelectPreset(Preset::LateNight));
    let _ = update(
        &mut state,
        Msg::WriterFailed {
            message: "display rejected ramp".to_string(),
        },
    );
    assert_eq!(state.confirmed, Some(Preset::Day.tone()));
    assert_eq!(state.pending, None);
    let vm = view_model(&state);
    assert_eq!(vm.error.as_deref(), Some("display rejected ramp"));
}

#[test]
fn window_and_tray_intents_match_ui_commands() {
    let mut state = State::new(Config::default());
    assert!(!state.window_open);

    assert_eq!(
        update(&mut state, Msg::TrayOpenSettings),
        vec![Cmd::OpenWindow]
    );
    assert!(state.window_open);

    assert_eq!(
        update(&mut state, Msg::WindowClosed),
        vec![Cmd::CloseWindow]
    );
    assert!(!state.window_open);

    let tray_cmds = update(&mut state, Msg::TrayPreset(Preset::Evening));
    assert!(tray_cmds.iter().any(|c| matches!(
        c,
        Cmd::Apply { tone, preview: false, .. } if *tone == Preset::Evening.tone()
    )));
    assert!(tray_cmds.contains(&Cmd::SaveConfig));

    let pause_cmds = update(&mut state, Msg::TrayTogglePause);
    assert!(pause_cmds.contains(&Cmd::Restore));
    assert!(!state.config.enabled);

    let resume_cmds = update(&mut state, Msg::TrayTogglePause);
    assert!(resume_cmds.iter().any(|c| matches!(
        c,
        Cmd::Apply { tone, preview: false, .. } if *tone == Preset::Evening.tone()
    )));
    assert!(state.config.enabled);

    assert_eq!(update(&mut state, Msg::TrayQuit), vec![Cmd::Quit]);
}

#[test]
fn view_model_snapshots() {
    let mut pending = State::new(Config::default());
    let _ = update(&mut pending, Msg::SelectPreset(Preset::Evening));

    let mut applied = pending.clone();
    let generation = applied.generation;
    let _ = update(
        &mut applied,
        Msg::WriterApplied {
            tone: Preset::Evening.tone(),
            generation,
            limited: false,
        },
    );

    let mut paused = applied.clone();
    let _ = update(&mut paused, Msg::SetEnabled(false));
    let _ = update(&mut paused, Msg::WriterRestored);

    let mut failed = applied.clone();
    let _ = update(
        &mut failed,
        Msg::WriterFailed {
            message: "unsupported display".to_string(),
        },
    );

    let models = [
        ("pending", view_model(&pending)),
        ("applied", view_model(&applied)),
        ("paused", view_model(&paused)),
        ("failed", view_model(&failed)),
    ];
    insta::assert_debug_snapshot!("view_models", models);
}

#[test]
fn schedule_tick_drives_tone_when_enabled() {
    let cfg = Config::default();
    let mut state = State::new(cfg.clone());
    // 22:00 local time is squarely inside Night (21:00..23:00, after 45 min transition).
    let expected = cfg.schedule.tone_at_secs(22 * 3600);
    let cmds = update(
        &mut state,
        Msg::ScheduleTick {
            local_secs: 22 * 3600,
        },
    );
    assert!(cmds.iter().any(|c| matches!(
        c,
        Cmd::Apply { tone, preview: false, .. } if *tone == expected
    )));

    // Manual selection overrides schedule until toggled off/on or reset.
    let _ = update(&mut state, Msg::SelectPreset(Preset::Day));
    assert!(
        update(
            &mut state,
            Msg::ScheduleTick {
                local_secs: 23 * 3600 + 3000
            }
        )
        .is_empty()
    );

    // Disabling prevents schedule ticks from applying.
    let _ = update(&mut state, Msg::SetEnabled(false));
    assert!(
        update(
            &mut state,
            Msg::ScheduleTick {
                local_secs: 22 * 3600
            }
        )
        .is_empty()
    );
}
