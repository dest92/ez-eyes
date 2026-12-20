//! Pure Elm presentation state machine, messages, commands, and view model.

use crate::config::Config;
use crate::ui::labels;
use ezeyes_core::{Preset, Tone};
use std::time::Duration;

/// Initial debounce interval for slider previews.
pub const DEBOUNCE: Duration = Duration::from_millis(40);

/// Pure UI state updated only through [`update`].
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub config: Config,
    pub selected: Preset,
    pub draft_kelvin: u16,
    pub draft_brightness: f32,
    pub follow_schedule: bool,
    pub last_local_secs: Option<u32>,
    pub confirmed: Option<Tone>,
    pub pending: Option<Tone>,
    pub preview_dirty: bool,
    pub generation: u64,
    pub confirmed_generation: u64,
    pub window_open: bool,
    pub error: Option<String>,
}

impl State {
    /// Creates initial UI state from a loaded F007 [`Config`].
    #[must_use]
    pub fn new(config: Config) -> Self {
        let draft = config.custom_tone;
        Self {
            selected: Preset::Custom(draft),
            draft_kelvin: draft.kelvin(),
            draft_brightness: draft.brightness(),
            follow_schedule: true,
            last_local_secs: None,
            confirmed: None,
            pending: None,
            preview_dirty: false,
            generation: 0,
            confirmed_generation: 0,
            window_open: false,
            error: None,
            config,
        }
    }

    /// Returns the current validated draft tone.
    #[must_use]
    pub fn draft_tone(&self) -> Tone {
        Tone::new(self.draft_kelvin, self.draft_brightness).unwrap_or(self.config.custom_tone)
    }

    fn next_gen(&mut self) -> u64 {
        self.generation = self.generation.saturating_add(1);
        self.generation
    }
}

/// All user, tray, schedule, window, and writer events handled by [`update`].
#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    SelectPreset(Preset),
    KelvinChanged(u16),
    BrightnessChanged(f32),
    DebounceFired,
    SliderReleased,
    SetEnabled(bool),
    ScheduleTick { local_secs: u32 },
    WriterApplied { tone: Tone, generation: u64 },
    WriterRestored,
    WriterFailed { message: String },
    TrayOpenSettings,
    TrayPreset(Preset),
    TrayTogglePause,
    TrayQuit,
    WindowClosed,
}

/// Side-effect intents emitted by [`update`] and executed by the shell.
#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    Apply {
        tone: Tone,
        preview: bool,
        generation: u64,
    },
    Restore,
    SchedulePreview,
    CancelPreview,
    SaveConfig,
    OpenWindow,
    CloseWindow,
    Quit,
}

/// Normalized, environment-free snapshot of UI state for views and `insta` tests.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewModel {
    pub enabled: bool,
    pub status: &'static str,
    pub selected_label: String,
    pub active_chip: Option<&'static str>,
    pub schedule_line: String,
    pub draft_kelvin: u16,
    pub draft_brightness_pct: u8,
    pub confirmed_kelvin: Option<u16>,
    pub confirmed_brightness_pct: Option<u8>,
    pub error: Option<String>,
    pub window_open: bool,
}

/// Pure Elm state transition.
pub fn update(state: &mut State, msg: Msg) -> Vec<Cmd> {
    match msg {
        Msg::SelectPreset(preset) | Msg::TrayPreset(preset) => apply_preset(state, preset),
        Msg::KelvinChanged(kelvin) => update_draft(state, kelvin, state.draft_brightness),
        Msg::BrightnessChanged(brightness) => update_draft(state, state.draft_kelvin, brightness),
        Msg::DebounceFired => fire_preview(state),
        Msg::SliderReleased => commit_draft(state),
        Msg::SetEnabled(enabled) => set_enabled(state, enabled),
        Msg::TrayTogglePause => set_enabled(state, !state.config.enabled),
        Msg::ScheduleTick { local_secs } => apply_schedule_tick(state, local_secs),
        Msg::WriterApplied { tone, generation } => {
            if generation >= state.confirmed_generation {
                state.confirmed_generation = generation;
                state.confirmed = Some(tone);
                state.pending = None;
                state.error = None;
            }
            Vec::new()
        }
        Msg::WriterRestored => {
            state.confirmed = None;
            state.pending = None;
            state.error = None;
            Vec::new()
        }
        Msg::WriterFailed { message } => {
            state.pending = None;
            state.error = Some(message);
            Vec::new()
        }
        Msg::TrayOpenSettings => {
            if state.window_open {
                Vec::new()
            } else {
                state.window_open = true;
                vec![Cmd::OpenWindow]
            }
        }
        Msg::WindowClosed => {
            state.window_open = false;
            vec![Cmd::CloseWindow]
        }
        Msg::TrayQuit => vec![Cmd::Quit],
    }
}

