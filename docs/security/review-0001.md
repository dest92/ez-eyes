# Security Review 0001 — `ezeyes`

- **Date:** 2026-12-20
- **Role:** Independent Security Reviewer (Phase 1: review only — no code modified)
- **Branch / Worktree:** `sec/review-1` (`F:\Trabajo\ezeyes-sec`)
- **Commit / Git Note:** Git worktree metadata points to `F:/Trabajo/ezeyes/.git/worktrees/ezeyes-sec`, outside the review sandbox; code reviewed directly from the working tree.
- **Scope:** All `unsafe`/FFI code, UAC elevation path, IPC/single-instance, TOML config and CLI parsing, panic/restore & brightness floor invariants, supply chain (`cargo deny`, `cargo tree -d`, `build.rs`, proc-macros), and workspace safety lints.

## 1. Executive Summary

| Severity | Count |
| --- | ---: |
| Critical | 0 |
| High | 0 |
| Medium | 4 |
| Low | 9 |
| Info | 4 |
| **Total** | **17** |

The overall security posture of `ezeyes` is **strong for a local desktop utility**:
- `ezeyes-core` and `app` contain **zero `unsafe` blocks**.
- `x11.rs` and `wayland.rs` are pure Rust with **zero `unsafe` blocks**.
- All `unsafe` code is isolated to `crates/ezeyes-platform/src/windows_gdi.rs` and `crates/ezeyes-platform/src/macos.rs` (`mod imp::ffi`), both of which enable `#![deny(clippy::undocumented_unsafe_blocks)]`.
- Gamma ramp buffer layouts (`3 × 256` `u16` = 1536 bytes on Win32; `f32` tables matching `CGDisplayGammaTableCapacity` on macOS) match native API contracts, and GDI `HDC` / event `HANDLE` values are properly managed via RAII `Drop` guards.
- The UAC elevation path (`unlock_gamma_range`) uses only static compile-time UTF-16 literals and is reachable solely via an explicit user button click (`Msg::UnlockFullRange`).
- `Tone::new` enforces a hard `MIN_BRIGHTNESS = 0.15` (15%) floor and `MIN_KELVIN = 1000` (red channel stays ≥ 15%), preventing a corrupted config from blacking out the display.
- `cargo deny --locked check` reports **0 advisories, 0 yanked crates, bans ok, sources ok** (3 transitive license rejections against `deny.toml`).

No Critical or High vulnerabilities were found. The 4 Medium findings concern binary path qualification under UAC elevation, predictable Wayland temp file creation, unbounded config file reads, and cross-platform `single-instance` squatting/CWD behavior.

## 2. Threat Model

**Deployment profile:** Local, single-user desktop application running unprivileged under the interactive user's session. Windows is the primary target; Linux (X11/Wayland) and macOS backends are present.

| Trust boundary | Assets | Threat actors & realistic risks | Out of scope |
| --- | --- | --- | --- |
| User config (`config.toml`) | Display usability, memory stability | Corrupted/crafted TOML, oversized file, symlink in user config dir | Remote network attackers (app has no network stack) |
| CLI arguments | Display state, process lifecycle | Unexpected flags, `--reset` racing a running instance | Privilege escalation from unauthenticated network |
| Local IPC (`Local\ezeyes-focus-event`, `single-instance`) | Availability, UI focus | Same-session process or other local user (Linux abstract socket) squatting names to DoS startup or spamming focus wakeups | Kernel/OS compromise |
| UAC elevation (`ShellExecuteW("runas", ...)`) | System integrity (`HKLM\...\ICM`) | Binary planting / PATH hijacking if an elevated binary is invoked without a full system path | Compromised Administrator account |
| Native FFI (`windows_gdi.rs`, `macos.rs`) | Memory safety, display calibration | Unwind across `extern "system"` callback, handle/DC leaks, buffer mismatch | Malicious GPU driver / compositor |
| Supply chain (`Cargo.lock`, `build.rs`, proc-macros) | Build & runtime integrity | Vulnerable/yanked crates, unreviewed licenses, duplicate legacy crates | Compromised upstream crates.io / GitHub |

## 3. Findings Table

