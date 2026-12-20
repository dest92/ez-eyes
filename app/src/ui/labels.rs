//! Pure formatting helpers for preset labels, active chip matching, and schedule status.

use crate::messages::Notice;
use ezeyes_core::{Clock, Preset, SECS_PER_DAY, Schedule, Tone, local_secs_of_day};

/// Computes local seconds of day using an injected clock and UTC-offset provider.
#[must_use]
pub fn local_secs_at(clock: &impl Clock, offset_fn: impl FnOnce() -> i32) -> u32 {
    local_secs_of_day(clock.now(), offset_fn())
}

/// Returns the built-in preset name if `tone` matches one exactly, otherwise `None`.
#[must_use]
pub fn active_preset_name(tone: Tone) -> Option<&'static str> {
    if tone == Tone::DAY {
        Some("Day")
    } else if tone == Tone::SOFT {
        Some("Soft")
    } else if tone == Tone::EVENING {
        Some("Evening")
    } else if tone == Tone::NIGHT {
        Some("Night")
    } else if tone == Tone::LATE_NIGHT {
        Some("Late night")
    } else {
        None
    }
}

/// Formats the preset label for `tone` and appends the source when driven by the schedule.
#[must_use]
pub fn preset_label(tone: Tone, follow_schedule: bool) -> String {
    preset_label_with_state(tone, follow_schedule, false)
}

/// Formats the preset label from the target tone, reflecting limited or scheduled state.
#[must_use]
pub fn preset_label_with_state(target: Tone, follow_schedule: bool, limited: bool) -> String {
    let base = match active_preset_name(target) {
        Some("Day") => "Day · no filter",
        Some(name) => name,
        None => "Custom",
    };
    if limited {
        format!("{base} · limited")
    } else if follow_schedule {
        format!("{base} · scheduled")
    } else {
        base.to_string()
    }
}

/// Returns the quiet one-line schedule status string.
#[must_use]
pub fn schedule_line(
    schedule: &Schedule,
    local_secs: u32,
    follow_schedule: bool,
    enabled: bool,
) -> String {
    if !enabled || !follow_schedule {
        return Notice::ManualMode.text().to_string();
    }
    let now = local_secs % SECS_PER_DAY;
    let next = schedule
        .entries()
        .iter()
        .find(|entry| entry.start.secs() > now)
        .or_else(|| schedule.entries().first());
    let Some(entry) = next else {
        return Notice::ManualMode.text().to_string();
    };
    let name = match entry.preset {
        Preset::Day => "Day",
        Preset::Soft => "Soft",
        Preset::Evening => "Evening",
        Preset::Night => "Night",
        Preset::LateNight => "Late night",
        Preset::Custom(_) => "Custom",
    };
    format!(
        "Following schedule · {name} at {:02}:{:02}",
        entry.start.hour(),
        entry.start.minute()
    )
}

/// Maps a tone to its exact built-in [`Preset`] or `Preset::Custom(tone)`.
#[must_use]
pub fn preset_from_tone(tone: Tone) -> Preset {
    match active_preset_name(tone) {
        Some("Day") => Preset::Day,
        Some("Soft") => Preset::Soft,
        Some("Evening") => Preset::Evening,
        Some("Night") => Preset::Night,
        Some("Late night") => Preset::LateNight,
        _ => Preset::Custom(tone),
    }
}

/// Builds the schedule status line for a UI [`crate::ui::State`].
#[must_use]
pub fn schedule_status(state: &crate::ui::State) -> String {
    state.last_local_secs.map_or_else(
        || {
            if state.follow_schedule && state.config.enabled {
                Notice::FollowingSchedule.text().to_string()
            } else {
                Notice::ManualMode.text().to_string()
            }
        },
        |secs| {
            schedule_line(
                &state.config.schedule,
                secs,
                state.follow_schedule,
                state.config.enabled,
            )
        },
    )
}
