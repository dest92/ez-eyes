//! F001 acceptance tests for presets, tone validation, color math, and ramps.

use ezeyes_core::{Error, Preset, Ramp, Tone, ToneError, kelvin_to_rgb};
use proptest::prelude::*;
use proptest::test_runner::{RngAlgorithm, RngSeed};

#[test]
fn preset_default_values() {
    assert_eq!(Preset::Day.tone(), Tone::DAY);
    assert_eq!(Preset::Day.tone().kelvin(), 6500);
    assert!((Preset::Day.tone().brightness() - 1.00).abs() <= f32::EPSILON);

    assert_eq!(Preset::Soft.tone(), Tone::SOFT);
    assert_eq!(Preset::Soft.tone().kelvin(), 5800);
    assert!((Preset::Soft.tone().brightness() - 1.00).abs() <= f32::EPSILON);

    assert_eq!(Preset::Evening.tone(), Tone::EVENING);
    assert_eq!(Preset::Evening.tone().kelvin(), 3500);
    assert!((Preset::Evening.tone().brightness() - 0.65).abs() <= f32::EPSILON);

    assert_eq!(Preset::Night.tone(), Tone::NIGHT);
    assert_eq!(Preset::Night.tone().kelvin(), 2700);
    assert!((Preset::Night.tone().brightness() - 0.40).abs() <= f32::EPSILON);

    assert_eq!(Preset::LateNight.tone(), Tone::LATE_NIGHT);
    assert_eq!(Preset::LateNight.tone().kelvin(), 1900);
    assert!((Preset::LateNight.tone().brightness() - 0.20).abs() <= f32::EPSILON);
}

#[test]
fn custom_preset_preserves_tone() -> Result<(), ToneError> {
    let custom = Tone::new(3000, 0.55)?;
    assert_eq!(Preset::Custom(custom).tone(), custom);
    Ok(())
}

#[test]
fn tone_rejects_invalid_kelvin() {
    for kelvin in [0, 500, 999, 6501, 10_000] {
        assert_eq!(
            Tone::new(kelvin, 1.0),
            Err(ToneError::KelvinOutOfRange),
            "kelvin={kelvin}"
        );
    }
}

#[test]
fn tone_rejects_invalid_brightness() {
    for brightness in [
        0.0,
        0.149,
        -0.5,
        1.001,
        2.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        assert_eq!(
            Tone::new(6500, brightness),
            Err(ToneError::BrightnessOutOfRange),
            "brightness={brightness}"
        );
    }
}

#[test]
fn kelvin_lut_matches_reference_values() {
    // Reference values from upstream `jonls/redshift` `src/colorramp.c` (Ingo Thies, 2013).
    let cases = [
        (1000, [1.0000_f32, 0.1817, 0.0000]),
        (1900, [1.0000, 0.5194, 0.0000]),
        (2700, [1.0000, 0.6765, 0.3479]),
        (3500, [1.0000, 0.7799, 0.5464]),
        (4500, [1.0000, 0.8686, 0.7369]),
        (5000, [1.0000, 0.9020, 0.8147]),
        (6500, [1.0000, 1.0000, 1.0000]),
    ];
    for (kelvin, expected) in cases {
        let actual = kelvin_to_rgb(kelvin);
        for (ch, (a, e)) in actual.into_iter().zip(expected).enumerate() {
            let diff = (a - e).abs();
            assert!(
                diff <= 1e-4,
                "kelvin={kelvin} ch={ch}: got {a}, expected {e} (diff={diff})"
            );
        }
    }
    assert_eq!(
        kelvin_to_rgb(6500).map(f32::to_bits),
        [1.0_f32.to_bits(); 3]
    );
}

#[test]
fn kelvin_interpolation_and_clamping() {
    assert_eq!(
        kelvin_to_rgb(500).map(f32::to_bits),
        kelvin_to_rgb(1000).map(f32::to_bits)
    );
    assert_eq!(
        kelvin_to_rgb(9000).map(f32::to_bits),
        kelvin_to_rgb(6500).map(f32::to_bits)
    );

    let low = kelvin_to_rgb(2700);
    let mid = kelvin_to_rgb(2750);
    let high = kelvin_to_rgb(2800);
    for (ch, ((l, m), h)) in low.into_iter().zip(mid).zip(high).enumerate() {
        let expected = f32::midpoint(l, h);
        assert!((m - expected).abs() <= 1e-5, "2750 K ch={ch}");
    }

    for k in (1000..=6500).step_by(25) {
        let rgb = kelvin_to_rgb(k);
        for ch in rgb {
            assert!(ch.is_finite() && (0.0..=1.0).contains(&ch), "k={k} ch={ch}");
        }
    }
}

