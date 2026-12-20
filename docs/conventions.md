# Rust conventions

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) and the [repository constraints](../AGENTS.md#hard-constraints).
- Use `snake_case` for files, modules, functions and variables, `UpperCamelCase` for structs, enums and traits, and `SCREAMING_SNAKE_CASE` for constants. Use Rust acronym casing (`DisplayId`, `RgbRamp`) and conversion conventions (`as_*`, `to_*`, `into_*`, `From`, `TryFrom`).
- Keep few cohesive files and one responsibility per small module. Prefer short names like `Preset`, `Ramp`, `Schedule`, `Config`. Avoid redundant Manager, Helper, Impl or Service prefixes/suffixes unless justified. Module context conveys meaning.
- Each crate exposes a small API in `src/lib.rs`. Modules are private by default, `pub(crate)` where sufficient, `pub` for cross-crate contracts. Use `foo.rs` and `foo/bar.rs` for child modules. Unit tests live beside their modules; integration tests in `tests/`.
- Model invariants with types, enums and validated constructors. Borrow `&T`, `&str`, `&[T]` when ownership adds no value. Prefer readable iterators and minimize hot-path allocations.
- Document public contracts, units, errors and `# Safety` for unsafe functions. Keep comments focused on intent and invariants.
- Justify dependencies by need, cost, licensing and maintenance. Retain `Cargo.lock` for reproducibility.
- Stable rustfmt and pedantic Clippy with warnings denied. Use localized, justified `#[expect(..., reason = "...")]` for exceptional lints. Architecture reviews safety invariants.
- Follow the [regression naming convention](../tests/regressions/README.md).
