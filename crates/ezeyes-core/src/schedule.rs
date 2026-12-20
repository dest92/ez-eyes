//! Pure local time-of-day schedule and cancellable transition runner.

use crate::clock::Clock;
use crate::preset::{Preset, Tone};
use std::time::Duration;

/// Default automatic transition duration in minutes (45 min, within research 45–60 min).
pub const DEFAULT_TRANSITION_MINUTES: u16 = 45;
/// Maximum allowed transition duration in minutes.
pub const MAX_TRANSITION_MINUTES: u16 = 180;
/// Maximum allowed number of entries in a schedule.
pub const MAX_SCHEDULE_ENTRIES: usize = 64;
/// Number of seconds in a civil day (ignoring leap seconds).
pub const SECS_PER_DAY: u32 = 86_400;

/// Domain validation failures when constructing schedule types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleError {
    /// Hour is `>= 24` or minute is `>= 60`.
    InvalidTime,
    /// Schedule must contain at least one entry.
    EmptySchedule,
    /// Schedule exceeds [`MAX_SCHEDULE_ENTRIES`].
    TooManyEntries,
    /// Two or more entries share the same start time.
    DuplicateStartTime,
    /// Transition duration exceeds [`MAX_TRANSITION_MINUTES`].
    InvalidTransitionMinutes,
}

/// Validated local wall-clock time of day (`00:00..=23:59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeOfDay {
    hour: u8,
    minute: u8,
}

impl TimeOfDay {
    /// Creates a validated local time of day.
    ///
    /// # Errors
    /// Returns [`ScheduleError::InvalidTime`] if `hour >= 24` or `minute >= 60`.
    pub const fn new(hour: u8, minute: u8) -> Result<Self, ScheduleError> {
        if hour >= 24 || minute >= 60 {
            return Err(ScheduleError::InvalidTime);
        }
        Ok(Self { hour, minute })
    }

    #[must_use]
    pub const fn hour(self) -> u8 {
        self.hour
    }

    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }

    #[must_use]
    pub const fn minutes(self) -> u16 {
        (self.hour as u16) * 60 + (self.minute as u16)
    }

    #[must_use]
    pub const fn secs(self) -> u32 {
        (self.minutes() as u32) * 60
    }
}

/// A fixed local start time mapped to a preset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduleEntry {
    pub start: TimeOfDay,
    pub preset: Preset,
}

/// Validated, sorted daily schedule with smooth mired transitions.
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    entries: Vec<ScheduleEntry>,
    transition_minutes: u16,
}

impl Schedule {
    /// Creates a validated schedule, sorting entries by start time.
    ///
    /// # Errors
    /// Returns [`ScheduleError`] if `entries` is empty, contains duplicate start times,
    /// or `transition_minutes > MAX_TRANSITION_MINUTES`.
    pub fn new(
        mut entries: Vec<ScheduleEntry>,
        transition_minutes: u16,
    ) -> Result<Self, ScheduleError> {
        if entries.is_empty() {
            return Err(ScheduleError::EmptySchedule);
        }
        if entries.len() > MAX_SCHEDULE_ENTRIES {
            return Err(ScheduleError::TooManyEntries);
        }
        if transition_minutes > MAX_TRANSITION_MINUTES {
            return Err(ScheduleError::InvalidTransitionMinutes);
        }
        entries.sort_by_key(|entry| entry.start);
        for pair in entries.windows(2) {
            if let (Some(a), Some(b)) = (pair.first(), pair.get(1))
                && a.start == b.start
            {
                return Err(ScheduleError::DuplicateStartTime);
            }
        }
        Ok(Self {
            entries,
            transition_minutes,
        })
    }

    #[must_use]
    pub fn entries(&self) -> &[ScheduleEntry] {
        &self.entries
    }

    #[must_use]
    pub const fn transition_minutes(&self) -> u16 {
        self.transition_minutes
    }

    /// Evaluates the target tone at the given local time of day.
    #[must_use]
    pub fn tone_at(&self, time: TimeOfDay) -> Tone {
        self.tone_at_secs(time.secs())
    }

