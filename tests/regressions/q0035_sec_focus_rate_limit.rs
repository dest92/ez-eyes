//! Security finding SEC-007: `FocusEvent::create` ignored `ERROR_ALREADY_EXISTS` and
//! `spawn_focus_listener` had no rate limit against wakeup spam.

use ezeyes::startup::{FOCUS_MIN_INTERVAL, should_emit_focus};
use std::fs;
use std::path::Path;
use std::time::Duration;

#[test]
fn q0035_sec_focus_rate_limit() {
    let t0 = Duration::from_secs(10);
    assert!(should_emit_focus(None, t0, FOCUS_MIN_INTERVAL));
    assert!(!should_emit_focus(
        Some(t0),
        t0 + Duration::from_millis(100),
        FOCUS_MIN_INTERVAL
    ));
    assert!(!should_emit_focus(
        Some(t0),
        t0 + Duration::from_millis(499),
        FOCUS_MIN_INTERVAL
    ));
    assert!(should_emit_focus(
        Some(t0),
        t0 + FOCUS_MIN_INTERVAL,
        FOCUS_MIN_INTERVAL
    ));

    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/ezeyes-platform/src/windows_gdi.rs");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read windows_gdi.rs: {e}"));
    assert!(
        src.contains("ERROR_ALREADY_EXISTS"),
        "FocusEvent::create must check ERROR_ALREADY_EXISTS"
    );
}
