# ADR-0001 — Initial stack

- Status: Accepted for scaffolding
- Date: 2026-12-20

## Context

ezeyes needs a native desktop application with low latency and idle resource usage, per-display gamma access and Windows/Linux X11+Wayland/macOS portability. Day, evening, night and custom presets and scheduled transitions are required. This phase establishes tooling, responsibilities and validation criteria.

## Decision

- Recent Rust stable, edition 2024, Cargo workspace and resolver 3. Declare stable toolchain with rustfmt/Clippy and version `Cargo.lock`. CI covers the three OS families.
- Iced GUI with Elm architecture. Select stable version, renderer and minimal feature set using compatibility, startup and memory measurements. Confine GUI to `app::ui`.
- Minimal Clean/Hexagonal architecture in three crates: `ezeyes-core` (domain and application), `ezeyes-platform` (adapters), `ezeyes` (app, UI and infrastructure). See [architecture](../architecture.md) for ports, platform boundaries and APIs.
- Six crates were considered (domain, application, platform, infra, ui, binary). Domain/application share a pure boundary; UI/infra share the binary lifecycle. Grouping them reduces manifests, public APIs, file navigation and coordination overhead while retaining Cargo boundaries around core and native IO/FFI. Introduce additional crates only for demonstrated needs that modules cannot satisfy.
- Follow the [abstraction rule](../../AGENTS.md#hard-constraints), [error handling](../error-handling.md) and [concurrency](../concurrency.md). Select local config and tray dependencies once contracts and research justify them.
- Release uses `opt-level = 3`, fat LTO, one codegen unit and stripped symbols. `panic = "unwind"` permits Drop guards during unwinding. Compare size and latency with `opt-level = "s"` or `"z"` if measurements justify a change. Preserve diagnostic symbols in debug builds.
- Development tools: just, stdlib Python checks/evals, cargo-deny and CI. Follow [testing](../testing.md) for dev-dependencies and test execution.

## Consequences

Crates begin with compilable scaffolding. Defer external runtime, GUI and FFI dependencies until required by a task. Fat LTO can increase release build time. Evaluate architecture, licensing, transitive features and metrics when introducing dependencies.

## References

- [Architecture](../architecture.md), [errors](../error-handling.md), [concurrency](../concurrency.md), [testing](../testing.md).
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/), [Iced](https://github.com/iced-rs/iced), [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html).
- Local research: [platform APIs](../research/platform-apis.md) and [filter science and models](../research/blue-light-science.md). This ADR governs the three-crate layout when research discusses alternatives.
