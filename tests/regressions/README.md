# Regression evals

Every bug and every review/QA finding becomes a deterministic test here, committed with its fix.
Convention and rules: [docs/testing.md](../../docs/testing.md).

- Layout: one file per issue, `tests/regressions/<issue-id>_<slug>.rs`, registered in `main.rs`
  as `mod <issue_id>_<slug>;`. Issue ids are lowercase (`t0000`, `i42`); slugs are snake_case.
- The crate target is `regressions` (`cargo test --locked -p ezeyes --test regressions`), included in the workspace suite.
- Copy [TEMPLATE.rs.txt](TEMPLATE.rs.txt). Keep the file small, link the issue in the header,
  and assert the behavior that failed. The test must fail without the fix.
- Use `ezeyes_core::testing` (fake clock, fake gamma). No sleeps, network, real time or hardware.
- For pure-logic bugs, register a test in the owning crate when necessary and link its path here. Use the same naming convention.
- `t0000_restore_after_failed_apply.rs` shows the pattern with an in-memory calibrated ramp and a fake clock. `t0001_max_display_id.rs` and `t0002_clock_overflow.rs` cover boundaries found in the harness.