#[test]
fn rgb_multipliers_apply_brightness() -> Result<(), ToneError> {
    assert_eq!(
        Tone::DAY.rgb_multipliers().map(f32::to_bits),
        [1.0_f32.to_bits(); 3]
    );

    let tone = Tone::new(2700, 0.40)?;
    let base = kelvin_to_rgb(2700);
    let scaled = tone.rgb_multipliers();
    for (s, b) in scaled.into_iter().zip(base) {
        assert!((s - b * 0.40).abs() <= 1e-6);
        assert!(s.is_finite() && (0.0..=1.0).contains(&s));
    }
    Ok(())
}

#[test]
fn mired_interpolation_bounds_and_endpoints() -> Result<(), ToneError> {
    let day = Tone::DAY;
    let late = Tone::LATE_NIGHT;

    assert_eq!(Tone::interpolate(day, late, -0.5), day);
    assert_eq!(Tone::interpolate(day, late, 0.0), day);
    assert_eq!(Tone::interpolate(day, late, 1.0), late);
    assert_eq!(Tone::interpolate(day, late, 1.5), late);
    assert_eq!(Tone::interpolate(late, late, 0.5), late);

    // Mired midpoint between 6500 K and 1900 K is colder in mireds (warmer than linear Kelvin 4200 K).
    let half = Tone::interpolate(day, late, 0.5);
    assert!(
        half.kelvin() < 4200,
        "mired midpoint should be < 4200 K, got {}",
        half.kelvin()
    );
    assert!((half.brightness() - 0.60).abs() <= 1e-5);

    for (from, to) in [(day, late), (late, day)] {
        let min_k = from.kelvin().min(to.kelvin());
        let max_k = from.kelvin().max(to.kelvin());
        let min_b = from.brightness().min(to.brightness());
        let max_b = from.brightness().max(to.brightness());
        for i in 0u8..=20 {
            let t = f32::from(i) / 20.0;
            let cur = Tone::interpolate(from, to, t);
            assert!((min_k..=max_k).contains(&cur.kelvin()));
            assert!((min_b..=max_b).contains(&cur.brightness()));
        }
    }
    let _ = Tone::new(half.kelvin(), half.brightness())?;
    Ok(())
}

#[test]
fn ramp_from_day_tone_is_exact_identity() -> Result<(), Error> {
    for len in [2, 5, 256, 1024] {
        assert_eq!(Ramp::from_tone(Tone::DAY, len)?, Ramp::identity(len));
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_algorithm: RngAlgorithm::ChaCha,
        rng_seed: RngSeed::Fixed(42),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn ramp_from_tone_properties(
        kelvin in 1000u16..=6500,
        brightness in 0.15f32..=1.0,
        len in 2usize..512,
    ) {
        let tone = Tone::new(kelvin, brightness).map_err(|e| TestCaseError::fail(format!("{e:?}")))?;
        let ramp = Ramp::from_tone(tone, len).map_err(|e| TestCaseError::fail(format!("{e:?}")))?;
        let mult = tone.rgb_multipliers();
        prop_assert_eq!(ramp.len(), len);
        for (ch, m) in [(ramp.r(), mult[0]), (ramp.g(), mult[1]), (ramp.b(), mult[2])] {
            prop_assert_eq!(ch.len(), len);
            prop_assert_eq!(ch.first().copied(), Some(0));
            prop_assert!(ch.is_sorted());
            let expected_last = (m * f32::from(u16::MAX)).round();
            let last = f32::from(ch.last().copied().unwrap_or(0));
            prop_assert!((last - expected_last).abs() <= 1.0);
        }
    }
}

#[test]
fn ramp_from_tone_rejects_short_lengths() {
    assert_eq!(Ramp::from_tone(Tone::DAY, 0), Err(Error::BadRamp));
    assert_eq!(Ramp::from_tone(Tone::DAY, 1), Err(Error::BadRamp));
}

#[test]
fn preset_ramp_snapshot() -> Result<(), Error> {
    let presets = [
        ("day", Preset::Day),
        ("soft", Preset::Soft),
        ("evening", Preset::Evening),
        ("night", Preset::Night),
        ("late_night", Preset::LateNight),
    ];
    let rows: Vec<(&str, usize, Ramp)> = presets
        .into_iter()
        .flat_map(|(name, preset)| {
            [2usize, 5, 256]
                .into_iter()
                .map(move |len| (name, len, preset.tone()))
        })
        .map(|(name, len, tone)| Ramp::from_tone(tone, len).map(|ramp| (name, len, ramp)))
        .collect::<Result<_, _>>()?;
    insta::assert_debug_snapshot!(rows);
    Ok(())
}
