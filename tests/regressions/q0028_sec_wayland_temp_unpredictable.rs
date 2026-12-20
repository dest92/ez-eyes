//! Security finding SEC-002: Wayland `write_temp_fd` created predictable temp filenames.
//! Verifies the pure temp-name seam generates unpredictable, safe filenames.

use ezeyes_platform::temp_file_name;

#[test]
fn q0028_sec_wayland_temp_unpredictable() {
    let a = temp_file_name("ezeyes-gamma", 1);
    let b = temp_file_name("ezeyes-gamma", 1);
    assert_ne!(a, b, "consecutive temp names with same seq must differ");
    for name in [&a, &b] {
        assert!(name.starts_with("ezeyes-gamma-"));
        assert!(!name.contains('/'));
        assert!(!name.contains('\\'));
        assert!(!name.contains(".."));
        assert!(
            name.len() >= "ezeyes-gamma-".len() + 16,
            "temp name {name:?} must include a random hex suffix"
        );
    }
}
