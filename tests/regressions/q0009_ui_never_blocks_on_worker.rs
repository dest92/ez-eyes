//! Issue F8C-02: UI thread could block on a full worker reliable command channel.
//! Root cause: `WriterHandle::send_reliable` called blocking `SyncSender::send`.
//! Fixed in: feat/ui-integration (switches to `try_send` and surfaces busy state).

use ezeyes::worker::{CMD_CAPACITY, WriterHandle};
use ezeyes_core::Preset;

#[test]
fn q0009_ui_never_blocks_on_worker() {
    let (handle, _worker_rx) = WriterHandle::new();

    // Fill the bounded reliable channel completely without draining.
    for i in 0..CMD_CAPACITY {
        let generation = u64::try_from(i + 1).unwrap_or(1);
        assert!(handle.send_apply(generation, Preset::Day.tone()));
    }

    // Channel is now full: send_apply and send_restore MUST return false immediately, never block.
    assert!(!handle.send_apply(99, Preset::Night.tone()));
    assert!(!handle.send_restore());

    // Previews must still accept latest-wins without blocking.
    handle.send_preview(100, Preset::Evening.tone());
    handle.send_preview(101, Preset::LateNight.tone());

    // Priority shutdown must still succeed without blocking.
    assert!(handle.send_shutdown());
}
