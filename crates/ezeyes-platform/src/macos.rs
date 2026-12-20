//! macOS CoreGraphics gamma backend and pure helpers.
#![cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]

use ezeyes_core::Error;
use std::collections::BTreeMap;

const CG_ERROR_RANGE_CHECK: i32 = 1007;
const CG_ERROR_NONE_AVAILABLE: i32 = 1011;

#[cfg(target_os = "macos")]
pub use imp::MacosGamma;

#[derive(Debug, Clone, PartialEq)]
struct Table(Vec<f32>, Vec<f32>, Vec<f32>);

/// Concrete snapshot state keeping the first captured table per display.
#[derive(Debug, Default)]
struct Snapshots(BTreeMap<u32, Table>);

impl Snapshots {
    fn has(&self, id: u32) -> bool {
        self.0.contains_key(&id)
    }
    fn record_if_absent(&mut self, id: u32, table: Table) {
        self.0.entry(id).or_insert(table);
    }
    fn remove(&mut self, id: u32) {
        let _ = self.0.remove(&id);
    }
    fn get(&self, id: u32) -> Option<&Table> {
        self.0.get(&id)
    }
    #[cfg(target_os = "macos")]
    fn ids(&self) -> Vec<u32> {
        self.0.keys().copied().collect()
    }
}

fn normalize_display_ids(raw: &[u32]) -> Vec<u32> {
    let mut ids = raw.to_vec();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn validate_ramp(r_len: usize, g_len: usize, b_len: usize, cap: usize) -> Result<(), Error> {
    (cap >= 2 && r_len == cap && g_len == cap && b_len == cap)
        .then_some(())
        .ok_or(Error::BadRamp)
}

fn u16_to_f32_table(src: &[u16]) -> Vec<f32> {
    let max = f32::from(u16::MAX);
    src.iter().map(|&v| f32::from(v) / max).collect()
}

fn map_cg_error(code: i32) -> Error {
    match code {
        CG_ERROR_NONE_AVAILABLE => Error::NoDisplay,
        CG_ERROR_RANGE_CHECK => Error::BadRamp,
        _ => Error::Unsupported,
    }
}

fn restore_plan<'a>(
    snaps: &'a Snapshots,
    active: &[u32],
    id: u32,
) -> Result<Option<&'a Table>, Error> {
    active
        .contains(&id)
        .then(|| snaps.get(id))
        .ok_or(Error::NoDisplay)
}

#[cfg(target_os = "macos")]
mod imp {
    use super::{
        Error, Snapshots, Table, map_cg_error, normalize_display_ids, restore_plan,
        u16_to_f32_table, validate_ramp,
    };
    use ezeyes_core::{Gamma, Ramp};

    mod ffi {
        #![allow(unsafe_code)]
        #![deny(clippy::undocumented_unsafe_blocks)]

        use super::{Error, Table, map_cg_error, normalize_display_ids};
        use objc2_core_graphics::{
            CGDisplayGammaTableCapacity, CGDisplayRestoreColorSyncSettings, CGError,
            CGGetActiveDisplayList, CGGetDisplayTransferByTable, CGSetDisplayTransferByTable,
        };

        fn check(s: CGError) -> Result<(), Error> {
            (s == CGError::Success)
                .then_some(())
                .ok_or_else(|| map_cg_error(s.0))
        }

        pub(super) fn active_displays() -> Result<Vec<u32>, Error> {
            let mut count: u32 = 0;
            // SAFETY: Null output pointer queries only the active display count.
            check(unsafe { CGGetActiveDisplayList(0, std::ptr::null_mut(), &raw mut count) })?;
            if count == 0 {
                return Ok(Vec::new());
            }
            let (mut ids, mut actual) = (vec![0u32; count as usize], 0u32);
            // SAFETY: `ids` has `count` elements and stays valid for the call.
            check(unsafe { CGGetActiveDisplayList(count, ids.as_mut_ptr(), &raw mut actual) })?;
            ids.truncate((actual as usize).min(ids.len()));
            Ok(normalize_display_ids(&ids))
        }

        pub(super) fn gamma_capacity(id: u32) -> Result<usize, Error> {
            let cap = CGDisplayGammaTableCapacity(id) as usize;
            (cap >= 2).then_some(cap).ok_or(Error::Unsupported)
        }

        pub(super) fn get_table(id: u32, cap: usize) -> Result<Table, Error> {
            let cap_u32 = u32::try_from(cap).map_err(|_| Error::BadRamp)?;
            let (mut r, mut g, mut b) = (vec![0.0; cap], vec![0.0; cap], vec![0.0; cap]);
            let mut n: u32 = 0;
            // SAFETY: `r`, `g`, `b` each hold `cap == cap_u32` writable floats.
            check(unsafe {
                CGGetDisplayTransferByTable(
                    id,
                    cap_u32,
                    r.as_mut_ptr(),
                    g.as_mut_ptr(),
                    b.as_mut_ptr(),
                    &raw mut n,
                )
            })?;
            let n = (n as usize).min(cap);
            r.truncate(n);
            g.truncate(n);
            b.truncate(n);
            Ok(Table(r, g, b))
        }

        pub(super) fn set_table(id: u32, t: &Table) -> Result<(), Error> {
            let len = t.0.len();
            if len < 2 || t.1.len() != len || t.2.len() != len {
                return Err(Error::BadRamp);
            }
            let len_u32 = u32::try_from(len).map_err(|_| Error::BadRamp)?;
            // SAFETY: All three channels share length `len == len_u32` and are valid readable slices.
            check(unsafe {
                CGSetDisplayTransferByTable(id, len_u32, t.0.as_ptr(), t.1.as_ptr(), t.2.as_ptr())
            })
        }

