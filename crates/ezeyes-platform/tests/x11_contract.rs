//! Opt-in X11 XRandR hardware contract test.

#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs display"]
fn x11_contract() -> Result<(), String> {
    use ezeyes_core::{Gamma, Ramp, testing::contract};
    use ezeyes_platform::x11::X11Gamma;

    let mut backend = X11Gamma::connect().map_err(|e| format!("connect: {e:?}"))?;
    let ids = backend
        .displays()
        .map_err(|e| format!("displays: {e:?}"))?;
    let id = *ids.first().ok_or("no active CRTC found")?;
    let len = backend
        .gamma_size(id)
        .map_err(|e| format!("gamma_size: {e:?}"))?;
    let original = backend
        .read_ramp(id)
        .map_err(|e| format!("initial read_ramp: {e:?}"))?;

    contract(&mut backend, len)?;

    let after_contract = backend
        .read_ramp(id)
        .map_err(|e| format!("post-contract read_ramp: {e:?}"))?;
    if after_contract != original {
        return Err("contract did not restore original ramp".into());
    }

    let dim_b = original.b().iter().map(|v| v / 2).collect();
    let dimmed = Ramp::new(original.r().to_vec(), original.g().to_vec(), dim_b)
        .map_err(|e| format!("build dimmed ramp: {e:?}"))?;
    backend
        .apply(id, &dimmed)
        .map_err(|e| format!("apply dimmed: {e:?}"))?;
    backend
        .restore(id)
        .map_err(|e| format!("first restore: {e:?}"))?;
    backend
        .restore(id)
        .map_err(|e| format!("second restore: {e:?}"))?;
    let restored = backend
        .read_ramp(id)
        .map_err(|e| format!("restored read_ramp: {e:?}"))?;
    if restored != original {
        return Err("repeated restore did not match captured original ramp".into());
    }

    backend
        .apply(id, &dimmed)
        .map_err(|e| format!("apply before drop: {e:?}"))?;
    drop(backend);
    Ok(())
}
