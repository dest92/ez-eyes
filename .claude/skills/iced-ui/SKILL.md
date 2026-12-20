---
name: iced-ui
description: Design, implement or review Iced presentation and the Elm message flow for ezeyes.
---

# Iced UI

- Verify APIs against the selected Iced version's documentation, [architecture](../../../docs/architecture.md) and local research.
- Maintain presentation state, typed messages, update translating intents, declarative view, and subscriptions/tasks for effects. Split functions as they grow.
- Follow the [data flow](../../../docs/architecture.md#data-flow) and [concurrency rules](../../../docs/concurrency.md).
- Exercise view-model snapshots and real keyboard/control interaction as applicable under the [testing strategy](../../../docs/testing.md). Run `just check-all`.
