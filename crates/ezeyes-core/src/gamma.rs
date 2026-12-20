use crate::preset::Tone;

/// Failures a gamma backend reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Display id is not currently connected.
    NoDisplay,
    /// Ramp length is invalid or does not match the display.
    BadRamp,
    /// The platform cannot control gamma.
    Unsupported,
}

/// Validated per-channel 16-bit lookup tables (equal channel lengths, at least 2 entries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ramp {
    r: Vec<u16>,
    g: Vec<u16>,
    b: Vec<u16>,
}

impl Ramp {
    /// Constructs a validated ramp whose channels all share the same length `>= 2`.
    ///
    /// # Errors
    /// Returns [`Error::BadRamp`] if the channels differ in length or length is below 2.
    pub fn new(r: Vec<u16>, g: Vec<u16>, b: Vec<u16>) -> Result<Self, Error> {
        if r.len() < 2 || r.len() != g.len() || r.len() != b.len() {
            return Err(Error::BadRamp);
        }
        Ok(Self { r, g, b })
    }

    /// Linear ramp that leaves the display unchanged. Lengths below 2 are clamped to 2.
    #[must_use]
    pub fn identity(len: usize) -> Self {
        let len = len.max(2);
        let ch = linear_channel(len, 1.0);
        Self {
            r: ch.clone(),
            g: ch.clone(),
            b: ch,
        }
    }

    /// Builds a gamma ramp for the given [`Tone`] and table length.
    ///
    /// `Tone::DAY` produces the exact same values as [`Ramp::identity`].
    ///
    /// # Errors
    /// Returns [`Error::BadRamp`] if `len < 2`.
    pub fn from_tone(tone: Tone, len: usize) -> Result<Self, Error> {
        if len < 2 {
            return Err(Error::BadRamp);
        }
        if tone == Tone::DAY {
            return Ok(Self::identity(len));
        }
        let mult = tone.rgb_multipliers();
        Ok(Self {
            r: linear_channel(len, mult[0]),
            g: linear_channel(len, mult[1]),
            b: linear_channel(len, mult[2]),
        })
    }

    /// Test-only constructor allowing invalid/ragged ramps to verify backend rejection.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn from_raw_for_test(r: Vec<u16>, g: Vec<u16>, b: Vec<u16>) -> Self {
        Self { r, g, b }
    }

    #[must_use]
    pub fn r(&self) -> &[u16] {
        &self.r
    }

    #[must_use]
    pub fn g(&self) -> &[u16] {
        &self.g
    }

    #[must_use]
    pub fn b(&self) -> &[u16] {
        &self.b
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.r.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.r.is_empty()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "values are clamped to 0..=u16::MAX before converting to u16"
)]
fn linear_channel(len: usize, scale: f32) -> Vec<u16> {
    let last = (len - 1) as u64;
    if (scale - 1.0).abs() == 0.0 {
        return (0..len as u64)
            .map(|i| u16::try_from(i * u64::from(u16::MAX) / last).unwrap_or(u16::MAX))
            .collect();
    }
    let last_f = last as f64;
    let max_f = f64::from(u16::MAX) * f64::from(scale);
    (0..len as u64)
        .map(|i| {
            let val = (i as f64 / last_f * max_f)
                .round()
                .clamp(0.0, f64::from(u16::MAX));
            val as u16
        })
        .collect()
}

/// Port implemented by every real backend and by the fake.
///
/// Contract (see docs/testing.md): the first `apply` on a display captures its original
/// ramp; `restore` puts it back and is idempotent; unknown ids yield `NoDisplay`.
pub trait Gamma {
    /// Connected display ids.
    ///
    /// # Errors
    /// `Unsupported` when the platform cannot control gamma.
    fn displays(&mut self) -> Result<Vec<u32>, Error>;
    /// # Errors
    /// `NoDisplay` for unknown ids, `BadRamp` for a wrong length.
    fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error>;
    /// # Errors
    /// `NoDisplay` for unknown ids.
    fn restore(&mut self, id: u32) -> Result<(), Error>;
}
