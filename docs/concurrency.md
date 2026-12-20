# Concurrency and backpressure

- One gamma writer owns handles, snapshots and application state. Serialize apply, restore and reconfiguration. UI, scheduler and tray produce intents. Prevent direct writes from callbacks and the panic hook. Follow the [restoration protocol](error-handling.md#restoration-protocol).
- Use bounded channels and document capacity and per-message policy. Slider previews are replaceable (latest value wins); committed changes and shutdown/restoration use a reliable path that cannot be starved by a saturated preview queue. Keep the Iced event loop responsive.
- Debounce slider changes (initial measurable interval around 40 ms) and send final values. Coalesce stale ticks/transitions. Measure update latency and write count.
- Use appropriate blocking waits, timers or subscriptions. No busy loops or sleeps in UI update. Schedule the next deadline. Use monotonic time for duration and civil time for schedules, both supplied by Clock. Recalculate after suspend, clock or time-zone changes.
- Give transitions a generation. The writer discards obsolete events before applying. Reuse buffers and omit identical ramps when safe.
- Cooperatively cancel. Explicit shutdown stops producers, prioritizes restoration, confirms its result and joins workers. Never hold a lock during IO or `.await`. Avoid a global async runtime when the event model and one worker suffice.
- Follow [deterministic integration tests](testing.md#integration-tests) for queue, transition and shutdown behavior.
