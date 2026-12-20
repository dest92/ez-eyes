---
name: rust-idioms
description: Implement or review Rust 2024 code in ezeyes, including ownership, types, APIs and performance.
---

# Idiomatic Rust

1. Read [conventions](../../../docs/conventions.md), [antipatterns](../../../docs/antipatterns.md) and [repository constraints](../../../AGENTS.md#hard-constraints).
2. Trace ownership and allocation decisions through the use case. Prefer validated types for external data and follow [error handling](../../../docs/error-handling.md).
3. Run `just fmt`, `just lint`, the relevant deterministic tests and `just file-size`.
