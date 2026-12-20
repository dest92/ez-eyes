# Clean / Hexagonal architecture

Separate business decisions from desktop effects using pure functions and the gamma port in core. Three crates form boundaries checked by Cargo and `just architecture`. Modules separate the remaining responsibilities.

## Crates and permitted dependencies

```mermaid
flowchart TD
    subgraph app[app: ezeyes]
        Init[main: composition root]
        UI[ui: Iced]
        Infra[infra: config, scheduler, tray]
    end
    subgraph Core[ezeyes-core]
        Application[application: use cases, gamma port, Clock]
        Domain[domain: pure rules]
        Application --> Domain
    end
    Init --> Platform[ezeyes-platform]
    Init --> Application
    UI --> Application
    Infra --> Application
    Platform --> Application
```

| Crate / module | Responsibility | Files as needed |
| --- | --- | --- |
| `ezeyes-core::domain` | Validated values, day/evening/night/custom presets, pure transitions and interpolation | `preset`, `schedule`, `ramp` |
| `ezeyes-core::application` | Use cases, transition decisions, gamma and Clock contracts | `application`, split if it grows |
| `ezeyes-platform` | Native per-display gamma adapters and capability detection | `windows`, `linux/{x11,wayland}`, `macos` |
| `app::infra` | Configuration, clock, scheduler, tray and local diagnostics | `config`, `scheduler`, `tray` |
| `app::ui` | Iced presentation (Elm), visual validation and user intents | `ui`, split if it grows |
| `app` | Composition root, adapter selection, lifecycle and shutdown | `main` |

Core performs no IO, FFI, real clock access, filesystem access, async runtime or GUI work. Application takes values and events, computes decisions and returns typed results. Core exposes `Gamma` and `Clock` ports under the [abstraction rule](../AGENTS.md#hard-constraints). App performs effects and implements the [concurrency](concurrency.md) design. Use static dispatch when practical and `dyn Trait` for runtime backend selection.

## Platforms and lifecycle

- Enable native modules and dependencies with `#[cfg(target_os = "windows")]`, `#[cfg(target_os = "linux")]`, `#[cfg(target_os = "macos")]` and target-specific Cargo tables. Detect X11/Wayland capabilities at runtime.
- The gamma port represents display enumeration, capturing original ramps, applying and restoring. Define idempotence and partial failure contracts before implementing them. Backends own native resources and respect thread affinity.
- Wayland depends on protocols exposed by the compositor. Report unsupported capability through typed errors. Ramp lengths may differ by display and backend.
- Follow the [restoration protocol](error-handling.md#restoration-protocol) on every managed shutdown.

## Data flow

Iced emits an intent, such as selecting a preset. Core validates and returns a decision. App sends the effect to the gamma writer. The backend returns an outcome that becomes application state and a UI message. Scheduler and tray enqueue the same intents. Infrastructure supplies the injected clock. UI presents confirmed state and errors. Preset and schedule rules are tested without GUI or hardware.

## Verification

Follow the [testing strategy](testing.md) and record evidence under the [SDLC](sdlc.md).

Read the [stack ADR](adr/0001-stack.md) and research before choosing APIs, dependencies or formulas.

- [Platform APIs and adapter architecture](research/platform-apis.md).
- [Blue-light science and Kelvin/RGB conversion](research/blue-light-science.md).
