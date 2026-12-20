//! Example eval. Issue t0000: a rejected apply must not change the active ramp,
//! so restore after a failure returns the display to its original state.

use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{Clock, Error, Gamma, Ramp};
use std::time::Duration;

#[test]
fn failed_apply_leaves_ramp_untouched() -> Result<(), Error> {
    let clock = FakeClock::at(100);
    let mut original = Ramp::identity(4);
    original.g.iter_mut().for_each(|v| *v /= 2);
    let mut g = FakeGamma::with_ramps([(1, original.clone()), (2, Ramp::identity(5))]);
    let filtered = Ramp::identity(4);
    g.apply(1, &filtered)?;
    clock.advance(Duration::from_secs(1));
    assert_eq!(clock.now(), Duration::from_secs(101));

    let mut bad = filtered.clone();
    let _ = bad.b.pop();
    assert_eq!(g.apply(1, &bad), Err(Error::BadRamp));
    assert_eq!(g.ramp(1), Some(&filtered));
    assert_eq!(g.applied, vec![(1, filtered)]);

    g.restore(1)?;
    g.restore(1)?;
    assert_eq!(g.ramp(1), Some(&original));
    assert_eq!(g.ramp(2), Some(&Ramp::identity(5)));
    assert_eq!(g.restored, vec![1, 1]);
    Ok(())
}
