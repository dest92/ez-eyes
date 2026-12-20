# Antipatterns and alternatives

| Avoid | Apply |
| --- | --- |
| Panic-prone error handling | [Typed errors](error-handling.md#errors-by-layer) and [repository constraints](../AGENTS.md#hard-constraints) |
| Panicking indexing or truncating casts | Iterators, `get`, `TryFrom`, range validation |
| Automatic `clone()` to satisfy the borrow checker | Adjust ownership and lifetime; measure needed clones |
| Huge `Arc<Mutex<AppState>>` or locks across `.await` | [Ownership and backpressure](concurrency.md) |
| Stringly typed presets/backends or ambiguous times | Enums, newtypes, boundary parsing |
| Business logic in UI update, tray callbacks or FFI | [Architecture](architecture.md#data-flow) |
| God objects, oversized modules and speculative abstractions | [Repository constraints](../AGENTS.md#hard-constraints) and [naming conventions](conventions.md) |
| Continuous polling, unbounded queues or thread per slider | [Concurrency](concurrency.md) |
| Scattered unsafe or raw native pointers leaking into core | [Architecture](architecture.md) and [repository constraints](../AGENTS.md#hard-constraints) |
| Restoring a default linear ramp or ignoring failures | [Restoration protocol](error-handling.md#restoration-protocol) |
| Environment-dependent tests | [Determinism rules](testing.md#determinism-rules) |
| Optimization without evidence | [Engineering principles](principles.md#quality-and-performance) |

Review ignored errors, disconnect paths and partial effects before approval.
