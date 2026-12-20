/// Failures a gamma backend reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Display id is not currently connected.
    NoDisplay,
    /// Ramp length does not match the display.
    BadRamp,
    /// The platform cannot control gamma.
    Unsupported,
}

/// Per-channel 16-bit lookup tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ramp {
    pub r: Vec<u16>,
    pub g: Vec<u16>,
    pub b: Vec<u16>,
}

impl Ramp {
    /// Linear ramp that leaves the display unchanged. Lengths below 2 are clamped to 2.
    #[must_use]
    pub fn identity(len: usize) -> Self {
        let len = len.max(2);
        let last = (len - 1) as u64;
        let ch: Vec<u16> = (0..len as u64)
            .map(|i| u16::try_from(i * u64::from(u16::MAX) / last).unwrap_or(u16::MAX))
            .collect();
        Self {
            r: ch.clone(),
            g: ch.clone(),
            b: ch,
        }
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
