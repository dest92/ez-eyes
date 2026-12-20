#![cfg(feature = "testing")]

use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{
    ApplyOutcome, Clock, Engine, Preset, Schedule, ScheduleEntry, ScheduleError, ScheduleRunner,
    TimeOfDay, Tone, local_secs_of_day,
};
use std::time::Duration;

fn tod(hour: u8, minute: u8) -> Result<TimeOfDay, ScheduleError> {
    TimeOfDay::new(hour, minute)
}

#[test]
fn schedule_rejects_invalid_inputs() -> Result<(), ScheduleError> {
    assert_eq!(TimeOfDay::new(24, 0), Err(ScheduleError::InvalidTime));
    assert_eq!(TimeOfDay::new(12, 60), Err(ScheduleError::InvalidTime));
    assert_eq!(Schedule::new(vec![], 45), Err(ScheduleError::EmptySchedule));

    let dup = vec![
        ScheduleEntry {
            start: tod(18, 0)?,
            preset: Preset::Evening,
        },
        ScheduleEntry {
            start: tod(18, 0)?,
            preset: Preset::Night,
        },
    ];
    assert_eq!(
        Schedule::new(dup, 45),
        Err(ScheduleError::DuplicateStartTime)
    );

    let valid = vec![ScheduleEntry {
        start: tod(7, 0)?,
        preset: Preset::Day,
    }];
    assert_eq!(
        Schedule::new(valid, 181),
        Err(ScheduleError::InvalidTransitionMinutes)
    );
    Ok(())
}

#[test]
fn schedule_maps_steady_state_and_midnight_wrap() -> Result<(), ScheduleError> {
    let schedule = Schedule::default();
    assert_eq!(schedule.transition_minutes(), 45);
    assert_eq!(schedule.tone_at(tod(12, 0)?), Tone::DAY);
    assert_eq!(schedule.tone_at(tod(19, 0)?), Tone::EVENING);
    assert_eq!(schedule.tone_at(tod(22, 0)?), Tone::NIGHT);
    assert_eq!(schedule.tone_at(tod(2, 0)?), Tone::LATE_NIGHT);
    Ok(())
}

#[test]
fn schedule_sorts_entries() -> Result<(), ScheduleError> {
    let unsorted = vec![
        ScheduleEntry {
            start: tod(23, 0)?,
            preset: Preset::LateNight,
        },
        ScheduleEntry {
            start: tod(7, 0)?,
            preset: Preset::Day,
        },
        ScheduleEntry {
            start: tod(18, 0)?,
            preset: Preset::Evening,
        },
    ];
    let sorted = vec![
        ScheduleEntry {
            start: tod(7, 0)?,
            preset: Preset::Day,
        },
        ScheduleEntry {
            start: tod(18, 0)?,
            preset: Preset::Evening,
        },
        ScheduleEntry {
            start: tod(23, 0)?,
            preset: Preset::LateNight,
        },
    ];
    let a = Schedule::new(unsorted, 45)?;
    let b = Schedule::new(sorted, 45)?;
    assert_eq!(a.entries(), b.entries());
    assert_eq!(a.tone_at(tod(12, 0)?), b.tone_at(tod(12, 0)?));
    assert_eq!(a.tone_at(tod(19, 0)?), b.tone_at(tod(19, 0)?));
    assert_eq!(a.tone_at(tod(1, 0)?), b.tone_at(tod(1, 0)?));
    Ok(())
}

#[test]
fn schedule_interpolates_transition_window() -> Result<(), ScheduleError> {
    let entries = vec![
        ScheduleEntry {
            start: tod(7, 0)?,
            preset: Preset::Day,
        },
        ScheduleEntry {
            start: tod(18, 0)?,
            preset: Preset::Evening,
        },
    ];
    let schedule = Schedule::new(entries, 60)?;
    let expected_mid = Tone::interpolate(Tone::DAY, Tone::EVENING, 0.5);
    assert_eq!(schedule.tone_at(tod(18, 0)?), Tone::DAY);
    assert_eq!(schedule.tone_at(tod(18, 30)?), expected_mid);
    assert_eq!(schedule.tone_at_secs(18 * 3600 + 1800), expected_mid);
    assert_eq!(schedule.tone_at(tod(19, 0)?), Tone::EVENING);
    Ok(())
}

#[test]
fn schedule_zero_transition_switches_immediately() -> Result<(), ScheduleError> {
    let entries = vec![
        ScheduleEntry {
            start: tod(7, 0)?,
            preset: Preset::Day,
        },
        ScheduleEntry {
            start: tod(18, 0)?,
            preset: Preset::Evening,
        },
    ];
    let schedule = Schedule::new(entries, 0)?;
    assert_eq!(schedule.tone_at(tod(17, 59)?), Tone::DAY);
    assert_eq!(schedule.tone_at(tod(18, 0)?), Tone::EVENING);
    Ok(())
}