    /// Evaluates the target tone at the given local seconds since midnight (wraps modulo 86 400).
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "progress is clamped to 0.0..=1.0 before casting f64 to f32"
    )]
    pub fn tone_at_secs(&self, secs_from_midnight: u32) -> Tone {
        let now = secs_from_midnight % SECS_PER_DAY;
        let len = self.entries.len();
        let active_idx = self
            .entries
            .iter()
            .enumerate()
            .rev()
            .find(|(_, entry)| entry.start.secs() <= now)
            .map_or_else(|| len.saturating_sub(1), |(idx, _)| idx);
        let prev_idx = if active_idx == 0 {
            len.saturating_sub(1)
        } else {
            active_idx - 1
        };
        let (Some(active), Some(prev)) = (self.entries.get(active_idx), self.entries.get(prev_idx))
        else {
            return Tone::DAY;
        };

        let start = active.start.secs();
        let elapsed = if now >= start {
            now - start
        } else {
            SECS_PER_DAY - start + now
        };
        let transition_secs = u32::from(self.transition_minutes) * 60;
        if transition_secs == 0 || elapsed >= transition_secs {
            return active.preset.tone();
        }
        let progress = (f64::from(elapsed) / f64::from(transition_secs)).clamp(0.0, 1.0) as f32;
        Tone::interpolate(prev.preset.tone(), active.preset.tone(), progress)
    }
}

impl Default for Schedule {
    fn default() -> Self {
        let entry = |hour, minute, preset| ScheduleEntry {
            start: TimeOfDay { hour, minute },
            preset,
        };
        Self {
            entries: vec![
                entry(7, 0, Preset::Day),
                entry(18, 0, Preset::Evening),
                entry(21, 0, Preset::Night),
                entry(23, 0, Preset::LateNight),
            ],
            transition_minutes: DEFAULT_TRANSITION_MINUTES,
        }
    }
}

/// Converts a Unix timestamp and fixed UTC offset (seconds) into local seconds-of-day (`0..86_400`).
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "secs is reduced modulo SECS_PER_DAY (86_400) before signed Euclidean wrap back to u32"
)]
pub fn local_secs_of_day(unix_time: Duration, utc_offset_secs: i32) -> u32 {
    let day = i64::from(SECS_PER_DAY);
    let secs = (unix_time.as_secs() % u64::from(SECS_PER_DAY)) as i64;
    (secs + i64::from(utc_offset_secs)).rem_euclid(day) as u32
}

#[derive(Debug, Clone, Copy)]
struct Transition {
    generation: u64,
    from: Tone,
    to: Tone,
    start_at: Duration,
    duration: Duration,
}

/// Pure, cancellable transition state machine driven by an injected [`Clock`].
#[derive(Debug, Clone, Default)]
pub struct ScheduleRunner {
    generation: u64,
    active: Option<Transition>,
}

impl ScheduleRunner {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            generation: 0,
            active: None,
        }
    }

    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Starts a new transition, replacing any active one and advancing the generation.
    pub fn start(&mut self, from: Tone, to: Tone, duration: Duration, now: Duration) -> u64 {
        self.generation = self.generation.saturating_add(1);
        let generation = self.generation;
        self.active = Some(Transition {
            generation,
            from,
            to,
            start_at: now,
            duration,
        });
        generation
    }

    /// Cancels any active transition and advances the generation so stale updates are ignored.
    pub fn cancel(&mut self) -> u64 {
        self.active = None;
        self.generation = self.generation.saturating_add(1);
        self.generation
    }

    /// Evaluates the active transition at `clock.now()`. Returns `None` when idle.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "progress is clamped to 0.0..=1.0 before casting f64 to f32"
    )]
    pub fn poll(&mut self, clock: &impl Clock) -> Option<(u64, Tone)> {
        let tr = self.active.as_mut()?;
        let now = clock.now();
        if now < tr.start_at {
            // Backward clock jump: re-anchor cleanly without underflow.
            tr.start_at = now;
            return Some((tr.generation, tr.from));
        }
        let elapsed = now.saturating_sub(tr.start_at);
        if tr.duration.is_zero() || elapsed >= tr.duration {
            let result = (tr.generation, tr.to);
            self.active = None;
            return Some(result);
        }
        let progress = (elapsed.as_secs_f64() / tr.duration.as_secs_f64()).clamp(0.0, 1.0) as f32;
        Some((tr.generation, Tone::interpolate(tr.from, tr.to, progress)))
    }

    /// Evaluates the schedule at local time derived from `clock` and `utc_offset_secs`.
    #[must_use]
    pub fn scheduled_tone(
        &self,
        schedule: &Schedule,
        clock: &impl Clock,
        utc_offset_secs: i32,
    ) -> Tone {
        let secs = local_secs_of_day(clock.now(), utc_offset_secs);
        schedule.tone_at_secs(secs)
    }
}
