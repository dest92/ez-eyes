use super::{
    Error, Snapshots, Table, map_cg_error, normalize_display_ids, restore_all_snapshots,
    restore_plan, u16_to_f32_table, validate_ramp,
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

#[test]
fn f006_drop_attempts_all_displays() {
    let mut snaps = Snapshots::default();
    snaps.record_if_absent(1, tbl(0.9, 0.8));
    snaps.record_if_absent(2, tbl(0.8, 0.7));
    snaps.record_if_absent(3, tbl(0.7, 0.6));

    let mut attempted = Vec::new();
    let any_failed = restore_all_snapshots(&snaps, |id, _table| {
        attempted.push(id);
        if id == 1 {
            Err(Error::Unsupported)
        } else {
            Ok(())
        }
    });

    assert!(any_failed);
    assert_eq!(attempted, vec![1, 2, 3]);
}
