//! Security finding SEC-006: `unlock_gamma_range` did not check `reg.exe` exit status.
//! Verifies the pure exit-code seam reports success only on exit code `0`.

use ezeyes_core::Error;
use ezeyes_platform::check_exit_code;

#[test]
fn q0026_sec_unlock_checks_exit_code() {
    assert_eq!(check_exit_code(0), Ok(()));
    assert_eq!(check_exit_code(1), Err(Error::Unsupported));
    assert_eq!(check_exit_code(5), Err(Error::Unsupported));
    assert_eq!(check_exit_code(u32::MAX), Err(Error::Unsupported));
}
