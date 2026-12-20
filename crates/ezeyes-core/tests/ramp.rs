#[cfg(feature = "testing")]
use ezeyes_core::Gamma;
use ezeyes_core::Ramp;
#[cfg(feature = "testing")]
use ezeyes_core::testing::{FakeGamma, contract};
use proptest::prelude::*;
use proptest::test_runner::{RngAlgorithm, RngSeed};

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_algorithm: RngAlgorithm::ChaCha,
        rng_seed: RngSeed::Fixed(42),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    /// Identity ramps span the full range and never decrease, for any length.
    #[test]
    fn identity_is_monotonic_and_full_range(len in 2usize..4096) {
        let r = Ramp::identity(len);
        prop_assert_eq!(r.len(), len);
        prop_assert_eq!(r.r().first().copied(), Some(0));
        prop_assert_eq!(r.r().last().copied(), Some(u16::MAX));
        prop_assert!(r.r().is_sorted());
        prop_assert_eq!(r.r(), r.g());
        prop_assert_eq!(r.g(), r.b());
    }
}

#[test]
fn identity_snapshot() {
    insta::assert_debug_snapshot!(Ramp::identity(5));
}

#[test]
#[cfg(feature = "testing")]
fn fake_backend_passes_contract() -> Result<(), String> {
    contract(&mut FakeGamma::new(&[7, 9], 256), 256)
}

#[test]
#[cfg(feature = "testing")]
fn fake_records_applied_ramps_in_order() -> Result<(), ezeyes_core::Error> {
    let mut g = FakeGamma::new(&[1], 4);
    let a = Ramp::identity(4);
    let g_half = a.g().iter().map(|v| v / 2).collect();
    let b = Ramp::new(a.r().to_vec(), g_half, a.b().to_vec())?;
    g.apply(1, &a)?;
    g.apply(1, &b)?;
    assert_eq!(g.applied, vec![(1, a), (1, b.clone())]);
    assert_eq!(g.ramp(1), Some(&b));
    Ok(())
}
