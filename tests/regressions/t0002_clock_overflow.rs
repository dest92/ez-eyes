//! Harness finding t0002: advancing fake time must not overflow.

use ezeyes_core::Clock;
use ezeyes_core::testing::FakeClock;
use std::time::Duration;

#[test]
fn fake_clock_saturates_at_maximum() {
    let clock = FakeClock::at(u64::MAX);
    clock.advance(Duration::from_secs(1));
    assert_eq!(clock.now(), Duration::MAX);
}
