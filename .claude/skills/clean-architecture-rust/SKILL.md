---
name: clean-architecture-rust
description: Design architecture changes, crate dependencies, use cases and adapters for ezeyes.
---

# Minimal Clean Architecture

1. Read [architecture](../../../docs/architecture.md), [principles](../../../docs/principles.md) and [ADR-0001](../../../docs/adr/0001-stack.md).
2. Trace the request through the relevant crate boundary. Evaluate new interfaces against the [repository constraints](../../../AGENTS.md#hard-constraints).
3. Check dependency direction with `just architecture` and verify the affected behavior using the [testing strategy](../../../docs/testing.md).