| ID | Severity | Location | Issue | Exploit / Impact | Recommended Fix | Required Eval ID |
| --- | --- | --- | --- | --- | --- | --- |
| SEC-001 | Medium | `crates/ezeyes-platform/src/windows_gdi.rs:191-196` | Unqualified `reg.exe` passed to `ShellExecuteW` with `"runas"` verb. | Relies on `ShellExecuteW` search path resolution. In environments with attacker-influenced `CWD` or `PATH`, a planted `reg.exe` could execute with elevated UAC privileges. | Resolve `%SystemRoot%\System32\reg.exe` explicitly via `GetSystemDirectoryW` (or write the `DWORD` directly via Win32 `RegOpenKeyExW` / `RegSetValueExW` in a separate elevated helper). | `s0001_unlock_uses_qualified_system_path` |
| SEC-002 | Medium | `crates/ezeyes-platform/src/wayland.rs:88-96` | `write_temp_fd` creates predictable path `ezeyes-gamma-<pid>-<seq>` in `std::env::temp_dir()`. | Although `create_new(true)` (`O_CREAT\|O_EXCL`) blocks symlink following, another local user on shared `/tmp` can pre-create the file to DoS gamma application. If `remove_file` fails, the file is left on disk; default umask may briefly expose it. | Use `memfd_create` / anonymous `O_TMPFILE`, or `tempfile::tempfile_in(xdg_runtime_dir)` (no directory entry, automatic cleanup, restricted permissions). | `s0002_wayland_temp_fd_unpredictable` |
| SEC-003 | Medium | `app/src/config.rs:78` | `load()` calls `fs::read_to_string(path)` with no file-type check or byte-size limit. | A huge file (or FIFO/device symlink on Unix) causes unbounded memory allocation or indefinite blocking before TOML parsing runs. | Open with `File::open`, verify `metadata.is_file()`, and read at most `MAX_CONFIG_BYTES + 1` (e.g., 64 KiB) via `Read::take`, returning a typed `ConfigError` when exceeded. | `s0003_config_rejects_oversized_file` |
| SEC-004 | Medium | `app/src/main.rs:25,58` (`single-instance v0.3.3`) | `single-instance` crate limitations across platforms: Windows uses unqualified `"ezeyes-single-instance"` mutex with default DACL; Linux binds global abstract Unix socket `\0ezeyes-single-instance` (no UID scoping); macOS treats name directly as a relative file path in CWD. | On Linux, any other local user can squat the abstract socket and permanently block startup (DoS). On Windows, same-session processes can squat the mutex. On macOS, launching from two CWDs breaks single-instance enforcement and creates `./ezeyes-single-instance` files. | Replace `single-instance` with a small platform-native lock (already have `windows 0.62` on Windows): `Local\ezeyes-single-instance` on Windows; lock file in `XDG_RUNTIME_DIR` (`0600`) on Linux; lock file in `ProjectDirs::cache_dir()`/`runtime_dir()` on macOS. This also removes legacy `winapi` and `thiserror 1.0`. | `s0004_single_instance_user_scoped` |
| SEC-005 | Low | `crates/ezeyes-platform/src/windows_gdi.rs:52-87` | `unsafe extern "system" fn monitor_enum_proc` lacks a `# Safety` doc comment and `std::panic::catch_unwind` guard. | Unwinding out of an `extern "system"` callback passed to Win32 `EnumDisplayMonitors` is UB / aborts the process. Missing `# Safety` obscures the `lparam` aliasing/validity contract. | Add `# Safety` documentation specifying `lparam` invariants, and wrap the body in `std::panic::catch_unwind` returning `BOOL(0)` on panic. | `s0005_monitor_enum_safety_doc_and_guard` |
| SEC-006 | Low | `crates/ezeyes-platform/src/windows_gdi.rs:189-203` | `unlock_gamma_range()` passes `SW_HIDE` to `ShellExecuteW` and only checks `result.0 as usize > 32`. | Hides the elevated command execution/error output from the user and cannot confirm whether `reg.exe` exited with status `0` (may report `UnlockEnabled` even if `reg.exe` failed). | Use `ShellExecuteExW` with `SEE_MASK_NOCLOSEPROCESS`, wait briefly (or on a background thread) and check `GetExitCodeProcess == 0`, or write the value directly via Registry APIs. Avoid hiding errors. | `s0006_unlock_checks_exit_status` |
| SEC-007 | Low | `crates/ezeyes-platform/src/windows_gdi.rs:132-182`, `app/src/bg.rs:146-160` | Predictable `Local\ezeyes-focus-event` name; `CreateEventW` does not check `ERROR_ALREADY_EXISTS`; listener loop has no rate limit. | Any same-session process with modify rights can repeatedly signal the event to spam-focus the settings window or pre-create the event before startup. | Check `GetLastError() == ERROR_ALREADY_EXISTS` (or derive a per-user/sid-scoped name or explicit DACL) and debounce/rate-limit focus notifications in `spawn_focus_listener`. | `s0007_focus_event_rate_limited` |
| SEC-008 | Low | `app/src/config.rs:116-117` | `save()` writes to predictable `config.toml.tmp` via `fs::write`. | If a symlink exists at `config.toml.tmp` in the user config dir, `fs::write` follows it and truncates the target file. | Create the temp file with `OpenOptions::new().write(true).create_new(true)` and a unique suffix (or `tempfile::NamedTempFile::new_in(dir)`) before atomic rename. | `s0008_config_save_no_predictable_tmp` |
| SEC-009 | Low | `app/src/config.rs:219,221`, `crates/ezeyes-core/src/schedule.rs:88-112` | `schema_version` is discarded (`let _ = self.schema_version;`), and `Schedule::new` / `RawConfig::into_domain` impose no upper bound on `entries.len()`. | Future incompatible config versions are silently parsed with wrong defaults; a crafted TOML with thousands of entries wastes memory and CPU on every 30 s tick. | Reject unsupported `schema_version != SCHEMA_VERSION` with a typed `ConfigError`, and cap schedule entries (e.g., `MAX_SCHEDULE_ENTRIES = 64`). | `s0009_config_checks_schema_and_entry_cap` |
| SEC-010 | Low | `crates/ezeyes-core/src/preset.rs:94-118` | Public `Tone::interpolate(from, to, t)` does not guard against `NaN` `t`. | `NaN <= 0.0` and `NaN >= 1.0` are both `false`; `f64::NAN.clamp(...)` returns `NaN`, producing `kelvin = 0` and `brightness = NaN` (bypasses `Tone` invariants). Current callers clamp `progress`, so unreachable today. | Guard with `if !t.is_finite() || t <= 0.0 { return from; }` at the start of `Tone::interpolate`. | `s0010_tone_interpolate_handles_nan` |
| SEC-011 | Low | `app/src/worker.rs:76-89, 163-166` | `trigger_panic_shutdown()` sets `AtomicBool` and calls `Condvar::notify_one()` without holding the mutex. | Theoretical lost-wakeup window if the writer checks `shutdown` just before entering `wait()`. Restoration could be delayed until the next event (e.g., 30 s tick) or process drop. | Keep the lock-free panic hook (to avoid deadlock), and switch `wait_for_work` to `wait_timeout` (e.g., 100–250 ms) so shutdown is always observed promptly even after a missed notify. | `s0011_panic_shutdown_no_lost_wakeup` |
| SEC-012 | Low | `deny.toml:5-16` | `cargo deny --locked check` fails license gate on 3 transitive crates: `clipboard-win v5.5.0` (`BSL-1.0`), `error-code v3.4.0` (`BSL-1.0`), `option-ext v0.2.0` (`MPL-2.0`). | CI `just check-all` fails the `deny` gate until those permissive/weak-copyleft licenses are explicitly reviewed and either allowed in `deny.toml` or replaced. | Document license review decision and add `"BSL-1.0"` and `"MPL-2.0"` to `deny.toml` (or add targeted `exceptions` entries if keeping strict defaults). | `s0012_cargo_deny_passes` |
| SEC-013 | Low | `app/src/startup.rs:23-34`, `app/src/main.rs:51-56` | `--reset` runs before `SingleInstance::new(...)`, and unknown CLI flags are silently ignored. | Running `ezeyes --reset` while another instance is active resets gamma out-of-band; the running instance re-applies its tone on the next tick. Typos like `--minized` silently open the settings window. | Document or coordinate `--reset` with the running instance (or warn when active), and consider rejecting unknown CLI flags with non-zero exit code. | `s0013_cli_flags_documented_or_strict` |
| SEC-014 | Info | `crates/ezeyes-platform/src/windows_gdi.rs:41-50` | `open_display_dc` encodes `device` with a trailing NUL without rejecting interior NULs. | Safe today because `device` comes from `GetMonitorInfoW`. Defense-in-depth if ever passed external strings. | Reject `device.contains('\0')` with `Error::NoDisplay`. | — |
| SEC-015 | Info | `crates/ezeyes-platform/src/windows_gdi.rs:119-129` | `local_utc_offset_secs` does not explicitly check `TIME_ZONE_ID_INVALID` (`u32::MAX`). | Falls through to `_ => info.Bias` (0), so no UB or panic; only silently uses UTC+0 on error. | Comment or handle `TIME_ZONE_ID_INVALID` explicitly. | — |
| SEC-016 | Info | `crates/ezeyes-platform/src/macos.rs:113-124` | `active_displays()` allocates `vec![0u32; count as usize]` directly from `CGGetActiveDisplayList`. | Trusted OS value, unlikely to be huge, but lacks a defensive sanity cap. | Clamp/check `count` against a reasonable upper bound (e.g., 1024). | — |
| SEC-017 | Info | `Cargo.toml:20-31` | Workspace lints do not yet enforce `unsafe_op_in_unsafe_fn`, `clippy::undocumented_unsafe_blocks`, `clippy::multiple_unsafe_ops_per_block`, or `clippy::missing_safety_doc`. | Future `unsafe` additions outside `windows_gdi.rs`/`macos.rs` rely on per-file attributes rather than workspace policy. | Enable all four lints workspace-wide (see Section 6). | — |