#[test]
fn schedule_clamps_overlapping_transition_window() -> Result<(), ScheduleError> {
    let entries = vec![
        ScheduleEntry {
            start: tod(7, 0)?,
            preset: Preset::Day,
        },
        ScheduleEntry {
            start: tod(18, 0)?,
            preset: Preset::Evening,
        },
        ScheduleEntry {
            start: tod(18, 20)?,
            preset: Preset::Night,
        },
    ];
    let schedule = Schedule::new(entries, 60)?;
    for minute in 0..=60 {
        let secs = 18 * 3600 + minute * 60;
        let tone = schedule.tone_at_secs(secs);
        assert!((1000..=6500).contains(&tone.kelvin()));
        assert!((0.15..=1.0).contains(&tone.brightness()));
    }
    // Second entry takes over at 18:20 and completes at 19:20.
    assert_eq!(schedule.tone_at(tod(18, 20)?), Tone::EVENING);
    assert_eq!(schedule.tone_at(tod(19, 20)?), Tone::NIGHT);
    Ok(())
}

#[test]
fn scheduler_converts_clock_with_utc_offset() {
    let schedule = Schedule::default();
    let runner = ScheduleRunner::new();

    // 23:30 UTC with -3h offset -> 20:30 local (Evening steady state).
    let clock = FakeClock::at(23 * 3600 + 30 * 60);
    assert_eq!(
        local_secs_of_day(clock.now(), -3 * 3600),
        20 * 3600 + 30 * 60
    );
    assert_eq!(
        runner.scheduled_tone(&schedule, &clock, -3 * 3600),
        Tone::EVENING
    );

    // 00:30 UTC with -3h offset -> 21:30 previous day local (Night transition done at 21:45).
    let midnight_clock = FakeClock::at(30 * 60);
    assert_eq!(
        local_secs_of_day(midnight_clock.now(), -3 * 3600),
        21 * 3600 + 30 * 60
    );

    // 22:00 UTC with +2h offset -> 00:00 next day local (LateNight steady state).
    let plus_clock = FakeClock::at(22 * 3600);
    assert_eq!(local_secs_of_day(plus_clock.now(), 2 * 3600), 0);
    assert_eq!(
        runner.scheduled_tone(&schedule, &plus_clock, 2 * 3600),
        Tone::LATE_NIGHT
    );
}

#[test]
fn scheduler_emits_cancellable_transition_steps() {
    let clock = FakeClock::at(1_000);
    let mut runner = ScheduleRunner::new();
    let g1 = runner.start(
        Tone::DAY,
        Tone::EVENING,
        Duration::from_secs(30),
        clock.now(),
    );
    assert!(runner.is_active());

    assert_eq!(runner.poll(&clock), Some((g1, Tone::DAY)));

    clock.advance(Duration::from_secs(15));
    assert_eq!(
        runner.poll(&clock),
        Some((g1, Tone::interpolate(Tone::DAY, Tone::EVENING, 0.5)))
    );

    clock.advance(Duration::from_secs(15));
    assert_eq!(runner.poll(&clock), Some((g1, Tone::EVENING)));
    assert!(!runner.is_active());
    assert_eq!(runner.poll(&clock), None);
}

#[test]
fn scheduler_cancel_advances_generation_for_engine() -> Result<(), Box<dyn std::error::Error>> {
    let clock = FakeClock::at(1_000);
    let mut runner = ScheduleRunner::new();
    let g1 = runner.start(Tone::DAY, Tone::NIGHT, Duration::from_secs(30), clock.now());

    let g2 = runner.cancel();
    assert!(g2 > g1);
    assert!(!runner.is_active());
    clock.advance(Duration::from_secs(10));
    assert_eq!(runner.poll(&clock), None);

    let gamma = FakeGamma::new(&[1], 256);
    let mut engine =
        Engine::new(gamma, FakeClock::at(1_000), 256).map_err(|e| format!("engine new: {e:?}"))?;
    let engine_g = engine
        .submit(Tone::DAY)
        .map_err(|e| format!("submit: {e:?}"))?;
    let _ = engine.flush().map_err(|e| format!("flush: {e:?}"))?;
    assert!(engine_g >= g1);
    engine.cancel();
    let applied_before = engine.backend().applied.len();

    let outcome = engine
        .apply_if_current(g1, Tone::NIGHT)
        .map_err(|e| format!("apply_if_current: {e:?}"))?;
    assert_eq!(outcome, ApplyOutcome::Idle);
    assert_eq!(engine.backend().applied.len(), applied_before);
    Ok(())
}

#[test]
fn scheduler_handles_clock_jumps_without_panic() {
    let mut runner = ScheduleRunner::new();
    let forward = FakeClock::at(500);
    let g1 = runner.start(
        Tone::DAY,
        Tone::NIGHT,
        Duration::from_secs(30),
        forward.now(),
    );
    forward.advance(Duration::from_secs(3_600));
    assert_eq!(runner.poll(&forward), Some((g1, Tone::NIGHT)));
    assert!(!runner.is_active());
    assert_eq!(runner.poll(&forward), None);

    // Backward jump: clock earlier than start_at must not underflow or panic.
    let start_clock = FakeClock::at(1_000);
    let g2 = runner.start(
        Tone::DAY,
        Tone::EVENING,
        Duration::from_secs(30),
        start_clock.now(),
    );
    let earlier = FakeClock::at(900);
    let step = runner.poll(&earlier);
    assert_eq!(step, Some((g2, Tone::DAY)));
    assert!(runner.is_active());
}
