//! Review finding R04: `Ramp::new` must reject ragged channels and lengths below 2.

use ezeyes_core::{Error, Ramp};

#[test]
fn q0004_ramp_rejects_ragged_channels() {
    assert_eq!(Ramp::new(vec![], vec![], vec![]), Err(Error::BadRamp));
    assert_eq!(Ramp::new(vec![0], vec![0], vec![0]), Err(Error::BadRamp));
    assert_eq!(
        Ramp::new(vec![0, u16::MAX], vec![0], vec![0, u16::MAX]),
        Err(Error::BadRamp)
    );
    assert_eq!(
        Ramp::new(vec![0, u16::MAX], vec![0, u16::MAX], vec![0]),
        Err(Error::BadRamp)
    );
    assert_eq!(
        Ramp::new(vec![0], vec![0, u16::MAX], vec![0, u16::MAX]),
        Err(Error::BadRamp)
    );
}
