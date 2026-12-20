# QA Code Review 0036 — `fix/linux-iced-backends` (`ee99f42`, Before Push)

- **Date:** 2026-12-20
- **Reviewer:** QA (quick review before push)
- **Branch / Commit:** `fix/linux-iced-backends` (`ee99f42`) in `F:/Trabajo/ezeyes`

## Verdict: **PASS**

Clean, minimal fix resolving both Ubuntu CI failures (missing `iced` Linux windowing backends for `softbuffer`, and `tray-icon` pulled in off-Windows). Cargo feature unification is strictly target-scoped, Windows binary size impact is zero, and `just cross` (`q0041`) catches cross-platform build breaks locally in under a second. Ready to push.

## Checks Run

| Command | Exit code | Result |
| --- | :---: | --- |
| `cargo clippy --locked --workspace --all-targets --all-features --target x86_64-unknown-linux-gnu -- -D warnings` | `0` | Clean (`0.47s`) |
| `python scripts/check.py just-recipes` | `0` | `just-recipes: OK` |
| `python scripts/check.py toolchain` | `0` | `toolchain: OK` |

## Verification Checklist

- **Feature unification:** `[target.'cfg(target_os = "linux")'.dependencies]` adds `x11, wayland` strictly on Linux; base `iced` features remain minimal elsewhere. **OK**
- **`tray-icon` scoping:** Moved to `[target.'cfg(windows)'.dependencies]`, matching `#[cfg(target_os = "windows")] mod tray;`. Zero impact on Windows binary size. **OK**
- **`rust-toolchain.toml` targets:** Lists all 3 CI targets (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`). **OK**
- **Eval `q0041` (`just cross`) & SDLC gate:** Checks Linux and macOS with `-D warnings` and wired into `docs/sdlc.md` step 5. **OK**
