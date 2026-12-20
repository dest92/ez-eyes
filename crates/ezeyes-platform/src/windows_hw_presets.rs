//! Opt-in Windows hardware eval `q0019`: verifies every preset either applies
//! directly or degrades to a non-identity accepted blend on a real SDR display,
//! then restores and verifies exact native readback against the baseline.

use crate::windows::{WindowsGamma, ramp_to_raw};
use crate::windows_gdi::{self, GDI_RAMP_LEN};
use ezeyes_core::{Clock, Engine, EngineError, Error, Gamma, Preset, Ramp, Tone};
use std::time::Duration;

struct ZeroClock;

impl Clock for ZeroClock {
    fn now(&self) -> Duration {
        Duration::ZERO
    }
}

fn is_unsupported(err: &EngineError) -> bool {
    matches!(
        err,
        EngineError::Backend {
            source: Error::Unsupported,
            ..
        } | EngineError::PartialApply {
            source: Error::Unsupported,
            ..
        }
    )
}

fn apply_or_degrade(
    engine: &mut Engine<WindowsGamma, ZeroClock>,
    target: Tone,
) -> Result<(Tone, bool), String> {
    let g = engine
        .submit(target)
        .map_err(|e| format!("submit: {e:?}"))?;
    match engine.apply_if_current(g, target) {
        Ok(_) => return Ok((target, false)),
        Err(err) if is_unsupported(&err) && target != Tone::DAY => {}
        Err(err) => return Err(format!("apply failed: {err:?}")),
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    let mut best: Option<Tone> = None;
    for _ in 0..6 {
        let mid = f32::midpoint(lo, hi);
        let candidate = Tone::interpolate(Tone::DAY, target, mid);
        match engine.apply_if_current(g, candidate) {
            Ok(_) => {
                best = Some(candidate);
                lo = mid;
            }
            Err(err) if is_unsupported(&err) => hi = mid,
            Err(err) => return Err(format!("fallback failed: {err:?}")),
        }
    }
    best.map(|tone| (tone, true))
        .ok_or_else(|| format!("preset {target:?} had no accepted non-identity blend"))
}

fn check_presets(
    engine: &mut Engine<WindowsGamma, ZeroClock>,
    device: &str,
    identity_raw: &windows_gdi::RawRamp,
) -> Result<(), String> {
    for preset in [
        Preset::Day,
        Preset::Soft,
        Preset::Evening,
        Preset::Night,
        Preset::LateNight,
    ] {
        let (effective, limited) = apply_or_degrade(engine, preset.tone())?;
        if preset != Preset::Day && effective == Tone::DAY {
            return Err(format!("{preset:?} silently degraded to identity"));
        }
        let read = windows_gdi::get_gamma_ramp(device)
            .map_err(|e| format!("readback after {preset:?}: {e:?}"))?;
        if preset != Preset::Day && &read == identity_raw && !limited {
            return Err(format!("{preset:?} reported applied but remained identity"));
        }
    }
    Ok(())
}

#[test]
#[ignore = "needs display"]
fn q0019_presets_apply_on_real_display() -> Result<(), String> {
    let mut probe = WindowsGamma::new();
    let ids = probe.displays().map_err(|e| format!("displays: {e:?}"))?;
    let id = *ids.first().ok_or("no display to test")?;
    let device = probe
        .displays
        .get(&id)
        .ok_or("missing display state")?
        .device
        .clone();
    let baseline =
        windows_gdi::get_gamma_ramp(&device).map_err(|e| format!("baseline read: {e:?}"))?;
    let identity_raw =
        ramp_to_raw(&Ramp::identity(GDI_RAMP_LEN)).map_err(|e| format!("identity raw: {e:?}"))?;

    let mut engine =
        Engine::new(probe, ZeroClock, GDI_RAMP_LEN).map_err(|e| format!("engine new: {e:?}"))?;
    let outcome = check_presets(&mut engine, &device, &identity_raw);

    let restored = engine.restore_all();
    let after = windows_gdi::get_gamma_ramp(&device);
    restored.map_err(|e| format!("restore_all: {e:?}"))?;
    outcome?;
    let read_after = after.map_err(|e| format!("readback after restore: {e:?}"))?;
    if read_after != baseline {
        return Err("readback after restore did not match baseline".into());
    }
    Ok(())
}
