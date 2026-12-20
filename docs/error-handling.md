# Error handling and gamma restoration

## Errors by layer

- Domain errors represent violated invariants (out-of-range values, invalid schedules) without IO types.
- Application (core) errors represent use case and port failures, including unsupported capability, operation failure, cancellation and restoration. Native adapters preserve source causes when possible.
- Platform/infra errors identify the operation and resource, preserve OS codes and error chains. UI translates typed errors into understandable messages and recovery actions.
- Use `thiserror` for library errors when introduced. Restrict `anyhow` to main/composition root for context and exit reporting. Propagate via `?`, map errors at boundaries, and avoid `Box<dyn Error>` as the port contract.
- Log errors once at the layer able to act. Include backend and useful context without personal data or per-frame spam.
- Map all user-facing errors and statuses exclusively in [app/src/messages.rs](../app/src/messages.rs) via exhaustive matches (no wildcards or inline UI error strings).

## Restoration protocol

1. Capture each display's original ramp before its first write. If capture fails, skip modification of that display.
2. Keep an RAII guard under the [gamma owner's control](concurrency.md). On partial multi-display failure, compensate writes already made and retain pending snapshots for restoration retries.
3. Normal shutdown, including tray exit and managed termination signals, cancels transitions, stops producers, explicitly restores with a `Result`, then releases resources. Restore the exact original calibration.
4. Implement `Drop` as an idempotent fallback. Record failures without panicking. Explicit restoration remains the verifiable path. Never block waiting on the current thread.
5. Install a panic hook chained to the previous hook at app startup. Signal the owner through a pre-established restoration path and log the panic. Avoid reentrant locks and APIs requiring different thread affinity. The guard restores while unwinding; a panic in another thread triggers owner shutdown. Coordinate a single active restoration attempt.

`panic = "unwind"` preserves destructors during unwindable Rust panics. The design guarantees restoration on normal exit, error and unwinding where the process and backend remain operational. SIGKILL, forced termination, power loss, fatal failures and lost connections can prevent restoration. Document and test the available recovery for each platform and preserve other applications' calibration.

## Verification

Follow the [integration](testing.md#integration-tests), [contract](testing.md#contract-tests) and [hardware](testing.md#hardware-tests) test requirements, including restoration during unwinding.