## 4. Detailed Verification Notes by Scope Area

### 4.1 `unsafe` & FFI Audit
- **`crates/ezeyes-core/`**: 0 `unsafe` hits.
- **`app/`**: 0 `unsafe` hits.
- **`crates/ezeyes-platform/src/x11.rs`**: 0 `unsafe` hits (pure-Rust `x11rb`).
- **`crates/ezeyes-platform/src/wayland.rs`**: 0 `unsafe` hits (pure-Rust `wayland-client` + `wayland-protocols-wlr`).
- **`crates/ezeyes-platform/src/windows_gdi.rs`** (13 `unsafe` blocks, 1 `unsafe extern "system" fn`, 1 `unsafe impl Send`):
  - `#![allow(unsafe_code)]` and `#![deny(clippy::undocumented_unsafe_blocks)]` at lines 3–4.
  - `DcGuard` (`DeleteDC` at line 36): guarded by `!self.0.is_invalid()`. Sound RAII.
  - `open_display_dc` (`CreateDCW` at line 45): UTF-16 null-terminated slice lives across call; checks `hdc.is_invalid()`.
  - `monitor_enum_proc` (`GetMonitorInfoW` at line 68, pointer cast at line 81): signature matches Win32 `MONITORENUMPROC`; `cbSize` set to `size_of::<MONITORINFOEXW>() as u32`; checks `lparam.0 == 0`. Missing `# Safety` doc and `catch_unwind` (`SEC-005`).
  - `enum_display_names` (`EnumDisplayMonitors` at line 93): synchronous callback; `names` outlives call.
  - `get_gamma_ramp` / `set_gamma_ramp` (lines 105, 113): `RawRamp = [[u16; 256]; 3]` = 1536 bytes, matching Win32 `RAMP` (`WORD[3][256]`) size and 2-byte alignment exactly. `windows.rs:39-46` enforces exact `[256, 256, 256]` lengths before crossing FFI.
  - `local_utc_offset_secs` (`GetTimeZoneInformation` at line 122): initialized `TIME_ZONE_INFORMATION::default()`.
  - `unsafe impl Send for FocusEvent` (line 138): Win32 kernel event `HANDLE` is thread-transferable; not `Sync`. Sound.
  - `FocusEvent::create` / `wait` / `Drop` / `signal_focus_window` (lines 145, 157, 165, 174, 178, 180): static `PCWSTR`, minimal `EVENT_MODIFY_STATE` right, handles closed on every path.
  - `unlock_gamma_range` (`ShellExecuteW` at line 196): static strings only (`SEC-001`, `SEC-006`).
