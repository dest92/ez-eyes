//! Issue: Day (6500 K / 100%) is identity (no filter), leaving no gentle daytime warmth preset.
//! Root cause: only Day, Evening, Night, and `LateNight` presets existed.
//! Fixed in: feat/soft-preset (adds `Preset::Soft` at 5800 K / 100% brightness).

use ezeyes::worker::{WriterEvent, WriterHandle, run};
use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{Engine, Preset, Ramp, Tone};
use std::sync::mpsc;

#[test]
fn q0023_soft_preset_is_visible_and_accepted() {
    let soft = Preset::Soft.tone();
    assert_eq!(soft, Tone::SOFT);
    assert_ne!(soft, Tone::DAY);
    assert_eq!(soft.kelvin(), 5800);
    assert!((soft.brightness() - 1.0).abs() <= f32::EPSILON);

    let Ok(ramp) = Ramp::from_tone(soft, 256) else {
        panic!("soft ramp should build");
    };
    let identity = Ramp::identity(256);
    assert_ne!(
        ramp, identity,
        "Soft ramp must differ visibly from identity"
    );

    // Stock Windows-like threshold matching q0016_rejected_ramp_degrades_to_strongest_accepted.
    let max_dev = 23_000_u16;
    for (name, ch, id_ch) in [
        ("r", ramp.r(), identity.r()),
        ("g", ramp.g(), identity.g()),
        ("b", ramp.b(), identity.b()),
    ] {
        let dev = ch
            .iter()
            .zip(id_ch.iter())
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        assert!(
            dev <= max_dev,
            "Soft channel {name} deviation {dev} exceeds Windows threshold {max_dev}"
        );
    }

    let backend = FakeGamma::new(&[1], 256).with_max_deviation(max_dev);
    let Ok(engine) = Engine::new(backend, FakeClock::at(0), 256) else {
        panic!("engine init failed");
    };
    let (evt_tx, evt_rx) = mpsc::sync_channel(16);
    let (handle, rx) = WriterHandle::new();

    assert!(handle.send_apply(1, soft));
    assert!(handle.send_shutdown());
    run(engine, rx, evt_tx);

    let events: Vec<WriterEvent> = evt_rx.into_iter().collect();
    assert!(
        events.contains(&WriterEvent::Applied {
            tone: soft,
            generation: 1,
            limited: false,
        }),
        "expected Soft to apply directly with limited = false, got: {events:?}"
    );
}
