//! Issue: forced termination leaves display gamma tinted with no recovery command.
//! Root cause: no `--reset` CLI mode existed to write identity ramps to all displays.
//! Fixed in: fix/first-run-window (adds `ezeyes --reset`).

use ezeyes::startup::reset_displays;
use ezeyes_core::Ramp;
use ezeyes_core::testing::FakeGamma;

#[test]
fn q0012_reset_applies_identity() {
    let tinted = Ramp::new(vec![0, 50000], vec![0, 30000], vec![0, 10000]);
    let Ok(tinted) = tinted else {
        panic!("valid test ramp");
    };
    let mut gamma = FakeGamma::with_ramps(vec![(2, tinted.clone()), (1, tinted)]);

    let count = reset_displays(&mut gamma, 2);
    assert_eq!(count, Ok(2));

    let identity = Ramp::identity(2);
    assert_eq!(gamma.ramp(1), Some(&identity));
    assert_eq!(gamma.ramp(2), Some(&identity));
    assert_eq!(gamma.applied.len(), 2);
}
