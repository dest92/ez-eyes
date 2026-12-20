---
name: error-handling-rust
description: Implement or review typed errors, recovery, RAII and safe gamma shutdown.
---

# Errors and recovery

- Read [error handling](../../../docs/error-handling.md) and follow its restoration protocol.
- Trace each failure from its source to the caller and check recovery on each exit path.
- Run `just lint` and relevant [failure path tests](../../../docs/testing.md).
