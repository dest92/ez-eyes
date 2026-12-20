//! macOS CoreGraphics gamma backend and pure helpers.

use ezeyes_core::Error;
use std::collections::BTreeMap;

/// Normalized CoreGraphics transfer table captured for a single display.
#[derive(Debug, Clone, PartialEq)]
struct Table {
    r: Vec<f32>,
    g: Vec<f32>,
    b: Vec<f32>,
}

/// Concrete snapshot state machine keeping the first captured table per display.
#[derive(Debug, Default)]
struct Snapshots {
    originals: BTreeMap<u32, Table>,
}

impl Snapshots {
    fn has(&self, id: u32) -> bool {
        self.originals.contains_key(&id)
    }

    fn record_if_absent(&mut self, id: u32, table: Table) {
        self.originals.entry(id).or_insert(table);
    }

    fn get(&self, id: u32) -> Option<&Table> {
        self.originals.get(&id)
    }
}

fn normalize_display_ids(_raw: &[u32]) -> Vec<u32> {
    Vec::new()
}

fn validate_ramp(_r_len: usize, _g_len: usize, _b_len: usize, _capacity: usize) -> Result<(), Error> {
    Err(Error::Unsupported)
}

fn u16_to_f32_table(_src: &[u16]) -> Vec<f32> {
    Vec::new()
}

fn map_cg_error(_code: i32) -> Error {
    Error::NoDisplay
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicate_and_sort_display_ids() {
        let ids = normalize_display_ids(&[42, 7, 42, 1, 7]);
        assert_eq!(ids, vec![1, 7, 42]);
        assert_eq!(normalize_display_ids(&[]), Vec::<u32>::new());
    }

    #[test]
    fn validate_ramp_rejects_bad_lengths() {
        assert_eq!(validate_ramp(256, 255, 256, 256), Err(Error::BadRamp));
        assert_eq!(validate_ramp(256, 256, 255, 256), Err(Error::BadRamp));
        assert_eq!(validate_ramp(1, 1, 1, 1), Err(Error::BadRamp));
        assert_eq!(validate_ramp(0, 0, 0, 0), Err(Error::BadRamp));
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
        assert_eq!(out.len(), 4);
        assert_eq!(out.first().copied(), Some(0.0));
        assert_eq!(out.last().copied(), Some(1.0));
        assert!(out.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
        assert!(out.windows(2).all(|w| w.first() <= w.get(1)));
    }

    #[test]
    fn capture_once_preserves_original_snapshot() {
        let mut snaps = Snapshots::default();
        let original = Table {
            r: vec![0.0, 1.0],
            g: vec![0.0, 0.9],
            b: vec![0.0, 0.8],
        };
        let tinted = Table {
            r: vec![0.0, 0.5],
            g: vec![0.0, 0.4],
            b: vec![0.0, 0.3],
        };

        assert!(!snaps.has(1));
        snaps.record_if_absent(1, original.clone());
        assert!(snaps.has(1));
        snaps.record_if_absent(1, tinted);
        assert_eq!(snaps.get(1), Some(&original));
    }

    #[test]
    fn restore_is_idempotent_and_checks_display() {
        let mut snaps = Snapshots::default();
        let original = Table {
            r: vec![0.0, 1.0],
            g: vec![0.0, 0.95],
            b: vec![0.0, 0.85],
        };
        snaps.record_if_absent(10, original.clone());

        assert_eq!(restore_plan(&snaps, &[10, 20], 10), Ok(Some(&original)));
        assert_eq!(restore_plan(&snaps, &[10, 20], 10), Ok(Some(&original)));
        assert_eq!(restore_plan(&snaps, &[10, 20], 20), Ok(None));
        assert_eq!(restore_plan(&snaps, &[10, 20], 99), Err(Error::NoDisplay));
    }

    #[test]
    fn map_cg_error_codes() {
        assert_eq!(map_cg_error(1011), Error::NoDisplay);
        assert_eq!(map_cg_error(1007), Error::BadRamp);
        assert_eq!(map_cg_error(1000), Error::Unsupported);
        assert_eq!(map_cg_error(1001), Error::Unsupported);
        assert_eq!(map_cg_error(1004), Error::Unsupported);
        assert_eq!(map_cg_error(1006), Error::Unsupported);
    }
}

fn restore_plan<'a>(
    _snaps: &'a Snapshots,
    _active: &[u32],
    _id: u32,
) -> Result<Option<&'a Table>, Error> {
    Err(Error::Unsupported)
}
