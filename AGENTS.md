# ezeyes

Lightweight desktop application in Rust stable (edition 2024) and Iced. Goal: blue-light filtering through gamma ramps on Windows, Linux (X11 and Wayland), and macOS, with presets and scheduled transitions.

This file is the canonical repository entry point. Follow linked rules for the task at hand. Record durable decisions in Git. All repository content must be in English.

## Session start

1. Read [progress](docs/progress.md), [SDLC](docs/sdlc.md), and [features](docs/features.json).
2. Inspect `git status --short` and `git log -5 --oneline` (initial repository may have no commits).
3. Run `just init` to check the baseline and record existing failures.
4. Identify the issue, acceptance evidence, scope and owned files. Read applicable docs and skills.

## Hard constraints

- Follow the three-crate [architecture](docs/architecture.md).
- Ultra-minimal code: few cohesive files, small modules, short consistent names, no speculative abstraction. Traits require multiple real implementations, with the explicitly required Clock seam for deterministic time.
- Follow the [single-writer](docs/concurrency.md) and [restoration](docs/error-handling.md#restoration-protocol) contracts.
- No production `unwrap`, `expect`, intentional panic or unsafe business logic. Encapsulate and justify native FFI in platform.
- Maximum 300 lines per Rust file, approximately 50 per function. Measure idle CPU, memory, latency and release size.
- Every bug and every review/QA finding MUST become a deterministic regression test or harness eval, committed with its fix. See [testing](docs/testing.md) and [regressions](tests/regressions/README.md).
- Follow the [determinism rules](docs/testing.md#determinism-rules), including opt-in hardware tests.
- Respect [team ownership](docs/team.md) and the [SDLC](docs/sdlc.md): spec first (user stories + Given/When/Then in `docs/specs/`), then TDD, then review before any push.

## Read on demand

| Document | When to read |
| --- | --- |
| [Architecture](docs/architecture.md) | Crate boundaries, gamma port, composition |
| [Conventions](docs/conventions.md) | Any Rust change |
| [Antipatterns](docs/antipatterns.md) | Implementation and review |
| [Principles](docs/principles.md) | Design decisions |
| [Error handling](docs/error-handling.md) | Failures, recovery, RAII |
| [Concurrency](docs/concurrency.md) | Scheduler, IO, events, gamma |
| [Testing](docs/testing.md) | Behavioral changes, deterministic tests and evals |
| [SDLC](docs/sdlc.md) | Start, review, delivery and maintenance |
| [Team](docs/team.md) | Assignment, ownership and handoff |
| [ADR-0001](docs/adr/0001-stack.md) | Stack decisions |
| [Research](docs/architecture.md#verification) | Color science and platform APIs |
| [.claude/skills/](.claude/skills/) | Task-specific procedures |

## Commands

Development requires Rust through rustup, Git, Python 3, just and cargo-deny. The toolchain file selects stable and required components.

Install the missing Cargo tools with `cargo install --locked just cargo-deny`. Add Cargo's `bin` directory to PATH (`%USERPROFILE%\.cargo\bin` on Windows, `~/.cargo/bin` on macOS/Linux by default). Verify with `just --version` and `cargo deny --version`.

- `just fmt`, `just lint`, `just test`; deterministic suite through `just deterministic`.
- `just file-size` and `just architecture` check file size and crate boundaries.
- `just check-all` runs CI gates.
- `cargo run --locked -p ezeyes` runs the workspace binary.

Before handoff, run applicable checks, record actual results and blockers, and follow the [definition of Done](docs/sdlc.md#definition-of-done). Architecture changes require an ADR.