/// Builds a normalized [`ViewModel`] from the current [`State`].
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "brightness is validated to 0.15..=1.00 before scaling to 0..=100"
)]
pub fn view_model(state: &State) -> ViewModel {
    let status = if state.error.is_some() {
        "failed"
    } else if !state.config.enabled {
        "paused"
    } else if state.pending.is_some() {
        "pending"
    } else if state.confirmed.is_some() {
        "applied"
    } else {
        "unavailable"
    };
    let tone = state
        .confirmed
        .or(state.pending)
        .unwrap_or_else(|| state.draft_tone());
    let active_chip = labels::active_preset_name(state.draft_tone());
    let selected_label = labels::preset_label(tone, state.follow_schedule && state.config.enabled);
    let schedule_line = labels::schedule_status(state);
    let pct = |b: f32| (b * 100.0).round().clamp(0.0, 100.0) as u8;
    ViewModel {
        enabled: state.config.enabled,
        status,
        selected_label,
        active_chip,
        schedule_line,
        draft_kelvin: state.draft_kelvin,
        draft_brightness_pct: pct(state.draft_brightness),
        confirmed_kelvin: state.confirmed.map(Tone::kelvin),
        confirmed_brightness_pct: state.confirmed.map(|t| pct(t.brightness())),
        error: state.error.clone(),
        window_open: state.window_open,
    }
}

fn commit_tone(state: &mut State, tone: Tone) -> Vec<Cmd> {
    state.preview_dirty = false;
    state.pending = Some(tone);
    let generation = state.next_gen();
    vec![
        Cmd::CancelPreview,
        Cmd::Apply {
            tone,
            preview: false,
            generation,
        },
        Cmd::SaveConfig,
    ]
}

fn apply_preset(state: &mut State, preset: Preset) -> Vec<Cmd> {
    let tone = preset.tone();
    state.config.enabled = true;
    state.follow_schedule = false;
    state.selected = preset;
    state.draft_kelvin = tone.kelvin();
    state.draft_brightness = tone.brightness();
    if matches!(preset, Preset::Custom(_)) {
        state.config.custom_tone = tone;
    }
    commit_tone(state, tone)
}

fn update_draft(state: &mut State, kelvin: u16, brightness: f32) -> Vec<Cmd> {
    let Ok(tone) = Tone::new(kelvin, brightness) else {
        return Vec::new();
    };
    state.draft_kelvin = tone.kelvin();
    state.draft_brightness = tone.brightness();
    state.selected = Preset::Custom(tone);
    state.follow_schedule = false;
    state.preview_dirty = true;
    vec![Cmd::SchedulePreview]
}

fn fire_preview(state: &mut State) -> Vec<Cmd> {
    if !state.preview_dirty || !state.config.enabled {
        return Vec::new();
    }
    state.preview_dirty = false;
    let tone = state.draft_tone();
    state.pending = Some(tone);
    let generation = state.next_gen();
    vec![Cmd::Apply {
        tone,
        preview: true,
        generation,
    }]
}

fn commit_draft(state: &mut State) -> Vec<Cmd> {
    let tone = state.draft_tone();
    state.config.enabled = true;
    state.config.custom_tone = tone;
    state.selected = Preset::Custom(tone);
    state.follow_schedule = false;
    commit_tone(state, tone)
}

fn set_enabled(state: &mut State, enabled: bool) -> Vec<Cmd> {
    state.config.enabled = enabled;
    state.preview_dirty = false;
    if !enabled {
        state.pending = None;
        return vec![Cmd::CancelPreview, Cmd::Restore, Cmd::SaveConfig];
    }
    commit_tone(state, state.selected.tone())
}

fn apply_schedule_tick(state: &mut State, local_secs: u32) -> Vec<Cmd> {
    state.last_local_secs = Some(local_secs);
    if !state.config.enabled || !state.follow_schedule {
        return Vec::new();
    }
    let tone = state.config.schedule.tone_at_secs(local_secs);
    state.draft_kelvin = tone.kelvin();
    state.draft_brightness = tone.brightness();
    state.selected = labels::preset_from_tone(tone);
    if state.pending == Some(tone) || (state.pending.is_none() && state.confirmed == Some(tone)) {
        return Vec::new();
    }
    state.pending = Some(tone);
    let generation = state.next_gen();
    vec![Cmd::Apply {
        tone,
        preview: false,
        generation,
    }]
}
