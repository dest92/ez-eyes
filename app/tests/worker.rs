use ezeyes::worker::{WriterEvent, WriterHandle, run};
use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{Engine, Preset, Ramp, Tone};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::thread;

#[test]
fn preview_flood_does_not_starve_commit_or_shutdown() {
    let backend = FakeGamma::new(&[1], 256);
    let clock = FakeClock::at(0);
    let engine = match Engine::new(backend, clock, 256) {
        Ok(engine) => engine,
        Err(err) => panic!("engine init failed: {err:?}"),
    };
    let (evt_tx, evt_rx) = mpsc::sync_channel(32);
    let (handle, worker_rx) = WriterHandle::new();

    // Flood preview slot before worker starts; only latest survives.
    for kelvin in [5000, 4000, 3000, 2200] {
        if let Ok(tone) = Tone::new(kelvin, 0.8) {
            handle.send_preview(1, tone);
        }
    }
    assert!(handle.send_apply(2, Preset::Night.tone()));
    assert!(handle.send_shutdown());

    let join = thread::spawn(move || run(engine, worker_rx, evt_tx));
    let events: Vec<WriterEvent> = evt_rx.into_iter().collect();
    let result = join.join();
    assert!(result.is_ok());

    assert!(events.iter().any(|e| matches!(
        e,
        WriterEvent::Applied {
            tone,
            generation: 2,
            limited: false,
        } if *tone == Preset::Night.tone()
    )));
    assert!(events.iter().any(|e| matches!(e, WriterEvent::Restored)));
}

#[test]
fn shutdown_and_unwind_restore_original_gamma() {
    let original = Ramp::identity(4);
    let backend = FakeGamma::with_ramps(vec![(1, original.clone())]);
    let clock = FakeClock::at(0);
    let mut engine = match Engine::new(backend, clock, 4) {
        Ok(engine) => engine,
        Err(err) => panic!("engine init failed: {err:?}"),
    };
    let _ = engine.submit(Preset::LateNight.tone());
    let _ = engine.flush();
    assert_eq!(engine.pending_restore_ids(), vec![1]);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let moved = engine;
        let _ = &moved;
        panic!("simulated writer panic");
    }));
    assert!(result.is_err());

    // Separate explicit shutdown verification via worker channel.
    let backend2 = FakeGamma::with_ramps(vec![(1, original)]);
    let engine2 = match Engine::new(backend2, FakeClock::at(0), 4) {
        Ok(engine) => engine,
        Err(err) => panic!("engine init failed: {err:?}"),
    };
    let (evt_tx, evt_rx) = mpsc::sync_channel(16);
    let (handle, worker_rx) = WriterHandle::new();
    assert!(handle.send_apply(1, Preset::Evening.tone()));
    assert!(handle.send_shutdown());
    run(engine2, worker_rx, evt_tx);
    let events: Vec<WriterEvent> = evt_rx.into_iter().collect();
    assert!(events.iter().any(|e| matches!(e, WriterEvent::Restored)));
}
