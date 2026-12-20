use super::*;

#[test]
fn missing_manager_is_unsupported() {
    let state = RegistryState::default();
    assert_eq!(state.ensure_supported(), Err(Error::Unsupported));
    assert_eq!(state.display_ids(), Err(Error::Unsupported));
}

#[test]
fn display_ids_are_unique_and_sorted() {
    let mut state = RegistryState {
        has_manager: true,
        ..RegistryState::default()
    };
    state.outputs.insert(
        7,
        OutputState {
            gamma_size: Some(256),
            ..OutputState::default()
        },
    );
    state.outputs.insert(
        2,
        OutputState {
            gamma_size: Some(1024),
            ..OutputState::default()
        },
    );
    state.outputs.insert(
        5,
        OutputState {
            gamma_size: Some(256),
            failed: true,
            ..OutputState::default()
        },
    );
    assert_eq!(state.display_ids(), Ok(vec![2, 7]));
}

#[test]
fn encode_ramp_matches_protocol_layout() -> Result<(), Error> {
    let ramp = Ramp::new(
        vec![0x0001, 0x0203],
        vec![0x0405, 0x0607],
        vec![0x0809, 0x0A0B],
    )?;
    let bytes = encode_ramp(&ramp, 2)?;
    let mut expected = Vec::with_capacity(12);
    for v in [0x0001_u16, 0x0203, 0x0405, 0x0607, 0x0809, 0x0A0B] {
        expected.extend_from_slice(&v.to_ne_bytes());
    }
    assert_eq!(bytes.len(), 3 * 2 * size_of::<u16>());
    assert_eq!(bytes, expected);
    Ok(())
}

#[test]
fn validate_ramp_rejects_mismatch_and_ragged() {
    let ok = Ramp::identity(4);
    assert_eq!(validate_ramp(&ok, 8), Err(Error::BadRamp));
    assert_eq!(validate_ramp(&ok, 1), Err(Error::BadRamp));

    let ragged = Ramp::from_raw_for_test(vec![0, 1], vec![0], vec![0, 1]);
    assert_eq!(validate_ramp(&ragged, 2), Err(Error::BadRamp));
}

#[test]
fn unknown_output_returns_no_display() {
    let mut state = RegistryState {
        has_manager: true,
        ..RegistryState::default()
    };
    assert_eq!(state.expected_size(99), Err(Error::NoDisplay));
    assert_eq!(state.mark_restored(99), Err(Error::NoDisplay));
}

#[test]
fn failed_event_marks_output_unavailable() {
    let mut state = RegistryState {
        has_manager: true,
        ..RegistryState::default()
    };
    state.outputs.insert(
        1,
        OutputState {
            gamma_size: Some(256),
            active: true,
            failed: false,
        },
    );
    state.outputs.insert(
        2,
        OutputState {
            gamma_size: Some(256),
            active: true,
            failed: false,
        },
    );
    state.mark_failed(1);
    assert_eq!(state.expected_size(1), Err(Error::Unsupported));
    assert_eq!(state.expected_size(2), Ok(256));
    assert_eq!(state.display_ids(), Ok(vec![2]));
}

#[test]
fn restore_is_idempotent_and_clears_control() {
    let mut state = RegistryState {
        has_manager: true,
        ..RegistryState::default()
    };
    state.outputs.insert(
        3,
        OutputState {
            gamma_size: Some(256),
            active: true,
            failed: false,
        },
    );
    assert_eq!(state.mark_restored(3), Ok(()));
    assert_eq!(state.mark_restored(3), Ok(()));
    assert_eq!(state.outputs.get(&3).map(|o| o.active), Some(false));
}
