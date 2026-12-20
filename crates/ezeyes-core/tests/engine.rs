#![cfg(feature = "testing")]

use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{ApplyOutcome, Engine, Error, Preset, Ramp};
use std::time::Duration;

fn evening_ramp(len: usize) -> Result<Ramp, Error> {
    Ramp::from_tone(Preset::Evening.tone(), len)
}

#[test]
fn engine_applies_tone_to_all_displays() -> Result<(), String> {
    let clock = FakeClock::at(0);
    let backend = FakeGamma::new(&[2, 1], 256);
    let mut engine = Engine::new(backend, clock, 256).map_err(|e| format!("{e:?}"))?;
    let tone = Preset::Evening.tone();

    let generation = engine.submit(tone).map_err(|e| format!("{e:?}"))?;
    let outcome = engine.flush().map_err(|e| format!("{e:?}"))?;

    assert_eq!(
        outcome,
        ApplyOutcome::Applied {
            generation,
            displays: 2,
        }
    );
    assert_eq!(engine.confirmed(), Some(tone));
    assert_eq!(engine.pending_restore_ids(), vec![1, 2]);

    let expected = evening_ramp(256).map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        engine.backend().applied,
        vec![(1, expected.clone()), (2, expected)]
    );
    Ok(())
}

#[test]
fn engine_supports_mixed_ramp_sizes() -> Result<(), String> {
    let backend = FakeGamma::with_ramps([(1, Ramp::identity(256)), (2, Ramp::identity(1024))]);
    let mut engine = Engine::new(backend, FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;
    engine
        .set_display_len(2, 1024)
        .map_err(|e| format!("{e:?}"))?;
    let tone = Preset::Night.tone();

    engine.submit(tone).map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;

    let r1 = Ramp::from_tone(tone, 256).map_err(|e| format!("{e:?}"))?;
    let r2 = Ramp::from_tone(tone, 1024).map_err(|e| format!("{e:?}"))?;
    assert_eq!(engine.backend().ramp(1), Some(&r1));
    assert_eq!(engine.backend().ramp(2), Some(&r2));
    Ok(())
}

#[test]
fn engine_skips_identical_confirmed_tone() -> Result<(), String> {
    let backend = FakeGamma::new(&[1, 2], 256);
    let mut engine = Engine::new(backend, FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;
    let tone = Preset::Evening.tone();

    engine.submit(tone).map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;
    let writes_after_first = engine.backend().applied.len();

    engine.submit(tone).map_err(|e| format!("{e:?}"))?;
    let outcome = engine.flush().map_err(|e| format!("{e:?}"))?;

    assert_eq!(outcome, ApplyOutcome::Unchanged);
    assert_eq!(engine.backend().applied.len(), writes_after_first);
    Ok(())
}

#[test]
fn engine_restores_exact_non_linear_baseline() -> Result<(), String> {
    let custom = Ramp::new(
        vec![0, 5000, 60000],
        vec![0, 4000, 55000],
        vec![0, 3000, 50000],
    )
    .map_err(|e| format!("{e:?}"))?;
    let backend = FakeGamma::with_ramps([(1, custom.clone())]);
    let mut engine = Engine::new(backend, FakeClock::at(0), 3).map_err(|e| format!("{e:?}"))?;

    engine
        .submit(Preset::LateNight.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;
    assert_ne!(engine.backend().ramp(1), Some(&custom));

    engine.restore_all().map_err(|e| format!("{e:?}"))?;
    assert_eq!(engine.backend().ramp(1), Some(&custom));
    assert!(engine.pending_restore_ids().is_empty());
    Ok(())
}

#[test]
fn engine_coalesces_pending_targets_latest_wins() -> Result<(), String> {
    let backend = FakeGamma::new(&[1, 2], 256);
    let mut engine = Engine::new(backend, FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    let g1 = engine
        .submit(Preset::Evening.tone())
        .map_err(|e| format!("{e:?}"))?;
    let g2 = engine
        .submit(Preset::Night.tone())
        .map_err(|e| format!("{e:?}"))?;
    let g3 = engine
        .submit(Preset::LateNight.tone())
        .map_err(|e| format!("{e:?}"))?;
    assert!(g1 < g2 && g2 < g3);

    let outcome = engine.flush().map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        outcome,
        ApplyOutcome::Applied {
            generation: g3,
            displays: 2,
        }
    );
    let expected = Ramp::from_tone(Preset::LateNight.tone(), 256).map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        engine.backend().applied,
        vec![(1, expected.clone()), (2, expected)]
    );
    Ok(())
}

#[test]
fn engine_cancel_discards_pending_target() -> Result<(), String> {
    let backend = FakeGamma::new(&[1, 2], 256);
    let mut engine = Engine::new(backend, FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    let g1 = engine
        .submit(Preset::Night.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.cancel();
    assert!(engine.generation() > g1);

    let outcome = engine.flush().map_err(|e| format!("{e:?}"))?;
    assert_eq!(outcome, ApplyOutcome::Idle);
    assert!(engine.backend().applied.is_empty());
    assert_eq!(engine.confirmed(), None);
    Ok(())
}

#[test]
fn engine_discards_stale_generation() -> Result<(), String> {
    let backend = FakeGamma::new(&[1], 256);
    let mut engine = Engine::new(backend, FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    let g1 = engine
        .submit(Preset::Evening.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;
    let writes = engine.backend().applied.len();

    let stale = g1.saturating_sub(1);
    let outcome = engine
        .apply_if_current(stale, Preset::LateNight.tone())
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(outcome, ApplyOutcome::Idle);
    assert_eq!(engine.backend().applied.len(), writes);
    assert_eq!(engine.confirmed(), Some(Preset::Evening.tone()));
    Ok(())
}

#[test]
fn engine_records_clock_timestamp_deterministically() -> Result<(), String> {
    let clock = FakeClock::at(100);
    let backend = FakeGamma::new(&[1], 256);
    let mut engine = Engine::new(backend, clock, 256).map_err(|e| format!("{e:?}"))?;
    assert_eq!(engine.last_applied_at(), None);

    engine
        .submit(Preset::Evening.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;
    assert_eq!(engine.last_applied_at(), Some(Duration::from_secs(100)));

    engine.clock().advance(Duration::from_secs(42));
    engine
        .submit(Preset::Night.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;
    assert_eq!(engine.last_applied_at(), Some(Duration::from_secs(142)));
    Ok(())
}

#[test]
fn engine_rejects_invalid_ramp_length() -> Result<(), Error> {
    let err = Engine::new(FakeGamma::new(&[1], 256), FakeClock::at(0), 1);
    assert!(matches!(err, Err(Error::BadRamp)));

    let mut engine = Engine::new(FakeGamma::new(&[1], 256), FakeClock::at(0), 256)?;
    assert_eq!(engine.set_display_len(1, 0), Err(Error::BadRamp));
    assert_eq!(engine.set_display_len(1, 1), Err(Error::BadRamp));
    Ok(())
}
