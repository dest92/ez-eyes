//! Security finding SEC-010: `Tone::interpolate` did not guard against `NaN` `t`.
//! Verifies non-finite `t` values preserve valid in-range tones.

use ezeyes_core::{MAX_KELVIN, MIN_BRIGHTNESS, MIN_KELVIN, Tone};

#[test]
fn q0033_sec_tone_interpolate_nan() {
    let from = Tone::DAY;
    let to = Tone::LATE_NIGHT;

    for bad_t in [f32::NAN, f32::NEG_INFINITY] {
        let out = Tone::interpolate(from, to, bad_t);
        assert_eq!(out, from);
        assert!((MIN_KELVIN..=MAX_KELVIN).contains(&out.kelvin()));
        assert!(out.brightness().is_finite() && out.brightness() >= MIN_BRIGHTNESS);
    }

    let pos_inf = Tone::interpolate(from, to, f32::INFINITY);
    assert_eq!(pos_inf, to);
}
