//! Harness finding t0001: a display id of `u32::MAX` must not overflow the contract test.

use ezeyes_core::testing::{FakeGamma, contract};

#[test]
fn contract_accepts_max_display_id() -> Result<(), String> {
    contract(&mut FakeGamma::new(&[u32::MAX], 4), 4)
}