- **`crates/ezeyes-platform/src/macos.rs`** (4 `unsafe` blocks inside `mod imp::ffi`):
  - `#![allow(unsafe_code)]` and `#![deny(clippy::undocumented_unsafe_blocks)]` at lines 97–98 (minimal module scope).
  - `CGGetActiveDisplayList` (lines 115, 121): two-step query + sized `Vec<u32>`.
  - `CGGetDisplayTransferByTable` (line 136): `r`, `g`, `b` allocated to `cap == cap_u32`; truncated to `n.min(cap)`.
  - `CGSetDisplayTransferByTable` (line 160): checks `len >= 2 && t.1.len() == len && t.2.len() == len`.

### 4.2 Privilege (`Unlock full range`)
- Only static compile-time strings are passed to `ShellExecuteW`:
  - verb: `runas`
  - file: `reg.exe` (should be qualified — `SEC-001`)
  - params: `add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ICM" /v GdiIccGammaRange /t REG_DWORD /d 256 /f`
- Zero config, CLI, or user input interpolation.
- Trigger chain: `app/src/ui/view.rs:88` button click → `Msg::UnlockFullRange` → `Cmd::UnlockFullRange` (`app/src/ui/state.rs:155`) → `ezeyes_platform::unlock_gamma_range()` (`app/src/main.rs:219`). Cannot be triggered without an explicit user click.

