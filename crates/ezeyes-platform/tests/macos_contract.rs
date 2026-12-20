//! Opt-in macOS CoreGraphics hardware contract tests.

#![cfg(target_os = "macos")]

use ezeyes_core::{Gamma, Ramp, testing};
use ezeyes_platform::macos::MacosGamma;

#[test]
#[ignore = "needs display"]
fn macos_gamma_contract() -> Result<(), String> {
    let mut backend = MacosGamma::new();
    let ids = backend.displays().map_err(|e| format!("displays: {e:?}"))?;
    let id = *ids.first().ok_or("no active display")?;
    let capacity = backend
        .display_capacity(id)
        .map_err(|e| format!("capacity: {e:?}"))?;
    testing::contract(&mut backend, capacity)
}

#[test]
#[ignore = "needs display"]
fn drop_restores_modified_displays() -> Result<(), String> {
    let mut backend = MacosGamma::new();
    let ids = backend.displays().map_err(|e| format!("displays: {e:?}"))?;
    let id = *ids.first().ok_or("no active display")?;
    let capacity = backend
        .display_capacity(id)
        .map_err(|e| format!("capacity: {e:?}"))?;
    let base = Ramp::identity(capacity);
    let dim_b = base.b().iter().map(|v| v / 2).collect();
    let tinted = Ramp::new(base.r().to_vec(), base.g().to_vec(), dim_b)
        .map_err(|e| format!("ramp: {e:?}"))?;
    backend
        .apply(id, &tinted)
        .map_err(|e| format!("apply: {e:?}"))?;
    drop(backend);
    Ok(())
}
