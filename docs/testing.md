# Testing

The deterministic suite runs without a display, network or elevated rights. Hardware checks are opt-in and excluded from `just test` and the all-features CI suite. Each Given/When/Then criterion in `docs/specs/` maps to at least one test at the lowest fitting layer, written failing first ([SDLC](sdlc.md)).

## Pyramid

| Layer | Where | Tools | Covers |
| --- | --- | --- | --- |
| Unit + property | `crates/*/src`, `crates/*/tests` | `#[test]`, `proptest` | Color math, interpolation, schedule rules |
| Snapshot | same | `insta` | LUT/ramp output, UI state (view model, not pixels) |
| Integration | `crates/ezeyes-core/tests`, `app/tests` | `testing::{FakeClock, FakeGamma}` | Use cases and scheduler against the fake backend |
| Contract | `testing::contract` | one call per backend | Every `Gamma` implementation obeys the port |
| Regression evals | `tests/regressions/` | any of the above | One test per fixed bug |
| Smoke | `app/tests/smoke.rs` | process spawn | Binary starts and exits cleanly |
| Hardware (opt-in) | `crates/ezeyes-platform/tests` | `#[ignore]` | Real gamma, hotplug, restore on exit |

Prefer the lowest layer that can reproduce the behavior.

## Test support

`ezeyes-core` exposes `testing` behind the `testing` feature. App enables it through its dev-dependency. Normal release builds do not enable it.

- `FakeClock`: time moves only through `advance`. Pass its time to pure decision functions and inject `&impl Clock` where the scheduler needs a clock source.
- `FakeGamma`: implements `Gamma`, records successful `applied` ramps and `restored` ids in order. Start with `with_ramps` for heterogeneous displays and non-linear calibration. Assert exact current ramps and the write history.
- `contract(&mut backend, len)`: the shared contract (see below).

Dev-dependencies are `proptest` for core properties and `insta` for core and app snapshots. The lockfile fixes their versions. Add others only with justification.

Run `cargo test --locked -p ezeyes-core` for pure tests, `cargo test --locked -p ezeyes-core --features testing` for the fake and shared contract, and `cargo test --locked -p ezeyes --test regressions` for regression evals. `cargo test --locked --workspace --all-features` runs all deterministic tests.

## Integration tests

Drive the normal use-case entry point using a fresh fake clock and backend, then assert decisions, confirmed state, and writes. Cover capture before write, capture failure (zero writes), repeated presets, mixed ramp sizes, partial failure and rollback, restore failure and retry, cancellation, stale ticks, slider coalescing, and shutdown with pending work. Use explicit event sequences for races. Assert the exact original calibration after restore and no writes from a cancelled transition. Add controlled failure injection when a production port exposes those failures.

## Property tests

Use properties for color math and interpolation. Assert monotonic ramp channels, correct length and endpoints, finite bounded RGB factors, exact neutral behavior, and interpolation endpoints and bounded intermediates in both directions, including zero duration. Cover boundary temperatures and brightness, LUT knots and rounding near integer limits with explicit examples. Use the chosen formula's documented tolerance for floating-point comparisons. Rules

- Generate inputs with `proptest` strategies and pin `rng_seed: RngSeed::Fixed(...)`, `rng_algorithm: RngAlgorithm::ChaCha` and the case count. Use 256 cases unless the property warrants a different count.
- Disable implicit failure persistence (`failure_persistence: None`). Save minimized failing inputs as explicit regression evals so they run on every invocation.
- The executable example in [ramp.rs](../crates/ezeyes-core/tests/ramp.rs) checks the identity LUT over generated lengths. Add interpolation properties against the public color and transition APIs when they land.

## Snapshots

Use `insta` for exact quantized LUT/ramp output across presets and ramp sizes, and for UI state after deterministic Iced message sequences (including pending, applied, unavailable and failed states). Assert the stable view model with sorted collections and normalized units. Keep snapshots next to the test in `snapshots/`. Avoid native handles, local paths, pixels, wall-clock values and other environment-dependent output. Review snapshot diffs against the expected behavior and accept changes deliberately with `cargo insta review`. Never auto-accept in CI. The identity-ramp snapshot is an executable example.

## Contract tests

Every `Gamma` backend must pass `testing::contract`:

1. On a supported session with a connected display, `displays()` returns its id. Ids are unique.
2. `apply` then `restore` succeeds. The first apply captures the original ramp.
3. Repeated `restore` succeeds without changing the original calibration.
4. Unknown id yields `NoDisplay`; wrong or ragged (mismatched channel) ramp length yields `BadRamp`. A rejected write never alters the ramp.

The fake passes the shared return-value contract in `ezeyes-core/tests`. Every real backend calls it from an ignored hardware test with a supported display and its negotiated ramp length. A native readback or equivalent protocol confirmation must independently establish non-linear baseline capture, exact restoration and unchanged ramp on rejection, since the current port exposes no readback. Exercise unsupported sessions, hotplug and connection loss separately with typed errors. When multiple displays are supported, check independent calibration and sizing per display. Test deterministic error mapping with controlled adapter inputs.

## Hardware tests

Mark every test that touches real displays with `#[ignore = "needs display"]`, including hardware-feature tests because CI enables all features. Run a named native contract only on an authorized test machine, for example `cargo test --locked -p ezeyes-platform --all-features --test <target> <test_name> -- --ignored --test-threads=1`. Restore original gamma on every success, error and unwind path with the backend's restoration guard. Record OS, GPU, display, compositor, capabilities, measured restoration and result in the issue. Check Windows SDR/HDR, X11, supported and unsupported Wayland sessions, and macOS as applicable. Hardware verification is separate evidence from deterministic CI.

## Determinism rules

- Time: inject instants or `Clock`; use controlled elapsed time for durations and explicit civil time/timezone fixtures for schedule boundaries, DST and clock jumps.
- No `sleep`, timeouts or polling; advance the fake clock instead.
- No randomness without a fixed seed; prefer `proptest`.
- No network or environment-dependent inputs. Use checked-in fixtures and isolated per-test temporary directories for persistence tests.
- Tests are order-independent and parallel-safe: no shared globals, no fixed ports or paths.
- Tests return `Result` rather than indexing or unwrapping where lints apply; assertions are fine.
- Treat every flaky test as a bug and replace unstable assumptions with controlled inputs and explicit assertions.

## Bug to eval workflow

1. Reproduce the bug as a failing deterministic test before fixing it.
2. Name it `<issue-id>_<slug>` (for example `i42_restore_after_failed_apply`): file `tests/regressions/<issue-id>_<slug>.rs`, module declared in `main.rs`. Copy `tests/regressions/TEMPLATE.rs.txt`.
3. Fix the code; the test now passes. Commit test and fix together, with the issue id in the message.
4. QA and review findings follow the same path. For harness findings, exercise the relevant check with a controlled fixture. A finding without an eval is not closed.
5. Never delete a regression eval; if behavior intentionally changes, edit it and say why in the commit.