### 4.3 IPC & Single-Instance
- Named event `Local\ezeyes-focus-event`: scoped to current logon session, default security attributes, only triggers `Msg::TrayOpenSettings` (`SEC-007`).
- `single-instance v0.3.3`: cross-platform weaknesses noted in `SEC-004`.

### 4.4 Config & CLI Parsing
- `default_path()` uses `directories::ProjectDirs::from("", "", "ezeyes")`, no path traversal.
- Typed `serde` DTOs + `TryFrom`-style validation via `Tone::new`, `TimeOfDay::new`, `Schedule::new`; no `unwrap`/`expect`/`panic`.
- Gaps: unbounded read (`SEC-003`), predictable temp file (`SEC-008`), ignored `schema_version` / uncapped entries (`SEC-009`), `--reset` ordering & ignored flags (`SEC-013`).

### 4.5 Panic / Restore Paths & Brightness Floor
- `[profile.release]` sets `panic = "unwind"` (`Cargo.toml:39`).
- `Engine::drop`, `WindowsGamma::drop`, `MacosGamma::drop`, `X11Gamma::drop`, and `WaylandGamma::drop` all perform best-effort restoration without panicking.
- `MIN_BRIGHTNESS = 0.15` (15%) enforced in `Tone::new` (`preset.rs:5,62`), rejecting `NaN`, `±inf`, `0.0`, negatives, and `< 0.15`. UI slider (`view.rs:201`) enforces `15..=100`.
- `MIN_KELVIN = 1000` keeps the red channel at `1.0 * brightness` (≥ 15% of `u16::MAX`), so a corrupted config cannot drive the screen black.
- Minor gaps: `NaN` `t` in `Tone::interpolate` (`SEC-010`) and lost-wakeup race in lock-free panic hook (`SEC-011`).

## 5. Supply Chain & Dependency Audit

### 5.1 Direct Dependencies
- **`ezeyes-core`**: none (zero runtime dependencies; dev: `proptest`, `insta`).
- **`ezeyes-platform`**:
  - Windows: `windows 0.62.2` (minimal feature set)
  - Linux: `x11rb 0.13.2` (`randr`), `wayland-client 0.31.15`, `wayland-protocols-wlr 0.3.12` (`client`)
  - macOS: `objc2-core-graphics 0.3.2` (`CGDirectDisplay`, `CGError`)
- **`app` (`ezeyes`)**:
  - `directories 6.0.0`, `iced 0.14.0` (`tiny-skia`, `crisp`, `thread-pool`), `serde 1.0.230` (`derive`), `single-instance 0.3.3`, `thiserror 2.0.21`, `toml 1.2.3`, `tray-icon 0.28.0` (default-features off).
  - Windows `[build-dependencies]`: `winresource 0.1` (resolved `0.1.34`).
  - Dev: `ezeyes-core` (`testing`), `insta 1`.

