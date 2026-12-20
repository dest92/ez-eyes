//! Security finding SEC-005: `monitor_enum_proc` lacked `# Safety` doc and `catch_unwind`.
//! OS callback is driven by Win32 `EnumDisplayMonitors`; this test enforces the contract.

use std::fs;
use std::path::Path;

#[test]
fn q0027_sec_monitor_enum_safety_guard() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/ezeyes-platform/src/windows_gdi.rs");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read windows_gdi.rs: {e}"));
    let Some(idx) = src.find("unsafe extern \"system\" fn monitor_enum_proc") else {
        panic!("monitor_enum_proc not found");
    };
    let before = src.get(..idx).unwrap_or("");
    let doc_start = before.len().saturating_sub(400);
    let doc_window = before.get(doc_start..).unwrap_or("");
    let after_end = src.len().min(idx + 1500);
    let body_window = src.get(idx..after_end).unwrap_or("");
    assert!(
        doc_window.contains("# Safety"),
        "monitor_enum_proc must have a `# Safety` doc comment"
    );
    assert!(
        body_window.contains("catch_unwind"),
        "monitor_enum_proc must guard its body with catch_unwind"
    );
}
