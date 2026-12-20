//! Opt-in hardware tests for the Wayland (`wlr-gamma-control-unstable-v1`) backend.

#![cfg(target_os = "linux")]

use ezeyes_core::{Error, Gamma, Ramp, testing};
use ezeyes_platform::wayland::WaylandGamma;

#[test]
#[ignore = "needs display"]
fn wayland_unsupported_compositor_reports_unsupported() {
    assert!(matches!(WaylandGamma::connect(), Err(Error::Unsupported)));
}

#[test]
#[ignore = "needs display"]
fn wayland_contract_on_wlroots() -> Result<(), String> {
    let mut backend = WaylandGamma::connect().map_err(|e| format!("{e:?}"))?;
    // Common wlroots default LUT size; replace with negotiated size per hardware run.
    testing::contract(&mut backend, 256)
}

#[test]
#[ignore = "needs display"]
fn wayland_restore_on_drop() -> Result<(), Error> {
    let mut backend = WaylandGamma::connect()?;
    let ids = backend.displays()?;
    let Some(&id) = ids.first() else {
        return Err(Error::NoDisplay);
    };
    backend.apply(id, &Ramp::identity(256))?;
    drop(backend);
    Ok(())
}