### 5.2 `build.rs` Audit
- [app/build.rs](file:///F:/Trabajo/ezeyes-sec/app/build.rs) (14 lines): Windows-only (`CARGO_CFG_WINDOWS`); embeds `../assets/icon.ico` (8,786 bytes) via `winresource::WindowsResource`. No network calls, shell commands, or dynamic path input. Safe.

### 5.3 Proc-Macros (from `cargo tree -d --locked` / build graph)
- `serde_derive v1.0.230`, `thiserror-impl v2.0.21`, `thiserror-impl v1.0.69` (via `single-instance`), `windows-implement v0.60.2`, `windows-interface v0.59.3`, `zerocopy-derive v0.8.66`, `bytemuck_derive v1.12.1`, `futures-macro v0.3.34`, `yoke-derive v0.8.4`, `zerofrom-derive v0.1.8`, `tracing-attributes v0.1.32`. All well-known crates from crates.io.

### 5.4 `cargo deny --locked check` Results
Tool installed: `cargo-deny v0.22.3`.

```text
advisories ok, bans ok, licenses FAILED, sources ok
```

- **Advisories:** 0 vulnerabilities, 0 yanked crates.
- **Sources:** All crates originate from `https://github.com/rust-lang/crates.io-index`.
- **Bans:** Passed (`wildcards = "deny"` satisfied), with duplicate version warnings (see 5.5).
- **Licenses (FAILED — `SEC-012`):**
  - `clipboard-win v5.5.0` — `BSL-1.0` (via `window_clipboard` ← `iced_winit` ← `iced`)
  - `error-code v3.4.0` — `BSL-1.0` (via `clipboard-win`)
  - `option-ext v0.2.0` — `MPL-2.0` (via `dirs-sys` ← `directories`)

### 5.5 Duplicate Crates (`cargo tree -d --locked`)
Target (Windows) duplicates reported by `cargo tree -d --locked`:
- `font-types`: `0.10.1`, `0.12.7` (via `cosmic-text` / `swash` / `harfrust`)
- `read-fonts`: `0.35.0`, `0.47.0`
- `skrifa`: `0.37.0`, `0.50.0`
- `rustc-hash`: `1.1.0`, `2.1.5` (`cosmic-text` vs `iced_*`)
- `serde_core`: `1.0.230` (two feature graphs)
- `syn`: `2.0.119`, `3.0.10`
- `thiserror` / `thiserror-impl`: `1.0.69` (via `single-instance`), `2.0.21` (workspace & `iced`)
- `toml`: `1.2.3+spec-1.1.0` (normal + build-dep feature graphs)
- `windows-link`: `0.2.1`, `0.101.0` (`windows` vs `dirs-sys`)
- `windows-sys`: `0.52.0`, `0.61.2`, `0.101.0` (`winit` / `tray-icon` / `dirs-sys`)

Cross-target duplicates also warned by `cargo deny` include `bitflags` (`1.3.2`, `2.13.2`), `windows-link` (`0.100.0`), and `windows-sys` (`0.59.0`). Removing `single-instance` (`SEC-004`) eliminates `thiserror 1.0.69`, `winapi`, and `widestring` on Windows.

## 6. Recommended Workspace Lints (`SEC-017`)

Add the following to root [Cargo.toml](file:///F:/Trabajo/ezeyes-sec/Cargo.toml):

```toml
[workspace.lints.rust]
unsafe_code = "deny"
unused_must_use = "deny"
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
# ...existing lints...
undocumented_unsafe_blocks = "deny"
multiple_unsafe_ops_per_block = "deny"
missing_safety_doc = "deny"
```

This promotes the existing per-file `undocumented_unsafe_blocks` discipline to the entire workspace and prevents new `unsafe` functions or blocks from omitting `# Safety` documentation or bundling multiple unsafe operations into one block.

## 7. Next Steps (Phase 2)

1. Prioritize Medium fixes (`SEC-001`–`SEC-004`) and the `deny.toml` license decision (`SEC-012`) before release.
2. Add the corresponding regression/security eval tests (`s0001`–`s0013`) with each fix per [docs/testing.md](../testing.md).
3. Enable the workspace safety lints in `Cargo.toml` (`SEC-017`).
