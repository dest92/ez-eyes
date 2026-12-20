//! Normalized, environment-free view model builder for `ui::view` and `insta` snapshots.

use crate::ui::labels;
use crate::ui::state::State;
use ezeyes_core::Tone;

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
    pub limited: bool,
    pub unlock_notice: Option<String>,
    pub error: Option<String>,
    pub window_open: bool,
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
        limited: state.limited,
        unlock_notice: state.unlock_notice.clone(),
        error: state.error.clone(),
        window_open: state.window_open,
    }
}