        pub(super) fn restore_all() {
            CGDisplayRestoreColorSyncSettings();
        }
    }

    /// CoreGraphics gamma backend for macOS.
    #[derive(Debug, Default)]
    pub struct MacosGamma {
        snapshots: Snapshots,
    }

    impl MacosGamma {
        #[must_use]
        pub fn new() -> Self {
            Self::default()
        }

        /// # Errors
        /// Returns [`Error::NoDisplay`] if inactive, or [`Error::Unsupported`] if capacity `< 2`.
        pub fn display_capacity(&self, id: u32) -> Result<usize, Error> {
            if !ffi::active_displays()?.contains(&id) {
                return Err(Error::NoDisplay);
            }
            ffi::gamma_capacity(id)
        }
    }

    impl Gamma for MacosGamma {
        fn displays(&mut self) -> Result<Vec<u32>, Error> {
            ffi::active_displays()
        }

        fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error> {
            if !ffi::active_displays()?.contains(&id) {
                return Err(Error::NoDisplay);
            }
            let cap = ffi::gamma_capacity(id)?;
            validate_ramp(ramp.r().len(), ramp.g().len(), ramp.b().len(), cap)?;
            let captured = !self.snapshots.has(id);
            if captured {
                self.snapshots
                    .record_if_absent(id, ffi::get_table(id, cap)?);
            }
            let target = Table(
                u16_to_f32_table(ramp.r()),
                u16_to_f32_table(ramp.g()),
                u16_to_f32_table(ramp.b()),
            );
            ffi::set_table(id, &target).inspect_err(|_| {
                if captured {
                    self.snapshots.remove(id);
                }
            })
        }

        fn restore(&mut self, id: u32) -> Result<(), Error> {
            let active = ffi::active_displays()?;
            if let Some(orig) = restore_plan(&self.snapshots, &active, id)? {
                ffi::set_table(id, orig)?;
            }
            Ok(())
        }
    }

    impl Drop for MacosGamma {
        fn drop(&mut self) {
            let failed = self.snapshots.ids().into_iter().any(|id| {
                self.snapshots
                    .get(id)
                    .is_some_and(|o| ffi::set_table(id, o).is_err())
            });
            if failed {
                ffi::restore_all();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, Snapshots, Table, map_cg_error, normalize_display_ids, restore_plan,
        u16_to_f32_table, validate_ramp,
    };

    fn tbl(g: f32, b: f32) -> Table {
        Table(vec![0.0, 1.0], vec![0.0, g], vec![0.0, b])
    }
    #[test]
    fn deduplicate_and_sort_display_ids() {
        assert_eq!(normalize_display_ids(&[42, 7, 42, 1, 7]), vec![1, 7, 42]);
        assert!(normalize_display_ids(&[]).is_empty());
    }
    #[test]
    fn validate_ramp_rejects_bad_lengths() {
        for (r, g, b, c) in [
            (256, 255, 256, 256),
            (256, 256, 255, 256),
            (1, 1, 1, 1),
            (0, 0, 0, 0),
        ] {
            assert_eq!(validate_ramp(r, g, b, c), Err(Error::BadRamp));
        }
        assert_eq!(validate_ramp(128, 128, 128, 256), Err(Error::BadRamp));
    }
    #[test]
    fn validate_ramp_accepts_matching_capacity() {
        assert_eq!(validate_ramp(2, 2, 2, 2), Ok(()));
        assert_eq!(validate_ramp(256, 256, 256, 256), Ok(()));
    }
    #[test]
    fn u16_to_f32_table_endpoints_and_monotonic() {
        let out = u16_to_f32_table(&[0, 16_384, 32_768, u16::MAX]);
        assert_eq!(out.first().copied(), Some(0.0));
        assert_eq!(out.last().copied(), Some(1.0));
        assert!(out.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
        assert!(out.windows(2).all(|w| w.first() <= w.get(1)));
    }
    #[test]
    fn capture_once_preserves_original_snapshot() {
        let (mut snaps, orig) = (Snapshots::default(), tbl(0.9, 0.8));
        snaps.record_if_absent(1, orig.clone());
        snaps.record_if_absent(1, tbl(0.4, 0.3));
        assert_eq!(snaps.get(1), Some(&orig));
        snaps.remove(1);
        assert!(!snaps.has(1));
    }
    #[test]
    fn restore_is_idempotent_and_checks_display() {
        let (mut snaps, orig) = (Snapshots::default(), tbl(0.95, 0.85));
        snaps.record_if_absent(10, orig.clone());
        assert_eq!(restore_plan(&snaps, &[10, 20], 10), Ok(Some(&orig)));
        assert_eq!(restore_plan(&snaps, &[10, 20], 10), Ok(Some(&orig)));
        assert_eq!(restore_plan(&snaps, &[10, 20], 20), Ok(None));
        assert_eq!(restore_plan(&snaps, &[10, 20], 99), Err(Error::NoDisplay));
    }
    #[test]
    fn map_cg_error_codes() {
        assert_eq!(map_cg_error(1011), Error::NoDisplay);
        assert_eq!(map_cg_error(1007), Error::BadRamp);
        for c in [1000, 1001, 1004, 1006] {
            assert_eq!(map_cg_error(c), Error::Unsupported);
        }
    }
}
