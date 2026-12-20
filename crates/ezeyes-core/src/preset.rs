//! Validated display tones, built-in presets, and mired interpolation.

use crate::color::{MAX_KELVIN, MIN_KELVIN, kelvin_to_rgb};

/// Minimum allowed software brightness multiplier (`15%`).
pub const MIN_BRIGHTNESS: f32 = 0.15;
/// Maximum allowed software brightness multiplier (`100%`).
pub const MAX_BRIGHTNESS: f32 = 1.0;

/// Validation failures when constructing a [`Tone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToneError {
    /// Kelvin is outside `1000..=6500`.
    KelvinOutOfRange,
    /// Brightness is non-finite or outside `0.15..=1.0`.
    BrightnessOutOfRange,
}

/// Validated color temperature (Kelvin) and software brightness (`[0.15, 1.0]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
    kelvin: u16,
    brightness: f32,
}

impl Tone {
    /// Neutral D65 daylight (`6500 K`, `100%` brightness).
    pub const DAY: Self = Self {
        kelvin: 6500,
        brightness: 1.0,
    };
    /// Gentle daytime warmth (`5800 K`, `100%` brightness).
    pub const SOFT: Self = Self {
        kelvin: 5800,
        brightness: 1.0,
    };
    /// Evening / sunset (`3500 K`, `65%` brightness).
    pub const EVENING: Self = Self {
        kelvin: 3500,
        brightness: 0.65,
    };
    /// Pre-sleep night (`2700 K`, `40%` brightness).
    pub const NIGHT: Self = Self {
        kelvin: 2700,
        brightness: 0.40,
    };
    /// Deep / late night (`1900 K`, `20%` brightness).
    pub const LATE_NIGHT: Self = Self {
        kelvin: 1900,
        brightness: 0.20,
    };

    /// Creates a validated tone.
    ///
    /// # Errors
    /// Returns [`ToneError::KelvinOutOfRange`] for Kelvin outside `1000..=6500`, or
    /// [`ToneError::BrightnessOutOfRange`] for non-finite brightness or values outside
    /// `0.15..=1.0`.
    pub fn new(kelvin: u16, brightness: f32) -> Result<Self, ToneError> {
        if !(MIN_KELVIN..=MAX_KELVIN).contains(&kelvin) {
            return Err(ToneError::KelvinOutOfRange);
        }
        if !brightness.is_finite() || !(MIN_BRIGHTNESS..=MAX_BRIGHTNESS).contains(&brightness) {
            return Err(ToneError::BrightnessOutOfRange);
        }
        Ok(Self { kelvin, brightness })
    }

    #[must_use]
    pub const fn kelvin(self) -> u16 {
        self.kelvin
    }

    #[must_use]
    pub const fn brightness(self) -> f32 {
        self.brightness
    }

    /// Returns normalized RGB multipliers scaled by brightness.
    /// `Tone::DAY` returns exact `[1.0, 1.0, 1.0]`.
    #[must_use]
    pub fn rgb_multipliers(self) -> [f32; 3] {
        if self.kelvin == MAX_KELVIN && (self.brightness - MAX_BRIGHTNESS).abs() == 0.0 {
            return [1.0, 1.0, 1.0];
        }
        let rgb = kelvin_to_rgb(self.kelvin);
        rgb.map(|ch| (ch * self.brightness).clamp(0.0, 1.0))
    }

    /// Interpolates between `from` and `to` using smoothstep easing, interpolating Kelvin
    /// in mireds (`1e6 / T`) and brightness linearly.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "mired interpolation is clamped within MIN_KELVIN..=MAX_KELVIN (1000..=6500)"
    )]
    pub fn interpolate(from: Self, to: Self, t: f32) -> Self {
        if !t.is_finite() || t <= 0.0 {
            return from;
        }
        if t >= 1.0 {
            return to;
        }
        let eased = t * t * (3.0 - 2.0 * t);
        let m_from = 1_000_000.0_f64 / f64::from(from.kelvin);
        let m_to = 1_000_000.0_f64 / f64::from(to.kelvin);
        let mired = (m_to - m_from).mul_add(f64::from(eased), m_from);
        let min_k = from.kelvin.min(to.kelvin);
        let max_k = from.kelvin.max(to.kelvin);
        let kelvin = (1_000_000.0_f64 / mired)
            .round()
            .clamp(f64::from(min_k), f64::from(max_k)) as u16;
        let min_b = from.brightness.min(to.brightness);
        let max_b = from.brightness.max(to.brightness);
        let brightness = (to.brightness - from.brightness)
            .mul_add(eased, from.brightness)
            .clamp(min_b, max_b);
        Self { kelvin, brightness }
    }
}

/// Built-in scientifically grounded presets plus a custom user tone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Preset {
    Day,
    Soft,
    Evening,
    Night,
    LateNight,
    Custom(Tone),
}

impl Preset {
    #[must_use]
    pub const fn tone(self) -> Tone {
        match self {
            Self::Day => Tone::DAY,
            Self::Soft => Tone::SOFT,
            Self::Evening => Tone::EVENING,
            Self::Night => Tone::NIGHT,
            Self::LateNight => Tone::LATE_NIGHT,
            Self::Custom(tone) => tone,
        }
    }
}
