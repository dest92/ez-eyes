//! Pure Elm presentation state machine, messages, commands, and view model.

use crate::config::Config;
use crate::messages::Notice;
use crate::ui::hero::{ANIM_MS, anim_tone};
use crate::ui::labels;
use crate::ui::msg::{Cmd, Msg};
use ezeyes_core::{Preset, Tone};
use std::time::Duration;

/// Initial debounce interval for slider previews.
pub const DEBOUNCE: Duration = Duration::from_millis(40);

/// Pure UI state updated only through [`update`].
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flat UI flags for Elm presentation state"
)]
pub struct State {
    pub config: Config,
    pub selected: Preset,
    pub draft_kelvin: u16,
    pub draft_brightness: f32,
    pub follow_schedule: bool,
    pub last_local_secs: Option<u32>,
    pub confirmed: Option<Tone>,
    pub pending: Option<Tone>,
    pub anim_from: Option<Tone>,
    pub anim_to: Option<Tone>,
    pub anim_elapsed_ms: u32,
    pub limited: bool,
    pub unlock_notice: Option<String>,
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
            anim_from: None,
            anim_to: None,
            anim_elapsed_ms: 0,
            limited: false,
            unlock_notice: None,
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

    /// Returns `true` only while the sun rise/set transition is active (zero CPU when idle).
    #[must_use]
    pub const fn is_animating(&self) -> bool {
        self.anim_from.is_some() && self.anim_to.is_some()
    }

    /// Returns the visual tone currently rendered by the sun hero.
    #[must_use]
    pub fn display_tone(&self) -> Tone {
        match (self.anim_from, self.anim_to) {
            (Some(from), Some(to)) => anim_tone(from, to, self.anim_elapsed_ms, ANIM_MS),
            _ => self.draft_tone(),
        }
    }

    fn start_anim(&mut self, from: Tone, to: Tone) {
        if from == to {
            self.anim_from = None;
            self.anim_to = None;
            self.anim_elapsed_ms = 0;
        } else {
            self.anim_from = Some(from);
            self.anim_to = Some(to);
            self.anim_elapsed_ms = 0;
        }
    }

    fn next_gen(&mut self) -> u64 {
        self.generation = self.generation.saturating_add(1);
        self.generation
    }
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
        Msg::AnimTick { elapsed_ms } => on_anim_tick(state, elapsed_ms),
        Msg::WriterApplied {
            tone,
            generation,
            limited,
        } => on_writer_applied(state, tone, generation, limited),
        Msg::WriterRestored => {
            state.confirmed = None;
            state.limited = false;
            state.pending = None;
            state.error = None;
            Vec::new()
        }
        Msg::WriterFailed { message } => {
            state.pending = None;
            state.error = Some(message);
            Vec::new()
        }
        Msg::UnlockFullRange => vec![Cmd::UnlockFullRange],
        Msg::UnlockResult(res) => on_unlock_result(state, res),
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

fn on_anim_tick(state: &mut State, elapsed_ms: u32) -> Vec<Cmd> {
    if state.is_animating() {
        state.anim_elapsed_ms = state.anim_elapsed_ms.saturating_add(elapsed_ms);
        if state.anim_elapsed_ms >= ANIM_MS {
            state.anim_from = None;
            state.anim_to = None;
            state.anim_elapsed_ms = 0;
        }
    }
    Vec::new()
}

fn on_writer_applied(state: &mut State, tone: Tone, generation: u64, limited: bool) -> Vec<Cmd> {
    if generation >= state.confirmed_generation {
        state.confirmed_generation = generation;
        state.confirmed = Some(tone);
        state.limited = limited;
        state.pending = None;
        state.error = None;
    }
    Vec::new()
}

fn on_unlock_result(state: &mut State, res: Result<(), String>) -> Vec<Cmd> {
    match res {
        Ok(()) => {
            state.unlock_notice = Some(Notice::UnlockEnabled.text().to_string());
        }
        Err(msg) => state.error = Some(msg),
    }
    Vec::new()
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
    let prev = state.display_tone();
    let tone = preset.tone();
    state.config.enabled = true;
    state.follow_schedule = false;
    state.selected = preset;
    state.draft_kelvin = tone.kelvin();
    state.draft_brightness = tone.brightness();
    state.start_anim(prev, tone);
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
