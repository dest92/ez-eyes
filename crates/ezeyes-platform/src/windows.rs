//! Safe Windows gamma backend implementing `ezeyes_core::Gamma`.

use std::collections::{BTreeMap, BTreeSet};

use ezeyes_core::{Error, Gamma, Ramp};

use crate::windows_gdi::{self, GDI_RAMP_LEN, RawRamp};

struct DisplayState {
    device: String,
    original: Option<RawRamp>,
}

/// Windows SDR gamma backend backed by Win32 GDI `SetDeviceGammaRamp`.
#[derive(Default)]
pub struct WindowsGamma {
    displays: BTreeMap<u32, DisplayState>,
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

fn ramp_to_raw(ramp: &Ramp) -> Result<RawRamp, Error> {
    if [ramp.r.len(), ramp.g.len(), ramp.b.len()] != [GDI_RAMP_LEN; 3] {
        return Err(Error::BadRamp);
    }
    let r: [u16; GDI_RAMP_LEN] = ramp.r.as_slice().try_into().map_err(|_| Error::BadRamp)?;
    let g: [u16; GDI_RAMP_LEN] = ramp.g.as_slice().try_into().map_err(|_| Error::BadRamp)?;
    let b: [u16; GDI_RAMP_LEN] = ramp.b.as_slice().try_into().map_err(|_| Error::BadRamp)?;
    Ok([r, g, b])
}

#[cfg(test)]
fn raw_to_ramp(raw: &RawRamp) -> Ramp {
    let [r, g, b] = raw;
    Ramp {
        r: r.to_vec(),
        g: g.to_vec(),
        b: b.to_vec(),
    }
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
        let mut ramp = Ramp::identity(GDI_RAMP_LEN);
        if let Some(last) = ramp.b.last_mut() {
            *last = 50_000;
        }
        let raw = ramp_to_raw(&ramp)?;
        let back = raw_to_ramp(&raw);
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
        let mut ramp = Ramp::identity(GDI_RAMP_LEN);
        ramp.b.pop();
        assert_eq!(ramp_to_raw(&ramp), Err(Error::BadRamp));

        let mut ramp_g = Ramp::identity(GDI_RAMP_LEN);
        ramp_g.g.push(u16::MAX);
        assert_eq!(ramp_to_raw(&ramp_g), Err(Error::BadRamp));
    }

    #[test]
    fn unknown_display_returns_no_display() {
        let mut backend = WindowsGamma::new();
        let valid = Ramp::identity(GDI_RAMP_LEN);
        assert_eq!(backend.apply(0, &valid), Err(Error::NoDisplay));
        assert_eq!(backend.restore(0), Err(Error::NoDisplay));
    }
}
