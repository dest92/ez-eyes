//! Opt-in Windows hardware tests. Excluded from default CI runs.
//!
//! Run explicitly on a Windows machine with an SDR display:
//! `cargo test --locked -p ezeyes-platform --test windows_hw -- --ignored --test-threads=1`
//!
//! Native `GetDeviceGammaRamp` readback verification for stock Windows lives in
//! `ezeyes_platform::windows::tests::mild_ramp_roundtrip_restores_original` to
//! keep `windows_gdi` private and avoid exposing a public readback API.

#![cfg(target_os = "windows")]

use ezeyes_core::testing;
use ezeyes_platform::WindowsGamma;

const GDI_RAMP_LEN: usize = 256;

/// Stock Windows enforces a ~3400 K heuristic in `SetDeviceGammaRamp` that may
/// reject `testing::contract`'s `dim.b /= 2` ramp with `Error::Unsupported`
/// unless `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ICM\GdiIccGammaRange`
/// is set to `REG_DWORD 256` (admin + reboot; never modified by ezeyes).
#[test]
#[ignore = "needs display"]
fn contract_passes() -> Result<(), String> {
    let mut backend = WindowsGamma::new();
    testing::contract(&mut backend, GDI_RAMP_LEN)
}
