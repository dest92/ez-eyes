---
name: platform-gamma
description: Research, design and implement native gamma backends for Windows, Linux X11/Wayland and macOS.
---

# Gamma backends

1. Read [platform architecture](../../../docs/architecture.md#platforms-and-lifecycle) and relevant [research](../../../docs/research/). Verify native APIs against primary sources.
2. Establish how the backend represents display identity, negotiated ramp size, capability and connection loss. Encapsulate native resources under the [repository constraints](../../../AGENTS.md#hard-constraints).
3. Follow [concurrency](../../../docs/concurrency.md) and the [restoration protocol](../../../docs/error-handling.md#restoration-protocol).
4. Execute [backend contracts and hardware checks](../../../docs/testing.md#contract-tests) and record evidence.
