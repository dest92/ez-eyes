# Engineering principles

## SOLID in Rust

- **SRP.** A type has one purpose and a crate is a meaningful boundary. Ramp calculations, use cases and native control evolve independently.
- **OCP.** Add a backend by implementing the existing port when its contract suffices. Use exhaustive enums for closed sets of states.
- **LSP.** Every backend honors the same observable [contract](testing.md#contract-tests).
- **ISP.** The gamma trait exposes only operations its consumers need. Concrete types also have small APIs.
- **DIP.** Follow the dependency direction in [architecture](architecture.md).

## Quality and performance

- DRY for established business rules and invariants. Extract when semantic duplication is real and the contract is clear.
- KISS and YAGNI. Choose the smallest complete solution under the [repository constraints](../AGENTS.md#hard-constraints).
- Make invalid states unrepresentable and ownership explicit. Use RAII and prefer code verified by types and tests.
- Measure the effect of additional runtime, locks, caches and dependencies before adopting them. Follow [the SDLC](sdlc.md) for evidence and harness improvement.
