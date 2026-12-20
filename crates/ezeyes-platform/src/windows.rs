//! Safe Windows gamma backend implementing `ezeyes_core::Gamma`.

use std::collections::{BTreeMap, BTreeSet};

use ezeyes_core::{Error, Gamma, Ramp};

use crate::windows_gdi::{self, GDI_RAMP_LEN, RawRamp};

pub(crate) struct DisplayState {
    pub(crate) device: String,
    original: Option<RawRamp>,
}

/// Windows SDR gamma backend backed by Win32 GDI `SetDeviceGammaRamp`.
#[derive(Default)]
pub struct WindowsGamma {
    pub(crate) displays: BTreeMap<u32, DisplayState>,
    next_id: u32,
}

impl WindowsGamma {
    /// Creates an empty backend. Call `displays()` before `apply()` or `restore()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Drop for WindowsGamma {
    fn drop(&mut self) {
        for state in self.displays.values() {
            if let Some(original) = &state.original {
                let _ = windows_gdi::set_gamma_ramp(&state.device, original);
            }
        }
    }
}

pub(crate) fn ramp_to_raw(ramp: &Ramp) -> Result<RawRamp, Error> {
    if [ramp.r().len(), ramp.g().len(), ramp.b().len()] != [GDI_RAMP_LEN; 3] {
        return Err(Error::BadRamp);
    }
    let r: [u16; GDI_RAMP_LEN] = ramp.r().try_into().map_err(|_| Error::BadRamp)?;
    let g: [u16; GDI_RAMP_LEN] = ramp.g().try_into().map_err(|_| Error::BadRamp)?;
    let b: [u16; GDI_RAMP_LEN] = ramp.b().try_into().map_err(|_| Error::BadRamp)?;
    Ok([r, g, b])
}

#[cfg(test)]
fn raw_to_ramp(raw: &RawRamp) -> Result<Ramp, Error> {
    let [r, g, b] = raw;
    Ramp::new(r.to_vec(), g.to_vec(), b.to_vec())
}

