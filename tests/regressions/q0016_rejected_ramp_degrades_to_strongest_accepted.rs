//! Issue P0: stock Windows rejects steep gamma ramps when `GdiIccGammaRange` is absent.
//! Root cause: writer reported Unsupported directly instead of degrading to the strongest accepted blend.
//! Fixed in: fix/gamma-range (binary search fallback in writer + `limited` flag on confirmed state).

use ezeyes::worker::{WriterEvent, WriterHandle, run};
use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{Engine, Preset, Tone};
use std::sync::mpsc;

#[test]
fn q0016_rejected_ramp_degrades_to_strongest_accepted() {
    // Reject ramps whose blue/green/red end value drops more than ~35% below u16::MAX (stock Windows-like).
    let max_dev = 23_000_u16;
    let backend = FakeGamma::new(&[1], 256).with_max_deviation(max_dev);
    let Ok(engine) = Engine::new(backend, FakeClock::at(0), 256) else {
        panic!("engine init failed");
    };
    let (evt_tx, evt_rx) = mpsc::sync_channel(16);
    let (handle, rx) = WriterHandle::new();

    // Late night (1900 K, 20%) is far beyond max_dev and would be rejected directly.
    assert!(handle.send_apply(1, Preset::LateNight.tone()));
    assert!(handle.send_shutdown());
    run(engine, rx, evt_tx);

    let events: Vec<WriterEvent> = evt_rx.into_iter().collect();
    let applied = events.iter().find_map(|e| match e {
        WriterEvent::Applied {
            tone,
            generation: 1,
            limited,
        } => Some((*tone, *limited)),
        _ => None,
    });
    let Some((effective, limited)) = applied else {
        panic!("expected degraded Applied event, got: {events:?}");
    };
    assert!(limited, "expected limited = true on degraded apply");
    assert_ne!(
        effective,
        Tone::DAY,
        "should apply a meaningful warm/dim blend"
    );
    assert!(
        effective.kelvin() > Preset::LateNight.tone().kelvin()
            || effective.brightness() > Preset::LateNight.tone().brightness(),
        "effective tone {effective:?} must be milder than rejected target"
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, WriterEvent::Failed { .. })),
        "degraded apply must not emit Failed"
    );
}
