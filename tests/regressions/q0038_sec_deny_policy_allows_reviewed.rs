//! Security finding SEC-012: `cargo deny --locked check` failed on transitive BSL-1.0
//! (`clipboard-win`, `error-code`) and MPL-2.0 (`option-ext`) licenses.
//! Verifies `deny.toml` explicitly documents and allows both reviewed licenses.

use std::fs;
use std::path::Path;

#[test]
fn q0038_sec_deny_policy_allows_reviewed() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../deny.toml");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read deny.toml: {e}"));
    assert!(src.contains("\"BSL-1.0\""), "deny.toml must allow BSL-1.0");
    assert!(src.contains("\"MPL-2.0\""), "deny.toml must allow MPL-2.0");
}
