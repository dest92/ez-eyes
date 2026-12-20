//! Security finding SEC-011: `PreviewSlot` notified outside mutex and `wait_for_work`
//! blocked indefinitely, allowing a theoretical lost wakeup on panic shutdown.
//! Verifies `trigger_panic_shutdown()` stops the worker and restores gamma promptly.

use ezeyes::worker::{self, WriterEvent, WriterHandle};
use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{Engine, Tone};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn q0034_sec_panic_shutdown_wakes() {
    let (writer, rx) = WriterHandle::new();
    let (evt_tx, evt_rx) = mpsc::sync_channel(8);
    let gamma = FakeGamma::new(vec![1]);
    let clock = FakeClock::new(Duration::ZERO);
    let Ok(engine) = Engine::new(gamma, clock, 4) else {
        panic!("engine init");
    };

    let join = thread::spawn(move || worker::run(engine, rx, evt_tx));
    assert!(writer.send_apply(1, Tone::NIGHT));
    let first = evt_rx.recv_timeout(Duration::from_secs(2));
    assert!(matches!(first, Ok(WriterEvent::Applied { .. })));

    writer.trigger_panic_shutdown();
    let restored = evt_rx.recv_timeout(Duration::from_secs(2));
    assert_eq!(restored, Ok(WriterEvent::Restored));
    assert!(join.join().is_ok());
}
