//! Deterministic test support, compiled only with the `testing` feature.

use crate::{Clock, Error, Gamma, Ramp};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Duration;

/// Clock that only moves when told to and saturates at `Duration::MAX`.
#[derive(Debug, Default)]
pub struct FakeClock(Cell<Duration>);

impl FakeClock {
    #[must_use]
    pub fn at(secs: u64) -> Self {
        Self(Cell::new(Duration::from_secs(secs)))
    }

    pub fn advance(&self, by: Duration) {
        self.0.set(self.0.get().saturating_add(by));
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Duration {
        self.0.get()
    }
}

/// In-memory backend that records every applied ramp, in order.
#[derive(Debug)]
pub struct FakeGamma {
    displays: BTreeMap<u32, (Ramp, Ramp)>,
    max_deviation: Option<u16>,
    pub applied: Vec<(u32, Ramp)>,
    pub restored: Vec<u32>,
}

impl FakeGamma {
    #[must_use]
    pub fn new(ids: &[u32], len: usize) -> Self {
        Self::with_ramps(ids.iter().map(|&id| (id, Ramp::identity(len))))
    }

    /// Start with the specified original calibration for each display.
    #[must_use]
    pub fn with_ramps(ramps: impl IntoIterator<Item = (u32, Ramp)>) -> Self {
        Self {
            displays: ramps
                .into_iter()
                .map(|(id, ramp)| (id, (ramp.clone(), ramp)))
                .collect(),
            max_deviation: None,
            applied: Vec::new(),
            restored: Vec::new(),
        }
    }

    /// Rejects ramps whose end-of-channel value drops more than `max_dev` below `u16::MAX`
    /// (mimics stock Windows `SetDeviceGammaRamp` rejection without `GdiIccGammaRange`).
    #[must_use]
    pub fn with_max_deviation(mut self, max_dev: u16) -> Self {
        self.max_deviation = Some(max_dev);
        self
    }

    /// Ramp currently active on a display.
    #[must_use]
    pub fn ramp(&self, id: u32) -> Option<&Ramp> {
        self.displays.get(&id).map(|(_, current)| current)
    }
}

impl Gamma for FakeGamma {
    fn displays(&mut self) -> Result<Vec<u32>, Error> {
        Ok(self.displays.keys().copied().collect())
    }

    fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error> {
        let (_, current) = self.displays.get_mut(&id).ok_or(Error::NoDisplay)?;
        if [ramp.r().len(), ramp.g().len(), ramp.b().len()] != [current.len(); 3] {
            return Err(Error::BadRamp);
        }
        if let Some(max_dev) = self.max_deviation {
            let min_end = [ramp.r().last(), ramp.g().last(), ramp.b().last()]
                .into_iter()
                .flatten()
                .copied()
                .min()
                .unwrap_or(u16::MAX);
            if u16::MAX.saturating_sub(min_end) > max_dev {
                return Err(Error::Unsupported);
            }
        }
        *current = ramp.clone();
        self.applied.push((id, ramp.clone()));
        Ok(())
    }

    fn restore(&mut self, id: u32) -> Result<(), Error> {
        let (original, current) = self.displays.get_mut(&id).ok_or(Error::NoDisplay)?;
        current.clone_from(original);
        self.restored.push(id);
        Ok(())
    }
}

/// Contract every `Gamma` backend must pass. `len` is the expected ramp length
/// for the first enumerated display on the test session.
///
/// # Errors
/// Returns a description of the first violated rule.
pub fn contract(g: &mut impl Gamma, len: usize) -> Result<(), String> {
    let ids = g.displays().map_err(|e| format!("displays: {e:?}"))?;
    let id = *ids.first().ok_or("no display to test")?;
    if ids
        .iter()
        .enumerate()
        .any(|(i, d)| ids.iter().skip(i + 1).any(|o| o == d))
    {
        return Err("displays() returned duplicate ids".into());
    }
    let base = Ramp::identity(len);
    let dim_b = base.b().iter().map(|v| v / 2).collect();
    let dim = Ramp::from_raw_for_test(base.r().to_vec(), base.g().to_vec(), dim_b);
    let applied = g.apply(id, &dim);
    let restored = g.restore(id);
    restored.map_err(|e| format!("restore: {e:?}"))?;
    applied.map_err(|e| format!("apply: {e:?}"))?;
    g.restore(id)
        .map_err(|e| format!("restore not idempotent: {e:?}"))?;
    let missing = (0..=u32::MAX)
        .find(|candidate| !ids.contains(candidate))
        .ok_or("no unused display id")?;
    if g.apply(missing, &dim) != Err(Error::NoDisplay) {
        g.restore(missing)
            .map_err(|e| format!("restore after unknown display apply: {e:?}"))?;
        return Err("unknown id must yield NoDisplay".into());
    }
    if g.restore(missing) != Err(Error::NoDisplay) {
        return Err("restore of unknown id must yield NoDisplay".into());
    }
    let wrong = if len == 2 { 3 } else { 2 };
    let rejected = g.apply(id, &Ramp::identity(wrong));
    g.restore(id)
        .map_err(|e| format!("restore after invalid apply: {e:?}"))?;
    if rejected != Err(Error::BadRamp) {
        return Err("wrong length must yield BadRamp".into());
    }
    let base = Ramp::identity(len);
    let mut short_b = base.b().to_vec();
    let _ = short_b.pop();
    let ragged = Ramp::from_raw_for_test(base.r().to_vec(), base.g().to_vec(), short_b);
    let rejected = g.apply(id, &ragged);
    g.restore(id)
        .map_err(|e| format!("restore after ragged apply: {e:?}"))?;
    if rejected != Err(Error::BadRamp) {
        return Err("ragged channels must yield BadRamp".into());
    }
    Ok(())
}
