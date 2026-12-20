//! Security finding SEC-004: `single-instance v0.3.3` used unqualified Windows mutex,
//! global Linux abstract socket, and relative CWD lock path on macOS.
//! Verifies the native replacement scopes names to the user session / runtime dir.

use ezeyes_platform::{WINDOWS_SINGLE_INSTANCE_NAME, unix_lock_path};
use std::path::Path;

#[test]
fn q0036_sec_single_instance_scoped() {
    assert!(
        WINDOWS_SINGLE_INSTANCE_NAME.starts_with("Local\\"),
        "Windows mutex must be session-scoped with Local\\"
    );

    let fallback = Path::new("/tmp");
    let from_xdg = unix_lock_path(Some("/run/user/1000"), Some("/home/alice"), fallback);
    assert_eq!(from_xdg, Path::new("/run/user/1000/ezeyes.lock"));
    assert!(from_xdg.to_string_lossy().starts_with('/'));

    let from_home = unix_lock_path(None, Some("/home/alice"), fallback);
    assert_eq!(
        from_home,
        Path::new("/home/alice/.cache/ezeyes/ezeyes.lock")
    );
    assert!(from_home.to_string_lossy().starts_with('/'));

    let from_fallback = unix_lock_path(None, None, fallback);
    assert_eq!(from_fallback, Path::new("/tmp/ezeyes.lock"));
    assert!(from_fallback.to_string_lossy().starts_with('/'));
}