fn alloc_id(displays: &BTreeMap<u32, DisplayState>, next_id: &mut u32) -> Option<u32> {
    for _ in 0..=u32::MAX {
        let candidate = *next_id;
        *next_id = next_id.wrapping_add(1);
        if !displays.contains_key(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn sync_displays(
    displays: &mut BTreeMap<u32, DisplayState>,
    next_id: &mut u32,
    names: &[String],
) -> Vec<u32> {
    let connected: BTreeSet<&str> = names.iter().map(String::as_str).collect();
    displays.retain(|_, state| connected.contains(state.device.as_str()));

    for name in connected {
        if displays.values().any(|state| state.device == name) {
            continue;
        }
        if let Some(id) = alloc_id(displays, next_id) {
            displays.insert(
                id,
                DisplayState {
                    device: name.to_owned(),
                    original: None,
                },
            );
        }
    }

    displays.keys().copied().collect()
}

impl Gamma for WindowsGamma {
    fn displays(&mut self) -> Result<Vec<u32>, Error> {
        let names = windows_gdi::enum_display_names()?;
        Ok(sync_displays(&mut self.displays, &mut self.next_id, &names))
    }

    fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error> {
        let state = self.displays.get_mut(&id).ok_or(Error::NoDisplay)?;
        let raw = ramp_to_raw(ramp)?;
        if state.original.is_none() {
            let baseline = windows_gdi::get_gamma_ramp(&state.device)?;
            state.original = Some(baseline);
        }
        windows_gdi::set_gamma_ramp(&state.device, &raw)
    }

    fn restore(&mut self, id: u32) -> Result<(), Error> {
        let state = self.displays.get(&id).ok_or(Error::NoDisplay)?;
        if let Some(original) = &state.original {
            windows_gdi::set_gamma_ramp(&state.device, original)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_ids_assign_unique_stable() {
        let mut displays = BTreeMap::new();
        let mut next_id = 0;

        let first = sync_displays(
            &mut displays,
            &mut next_id,
            &[
                r"\\.\DISPLAY2".to_owned(),
                r"\\.\DISPLAY1".to_owned(),
                r"\\.\DISPLAY2".to_owned(),
            ],
        );
        assert_eq!(first.len(), 2);
        let id_d1 = displays
            .iter()
            .find(|(_, s)| s.device == r"\\.\DISPLAY1")
            .map(|(id, _)| *id);
        let id_d2 = displays
            .iter()
            .find(|(_, s)| s.device == r"\\.\DISPLAY2")
            .map(|(id, _)| *id);
        assert!(id_d1.is_some() && id_d2.is_some());
        assert_ne!(id_d1, id_d2);

        // Re-enumerate: DISPLAY1 dropped, DISPLAY2 kept, DISPLAY3 added.
        let second = sync_displays(
            &mut displays,
            &mut next_id,
            &[r"\\.\DISPLAY3".to_owned(), r"\\.\DISPLAY2".to_owned()],
        );
        assert_eq!(second.len(), 2);
        assert!(displays.values().all(|s| s.device != r"\\.\DISPLAY1"));
        let id_d2_after = displays
            .iter()
            .find(|(_, s)| s.device == r"\\.\DISPLAY2")
            .map(|(id, _)| *id);
        assert_eq!(id_d2_after, id_d2);
    }

    #[test]
    fn ramp_raw_roundtrip() -> Result<(), Error> {
        let base = Ramp::identity(GDI_RAMP_LEN);
        let mut b = base.b().to_vec();
        if let Some(last) = b.last_mut() {
            *last = 50_000;
        }
        let ramp = Ramp::new(base.r().to_vec(), base.g().to_vec(), b)?;
        let raw = ramp_to_raw(&ramp)?;
        let back = raw_to_ramp(&raw)?;
        assert_eq!(back, ramp);
        Ok(())
    }

    #[test]
    fn ramp_rejects_wrong_length() {
        for bad_len in [2, 128, 257, 1024] {
            let ramp = Ramp::identity(bad_len);
            assert_eq!(ramp_to_raw(&ramp), Err(Error::BadRamp));
        }
    }

    #[test]
    fn ramp_rejects_ragged_channels() {
        let base = Ramp::identity(GDI_RAMP_LEN);
        let mut short_b = base.b().to_vec();
        short_b.pop();
        let ragged_b = Ramp::from_raw_for_test(base.r().to_vec(), base.g().to_vec(), short_b);
        assert_eq!(ramp_to_raw(&ragged_b), Err(Error::BadRamp));

        let mut long_g = base.g().to_vec();
        long_g.push(u16::MAX);
        let ragged_g = Ramp::from_raw_for_test(base.r().to_vec(), long_g, base.b().to_vec());
        assert_eq!(ramp_to_raw(&ragged_g), Err(Error::BadRamp));
    }

    #[test]
    fn unknown_display_returns_no_display() {
        let mut backend = WindowsGamma::new();
        let valid = Ramp::identity(GDI_RAMP_LEN);
        assert_eq!(backend.apply(0, &valid), Err(Error::NoDisplay));
        assert_eq!(backend.restore(0), Err(Error::NoDisplay));
    }

    /// Applies a mild blue-channel reduction (~10%) that passes stock Windows GDI
    /// heuristics without the `GdiIccGammaRange` registry unlock, reads back via
    /// `GetDeviceGammaRamp` to confirm it took effect, restores idempotently, and
    /// reads back again to confirm exact restoration to the pre-apply baseline.
    #[test]
    #[ignore = "needs display"]
    fn mild_ramp_roundtrip_restores_original() -> Result<(), String> {
        let mut backend = WindowsGamma::new();
        let ids = backend.displays().map_err(|e| format!("displays: {e:?}"))?;
        let id = *ids.first().ok_or("no display to test")?;
        let device = backend
            .displays
            .get(&id)
            .ok_or("missing display state")?
            .device
            .clone();

        let baseline =
            windows_gdi::get_gamma_ramp(&device).map_err(|e| format!("baseline read: {e:?}"))?;
        let base = Ramp::identity(GDI_RAMP_LEN);
        let mild_b: Vec<u16> = base.b().iter().map(|v| (*v / 10) * 9).collect();
        let mild = Ramp::new(base.r().to_vec(), base.g().to_vec(), mild_b)
            .map_err(|e| format!("build mild ramp: {e:?}"))?;
        let mild_raw = ramp_to_raw(&mild).map_err(|e| format!("mild to raw: {e:?}"))?;

        let applied = backend.apply(id, &mild);
        let after_apply = windows_gdi::get_gamma_ramp(&device);
        let restored = backend.restore(id);
        let restored_again = backend.restore(id);
        let after_restore = windows_gdi::get_gamma_ramp(&device);

        restored.map_err(|e| format!("restore: {e:?}"))?;
        restored_again.map_err(|e| format!("idempotent restore: {e:?}"))?;
        applied.map_err(|e| format!("apply mild ramp: {e:?}"))?;

        let read_applied = after_apply.map_err(|e| format!("read after apply: {e:?}"))?;
        if read_applied != mild_raw {
            return Err("readback after apply did not match mild ramp".into());
        }
        let read_restored = after_restore.map_err(|e| format!("read after restore: {e:?}"))?;
        if read_restored != baseline {
            return Err("readback after restore did not match pre-apply baseline".into());
        }
        Ok(())
    }
}
