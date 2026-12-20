//! Security finding SEC-001: unqualified `reg.exe` passed to `ShellExecuteW("runas")`.
//! Verifies the pure path seam resolves an absolute system path and rejects bad input.

use ezeyes_core::Error;
use ezeyes_platform::format_reg_exe_path;

#[test]
fn q0025_sec_unlock_system_path() {
    assert_eq!(
        format_reg_exe_path(r"C:\Windows\System32"),
        Ok(r"C:\Windows\System32\reg.exe".to_string())
    );
    assert_eq!(
        format_reg_exe_path(r"C:\Windows\System32\"),
        Ok(r"C:\Windows\System32\reg.exe".to_string())
    );
    assert_eq!(format_reg_exe_path(""), Err(Error::Unsupported));
    assert_eq!(
        format_reg_exe_path("C:\\Windows\\System32\0evil"),
        Err(Error::Unsupported)
    );
}
