//! Opt-in Windows hardware tests. Excluded from default CI runs.
//!
//! Run explicitly on a Windows machine with an SDR display:
//! `cargo test --locked -p ezeyes-platform --test windows_hw -- --ignored --test-threads=1`

#![cfg(target_os = "windows")]

use ezeyes_core::{Gamma, Ramp, testing};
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

/// Applies a mild blue-channel reduction (~10%) that passes stock Windows GDI
/// heuristics without the `GdiIccGammaRange` registry unlock, then restores.
#[test]
#[ignore = "needs display"]
fn mild_ramp_roundtrip_restores_original() -> Result<(), String> {
    let mut backend = WindowsGamma::new();
    let ids = backend.displays().map_err(|e| format!("displays: {e:?}"))?;
    let id = *ids.first().ok_or("no display to test")?;

    let mut mild = Ramp::identity(GDI_RAMP_LEN);
    mild.b.iter_mut().for_each(|v| *v = (*v / 10) * 9);

    let applied = backend.apply(id, &mild);
    let restored = backend.restore(id);
    restored.map_err(|e| format!("restore: {e:?}"))?;
    applied.map_err(|e| format!("apply mild ramp: {e:?}"))?;
    backend
        .restore(id)
        .map_err(|e| format!("idempotent restore: {e:?}"))?;
    Ok(())
}
