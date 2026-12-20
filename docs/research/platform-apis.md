# Technical Research: Platform APIs, GUI Ecosystem, and Adapter Architecture (`ezeyes`)

> **Research cutoff date:** December 2026  
> **Status:** Research and architectural recommendation document (no code implementation)  
> **Scope:** Windows, Linux (X11 and Wayland), and macOS

---

## 1. Executive Summary and `ezeyes` Workspace Context

The goal of `ezeyes` is to deliver a cross-platform blue light filter in **Rust stable**, **ultra-lightweight** in idle memory and binary size, featuring an **Iced** interface resident in the system tray, presets, and scheduled transitions by clock time or solar position.

The recommended design aligns directly with the constraints already configured in the root workspace:

| File / Setting | Current value | Direct architectural implication |
| --- | --- | --- |
| `Cargo.toml` (`[workspace]`) | `edition = "2024"`, `resolver = "3"` | Enables modern crates on the Rust 2024 track (`windows` `0.101`, `iced` `0.14`, etc.). |
| `Cargo.toml` (members) | `ezeyes-core` (`crates/ezeyes-core`), `ezeyes-platform` (`crates/ezeyes-platform`), `ezeyes` (`app`) | Minimal 3-crate hexagonal architecture per [ADR-0001](../adr/0001-stack.md): pure domain and application in `ezeyes-core`, OS/FFI adapters in `ezeyes-platform`, binary, UI, and infrastructure in `ezeyes`. |
| `[workspace.lints.rust]` | `unsafe_code = "deny"`, `unused_must_use = "deny"` | Only minimal, auditable FFI modules inside `ezeyes-platform` may enable `#[allow(unsafe_code)]` with documented `// SAFETY:` invariants. |
| `[workspace.lints.clippy]` | `all = "deny"`, `pedantic = "deny"`, `unwrap_used = "deny"`, `expect_used = "deny"`, `panic = "deny"`, `indexing_slicing = "deny"` | All platform APIs and utilities must return typed `Result<T, E>`, with no unchecked indexing (`get()` / safe slices). |
| `[profile.release]` | `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "unwind"` | `panic = "unwind"` is explicitly preserved so RAII (`Drop`) guards can restore gamma ramps if a panic occurs at runtime. |
| `deny.toml` | Allowed licenses: `Apache-2.0`, `MIT`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unicode-3.0`, `Zlib`. `wildcards = "deny"`, `multiple-versions = "warn"`. | Every proposed crate must use a compatible license and explicit version. Watch for duplicate `windows-sys` versions between `windows` and `tray-icon`/`muda`. |

### Key Conclusions

1. **Gamma per platform:** There is no single OS abstraction to safely adjust gamma tables under HDR. The pragmatic path for v1 is **GDI `SetDeviceGammaRamp`** (Windows SDR), **XRandR CRTC gamma** (Linux X11), **`wlr-gamma-control-unstable-v1`** (Wayland wlroots), **D-Bus delegation** (GNOME/KDE Plasma 6), and **`CGSetDisplayTransferByTable`** (macOS SDR), with automatic HDR detection and pausing.
2. **GUI and System Tray:** **Iced `0.14.0`** with **`iced::daemon`** and the **`tiny-skia`** renderer (`default-features = false`) offers the best balance of on-demand multi-window architecture, low idle memory footprint, and compact binary size. Pair it with **`tray-icon` `0.28.0`** (the `ksni` backend without GTK on Linux) and **`muda` `0.22`**.
3. **Modern Apple crates:** Avoid the legacy `core-graphics` crate (`servo/core-graphics-rs`, minimally maintained/deprecated) and adopt **`objc2-core-graphics` `0.3.2`** alongside `objc2-core-foundation`.
4. **Crash restoration:** No user-space mechanism protects against `SIGKILL` on X11, Windows, or macOS (unlike Wayland `wlr-gamma-control`, which restores automatically on socket close). Combine RAII (`Drop`), `panic::set_hook`, signal/session handlers, and an `ezeyes --reset` CLI command.

---

## 2. Gamma and Color Adjustment APIs by Platform

### 2.1 Windows

#### A. Win32 GDI: `GetDeviceGammaRamp` / `SetDeviceGammaRamp`
- **Mechanism:** Accepts an `HDC` associated with the monitor and a pointer to a struct holding three channels of 256 `u16` entries (`[u16; 256]` × 3, 1536 bytes total). Hardware/drivers map values from `0x0000` to `0xFFFF`.
- **Advantages:** Universal API on Windows SDR, minimal latency (sub-millisecond), supports smooth continuous transitions and multi-monitor enumeration via `EnumDisplayMonitors` / `EnumDisplayDevicesW` + `CreateDCW`.
- **Limitations and critical pitfalls:**
  - **Global volatility:** Exclusive fullscreen games, ColorSync/ICM profile updates, resolution change events (`WM_DISPLAYCHANGE`), sleep/resume (`WM_POWERBROADCAST`), and the compositor itself can overwrite the ramp without notifying the app.
  - **Range heuristic (~3400K):** By default, Windows enforces a monotonicity/range validation on `SetDeviceGammaRamp` that rejects or ignores ramps that are too warm (below ~3400K, where green and blue channels drop sharply). Unless unlocked, the call silently returns `FALSE` or produces broken colors/grayscale output.
  - **Registry unlock (`GdiIccGammaRange`):** Utilities such as `f.lux` and `Iris` request administrator elevation to write:
    ```text
    Path:  HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ICM
    Name:  GdiIccGammaRange
    Type:  REG_DWORD
    Value: 256 (decimal) / 0x00000100 (hex)
    ```
    Requires **administrator privileges and a system reboot** to take effect. `ezeyes` **must not modify `HKLM` automatically**; it should detect whether the key is present, report the ~3400K limit, and offer an optional explicit guide/action.
  - **HDR and Auto Color Management (ACM):** Microsoft explicitly recommends against using `SetDeviceGammaRamp` in modern HDR/ACM environments: behavior is undefined, and it is commonly ignored or causes severe *banding*/*posterization*.

#### B. Modern Pipeline: `MHC2` / ICC Profiles
- **What it is:** *Microsoft Hardware Calibration v2* (`MHC2`) is a private tag inside ICC v4 profiles supported by the *Windows Hardware Display Color Calibration Pipeline*. It allows programming a 3×3 matrix and hardware 1D LUTs compatible with SDR/ACM and HDR (sRGB, BT.1886, BT.2100 PQ/ST.2084).
- **Advantages:** The only path officially aligned with HDR and Auto Color Management on modern Windows 11; does not depend on legacy GDI heuristics or `GdiIccGammaRange`.
- **Disadvantages:** High complexity. Requires generating a valid binary ICC profile with an `MHC2` tag, registering/associating it with the monitor via WCS/ICM APIs (`InstallColorProfileW`, `WcsAssociateColorProfileWithDevice`), and managing cleanup on exit. Not designed for frame-by-frame animations, but rather discrete updates or stepped transitions (e.g., every several seconds or 50–100K steps).
- **Recommendation:** Evaluate as **Phase 2** (optional Windows HDR/ACM backend) after the base SDR flow is validated.

#### C. DXGI: `IDXGIOutput::SetGammaRamp`
- **What it is:** DirectX equivalent for applying gamma ramps at the DXGI output level.
- **Why reject as primary backend:** Intended for exclusive *fullscreen* applications and game presentation, not a persistent global desktop filter. It shares the same modern multi-monitor, DWM, ACM, and HDR issues as GDI while adding COM complexity and higher risk of conflicting with games.

---

### 2.2 Linux X11

#### XRandR CRTC Gamma
- **Core APIs:** `RRGetScreenResourcesCurrent`, `RRGetCrtcGammaSize`, `RRGetCrtcGamma`, `RRSetCrtcGamma`.
- **Mechanism:** Operates per CRTC (physical display controller bound to one or more outputs), using three `u16` arrays whose length varies by GPU and driver (typically **256** or **1024** entries).
- **Advantages:**
  - Superior to the obsolete `XF86VidMode` extension (which only handled a global ramp and had inconsistent multi-monitor support).
  - Native per-monitor control, no root privileges required, and low overhead.
  - Using `x11rb` (`0.14.0`, feature `randr`), it is 100% pure Rust (no linking against `libX11` or `libXrandr`).
- **Limitations:**
  - The X server **does not automatically restore gamma** if the process dies via crash or `SIGKILL`.
  - If a monitor changes mode or is connected/disconnected, CRTCs must be re-enumerated by listening to `ScreenChangeNotify` / `CrtcChangeNotify` events.

---

### 2.3 Linux Wayland

Wayland forbids arbitrary clients by design from inspecting or modifying the output pipeline of other clients. There is no single universal standard protocol for color temperature, resulting in a fragmented ecosystem:

| Environment / Compositor | Available mechanism | Arbitrary LUT | Per-monitor control | Auto-restore on death |
| --- | --- | :---: | :---: | :---: |
| **wlroots** (Sway, Hyprland, Wayfire, River, etc.) | `wlr-gamma-control-unstable-v1` | Yes (fd with RGB `u16`) | Yes (per `wl_output`) | **Yes** (compositor detects socket close) |
| **GNOME** (Mutter) | D-Bus `org.gnome.SettingsDaemon.Color` + `gsettings` | No | No (global) | Delegated to OS Night Light |
| **KDE Plasma 6** (KWin) | D-Bus `org.kde.KWin.NightLight` + `kwinrc` | No | No (global) | Delegated to OS Night Light |

#### A. Protocol `wlr-gamma-control-unstable-v1`
- **Interfaces:** `zwlr_gamma_control_manager_v1` and `zwlr_gamma_control_v1`.
- **Flow:**
  1. Obtain `wl_output`s from `wl_registry` and bind `zwlr_gamma_control_manager_v1`.
  2. Request a `zwlr_gamma_control_v1` object per output (`get_gamma_control`).
  3. Receive the `gamma_size(u32)` event with the expected length per channel.
  4. Create a temporary/in-memory file (`memfd` or equivalent) of size `3 * gamma_size * size_of::<u16>()`, write the R, G, B tables, and submit it with `set_gamma(fd)`.
- **Important rules:**
  - **Exclusive access:** Only **one** client may own gamma control for a given `wl_output`. If `wlsunset`, `gammastep`, or another instance is already active, the compositor responds with the `failed` event.
  - **Automatic restoration:** When the proxy is destroyed or the Wayland socket closes (including crash or `SIGKILL`), the compositor reverts the LUT to the default linear curve.
  - **Hardware caveat:** Proprietary NVIDIA drivers on Wayland have historically exhibited restrictions or bugs with gamma LUTs depending on driver and compositor versions; a `failed` event must be treated as a recoverable error without panicking.

#### B. GNOME (Mutter)
- Mutter **does not implement** `wlr-gamma-control-unstable-v1`.
- Session D-Bus interface:
  - **Service:** `org.gnome.SettingsDaemon.Color`
  - **Object Path:** `/org/gnome/SettingsDaemon/Color`
  - **Interface:** `org.gnome.SettingsDaemon.Color`
  - **Relevant properties:** `NightLightActive` (`bool`), `Temperature` (`u32`, typical range ~1000–6500K).
- Persistent configuration (enable/disable, manual mode, schedules) uses the `gsettings` schema (`org.gnome.settings-daemon.plugins.color`).
- **Limitation:** Does not allow custom LUTs, fine-grained per-monitor adjustment, or software brightness control independent of Night Light.

#### C. KDE Plasma 6 (KWin)
- KWin **does not implement** `wlr-gamma-control-unstable-v1`.
- **Migration from Plasma 5:** In Plasma 5 the endpoint was `org.kde.KWin.ColorCorrect` (`/ColorCorrect`). In **Plasma 6** it moved to:
  - **Service:** `org.kde.KWin`
  - **Object Path:** `/org/kde/KWin/NightLight`
  - **Interface:** `org.kde.KWin.NightLight`
- **Important behavior:**
  - The `preview(uint temperature)` method only applies a **temporary preview (~8 seconds)**, after which it automatically reverts.
  - The runtime interface mostly exposes read-only state (`currentTemperature`, etc.). Persistent changes require updating `kwinrc` (`[NightColor]` group) and notifying KWin to reload.
- **Implication for `ezeyes`:** On GNOME and KDE Plasma 6, the adapter should act as an **integration controller** for native Night Light (or clearly communicate that the compositor does not allow direct LUT control), rather than promising independent multi-monitor support.

---

### 2.4 macOS

#### CoreGraphics Display Transfer Tables
- **Core APIs:** `CGGetActiveDisplayList`, `CGDisplayGammaTableCapacity`, `CGGetDisplayTransferByTable`, `CGSetDisplayTransferByTable`, and `CGDisplayRestoreColorSyncSettings`.
- **Mechanism:** Operates per `CGDirectDisplayID` with three `f32` (`CGGammaValue`) arrays normalized to `[0.0, 1.0]`. Typical capacity varies by display (always query `CGDisplayGammaTableCapacity`).
- **Restoration on exit:** `CGDisplayRestoreColorSyncSettings()` reverts tables for all displays to the user's active ColorSync profile. It is the canonical cleanup call on exit or recovery.
- **Limitations on Apple Silicon (M1–M5) and modern macOS:**
  - Legacy transfer table APIs have progressively been marked **deprecated** in recent Apple SDK headers in favor of system-managed ColorSync/CoreDisplay pipelines.
  - On displays using **reference modes** (Liquid Retina XDR, Apple Studio Display) or when the **HDR (PQ/HLG)** pipeline is active, WindowServer/CoreDisplay may lock, ignore, or silently overwrite `CGSetDisplayTransferByTable`.
  - There is no guarantee of immediate auto-restoration if the process is terminated with `SIGKILL` (though the OS may reset tables on sleep, profile change, or WindowServer restart).

---

### 2.5 Reference Projects

| Project | Platforms | Gamma/color APIs | Transitions and scheduling | Restoration and signals |
| --- | --- | --- | --- | --- |
| **`f.lux`** (proprietary) | Windows, macOS, Linux (legacy) | Windows: GDI `SetDeviceGammaRamp` (+ `GdiIccGammaRange` registry key for <3400K). macOS: CoreGraphics. | Smooth continuous curves based on coordinates, wake times, and activity presets. | Saves state and restores on exit; handles sleep/wake and per-app disabling. |
| **`redshift`** (C, X11) | Linux/BSD (X11), Windows (legacy) | XRandR (preferred), XF86VidMode, Win32 GDI. | Continuous solar elevation (astronomical calculation) or manual; smooth transitions on start/stop. | `SIGTERM`/`SIGINT` handlers for fade-out and restoration; `SIGUSR1` for toggle. Requires manual reset (`xgamma`/CLI) after a hard crash. |
| **`gammastep`** (C, fork of redshift) | Linux/BSD (X11 + Wayland) | XRandR, `wlr-gamma-control-unstable-v1`. | Same solar elevation model as `redshift`. | `SIGTERM`/`SIGINT` signals for restoration; on Wayland benefits from automatic compositor restoration on socket close; `SIGUSR1` toggle. |
| **`wlsunset`** (C, Wayland) | Linux/BSD (Wayland wlroots) | Exclusively `wlr-gamma-control-unstable-v1`. | Solar elevation by lat/lon or fixed sunrise/sunset times. | Minimalist design; `SIGUSR1` cycles modes (high/low/auto); restoration relies on destructor/Wayland socket close. |

---

### 2.6 Platform Crate Evaluation (Dec 2026)

| Crate | Version (Dec 2026) | Typical license | Use in `ezeyes` | Notes |
| --- | --- | --- | --- | --- |
| **`windows`** | `0.101.0` | `MIT OR Apache-2.0` | Win32 GDI gamma, DisplayConfig (HDR), power/session events, read-only registry | Modern Rust 2024 track of `microsoft/windows-rs`. Enable only minimal features to avoid compile-time bloat. **Note:** `tray-icon`/`muda` pull in `windows-sys` `0.60`/`0.61`; `deny.toml` (`multiple-versions = "warn"`) will flag this as a warning, acceptable while limited to transitive `windows-sys`. |
| **`x11rb`** | `0.14.0` | `MIT OR Apache-2.0` | Linux X11 XRandR CRTC gamma + topology events | Pure Rust, no C dependencies (`libX11`). Enable only the `randr` feature. |
| **`wayland-client`** | `0.31.15` | `MIT` | Linux Wayland core (`wl_registry`, `wl_output`) | De facto standard in Rust. |
| **`wayland-protocols-wlr`** | `0.3.12` | `MIT` | `wlr-gamma-control-unstable-v1` protocol (`client` feature) | Always pair with `wayland-client` `0.31.x`. |
| **`zbus`** | `6.7` | `MIT` | D-Bus for GNOME (`SettingsDaemon.Color`) and KDE Plasma 6 (`KWin.NightLight`) | Pure Rust, no `libdbus-1`. Also usable to monitor power/suspend events (`logind`) if desired. |
| **`objc2-core-graphics`** | `0.3.2` | `Zlib OR Apache-2.0 OR MIT` | macOS `CGSetDisplayTransferByTable`, `CGDisplayRestoreColorSyncSettings`, display enumeration | **Replaces legacy `core-graphics`** (`servo/core-graphics-rs`), which is deprecated/stagnant. Pair with `objc2-core-foundation`. |

---

## 3. Current State of Iced and System Tray (Dec 2026)

### 3.1 Iced `0.14.0`

The current stable branch on crates.io is **`iced` `0.14.0`**, geared toward reactive, lightweight apps without interior mutability (`Rc`/`RefCell`) in its core.

- **`iced::daemon`:** Canonical model for system tray / background apps. Unlike `iced::application`, it **does not open a window at startup** and **closing all windows does not exit the process**.
- **Native multi-window:** Windows are identified by `window::Id` and typically stored in `BTreeMap<window::Id, WindowState>`. They are opened on demand via `window::open(settings)` and destroyed on close, freeing graphics buffers.
- **Reactive rendering:** v0.14 significantly reduced unnecessary idle redraws; when no events occur and no windows are open, CPU usage is virtually zero.

#### Renderer Comparison: `tiny-skia` vs `wgpu`

| Aspect | `tiny-skia` (pure software) | `wgpu` / `wgpu-bare` (GPU) |
| --- | --- | --- |
| Transitive dependencies | Very low (pure Rust) | High (shader compilers, Vulkan/Metal/DX12 backends) |
| Binary size (release + LTO + strip) | Significantly smaller (estimate: **~4–9 MB** depending on features/assets) | Noticeably larger (estimate: **~15–30+ MB** with full `wgpu`; somewhat smaller with `wgpu-bare`) |
| Idle memory (no open windows) | Very low (no GPU context/instance or reserved VRAM) | Higher baseline overhead if the GPU driver retains buffers/caches |
| Startup and compatibility | Instant; works even on older GPUs, VMs, or without Vulkan | Excellent performance for heavy animations/canvas |
| **Suitability for `ezeyes`** | **Recommended default** (`default-features = false`, `tiny-skia`) | Justified only if GPU-intensive visualizations are added later |

> **Note on measurements:** The binary size ranges above are rough architectural estimates based on dependency tree weight; they must be **measured empirically** in CI once the first prototype lands in `app`.

#### Strategy to Minimize Idle Memory and Binary Size
1. Disable default features on `iced` (`default-features = false`) and enable strictly what is needed (`tiny-skia`, minimal async runtime if needed, excluding `debug`, `webgl`, and `image` except for specific icons).
2. Use `iced::daemon` and **destroy** (not merely hide) the settings window on close so the framebuffer is returned to the OS.
3. Leverage the existing `[profile.release]` configuration (`lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`).
4. On Windows, use `#![windows_subsystem = "windows"]` in release builds to prevent opening a console window (while accounting for `--reset` and logging output).

### 3.2 System Tray: `tray-icon` `0.28.0` + `muda` `0.22`

`tray-icon` (Tauri ecosystem) is the most mature, actively maintained crate for cross-platform native trays; it uses **`muda` `0.22`** for context menus.

| Platform | Internal backend | Threading and event loop requirements |
| --- | --- | --- |
| **Windows** | Win32 `Shell_NotifyIcon` | Requires an active Win32 *message loop* on the thread where the icon is created. |
| **macOS** | Cocoa `NSStatusItem` | **Strict requirement:** must be created and manipulated on the **main thread**, *after* the app event loop has started (do not instantiate before the loop). |
| **Linux** | **`ksni`** (StatusNotifierItem via D-Bus) — *recommended* | Runs its own D-Bus worker thread; **does not require GTK or `libappindicator`**. Compatible with KDE, LXQt, and GNOME (with the AppIndicator/Status Tray extension). |
| **Linux (alternative)** | `libappindicator` (GTK 3) | Requires a GTK 3 event loop running on the thread. **Avoid** in `ezeyes` to stay free of GTK. |

#### Integration Pattern with `iced::daemon`
- Keep ownership of `TrayIcon` alive for the entire lifetime of the app (dropping it removes the icon).
- `tray-icon` exposes thread-safe receivers (`TrayIconEvent::receiver()` and `MenuEvent::receiver()`).
- In `ezeyes` (`app::ui`), bridge those channels into `Subscription<Message>` using an async stream or a dedicated blocking thread forwarding events over an `async` channel (`mpsc`/`futures`), **avoiding timer polling** (e.g., `every(150ms)`) to preserve zero unnecessary idle wakeups.

---

## 4. Lifecycle Utilities, Scheduling, and Persistence

### 4.1 Autostart: `auto-launch` `0.6.1`
- **Windows:** Registers an entry in `HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` (no admin elevation needed).
- **macOS:** Generates/removes a `LaunchAgent` plist under `~/Library/LaunchAgents/`.
- **Linux:** Manages a `.desktop` file under `~/.config/autostart/` (XDG Autostart).
- **Future consideration:** If `ezeyes` is distributed as a **Flatpak**, direct XDG autostart does not apply and the *XDG Desktop Portal* (`org.freedesktop.portal.Background`) should be considered.

### 4.2 Single Instance: `single-instance` `0.3.3`
- **Mechanism:** Named mutex on Windows; lockfile (`flock`) on Linux/macOS.
- **Known limitation:** Only detects whether another instance is already running; it **provides no IPC** to tell the existing instance to open or focus its window.
- **Recommendation:**
  - Use `single-instance` `0.3.3` to enforce a single gamma owner (a core `ezeyes` invariant).
  - If v2 requires relaunching the binary to open the settings window, add a minimal IPC channel (Unix domain socket in `$XDG_RUNTIME_DIR` / Named Pipe on Windows).

### 4.3 Clock and Solar Scheduling
- **`sunrise` `3.0.0`:** Lightweight and straightforward for computing sunrise and sunset times from date, latitude, and longitude. Sufficient for a simple "transition around sunrise/sunset" mode.
- **`solar-positioning` `0.8.0`:** Recommended alternative if **continuous solar elevation angle interpolation** is desired (like `redshift` / `gammastep`, e.g., from `+3°` to `-6°`), producing much more natural transitions at high latitudes.
- **Design:** Both libraries are pure and IO-free; encapsulate them behind concrete functions/types in `ezeyes` (`app::infra`) rather than a speculative trait, keeping `ezeyes-core` pure and dependency-free. Always support a **manual fixed schedule** mode as well (without requiring location).

### 4.4 Configuration Persistence: `directories` + `toml` + `serde`
- **`directories` `6.0.0`:** `ProjectDirs` resolves standard native paths:
  - Windows: `%APPDATA%\<org>\ezeyes\config\`
  - Linux: `$XDG_CONFIG_HOME/ezeyes/` (fallback `~/.config/ezeyes/`)
  - macOS: `~/Library/Application Support/<id>/`
- **`toml` `1.2.3+spec-1.1.0`** + **`serde` `1.0` (`1.0.210+`)**: Human-readable, manually editable format aligned with the lightweight footprint goal.
- **Mandatory best practices in `ezeyes` (`app::infra`):**
  - Include `schema_version: u32` for future lossless migrations.
  - **Atomic writes:** write to a temporary file in the same directory, call `sync_all()`, then `rename()` to prevent corruption during power loss or crashes.
  - On corrupt or invalid config, never use `unwrap()` or silently overwrite: report a recoverable error or back up the file and fall back to safe defaults.

---

## 5. Critical Risk Analysis and Mitigations

### 5.1 Multiple Monitors and System Events
- **Heterogeneous LUT sizes:** One monitor may expose 256 entries and another 1024 (common on Linux XRandR/Wayland and macOS). The domain layer should use a hardware-independent representation (temperature in Kelvin + normalized RGB brightness/factor in `[0.0, 1.0]`), and **each adapter** resamples the LUT to the exact size of each monitor.
- **Hotplug and live disconnection:** Connecting/disconnecting a monitor can invalidate handles (`HDC`, `RRCrtc`, `wl_output`, `CGDirectDisplayID`). Listen for topology events (`WM_DISPLAYCHANGE`, `ScreenChangeNotify`, `wl_registry`, `CGDisplayRegisterReconfigurationCallback`) and re-sync without panicking.
- **Sleep / Wake and external overwrites:** Upon waking from sleep or exiting a fullscreen game, GPU drivers frequently reset gamma to linear.
  - **Mitigation:** Subscribe to power resume events (`WM_POWERBROADCAST` / `PBT_APMRESUMEAUTOMATIC` on Windows, D-Bus `PrepareForSleep` from `systemd-logind` on Linux, `NSWorkspace` / IOKit on macOS) **and** gently re-apply the current ramp (e.g., via a low-frequency configurable *watchdog*, only when the read-back ramp differs from the expected one or the driver signals a reset).

### 5.2 Gamma Restoration on Exit, Panic, or Crash

| Scenario | Windows (GDI) | Linux X11 (XRandR) | Linux Wayland (`wlr-gamma-control`) | macOS (CoreGraphics) |
| --- | --- | --- | --- | --- |
| Normal exit (`Quit` in tray) | Explicit restore from captured baseline | Explicit restore from baseline | Destroy proxy → compositor restores | `CGDisplayRestoreColorSyncSettings()` |
| Rust `panic` (`panic = "unwind"`) | RAII `GammaGuard::drop()` + `panic::set_hook` | Same | Same + compositor fallback | Same |
| Signals (`SIGTERM`/`SIGINT`) / logout | `SetConsoleCtrlHandler` + `WM_QUERYENDSESSION` / `WM_ENDSESSION` | Signal handler (`signal-hook`/`ctrlc`) → atomic flag → cleanup | Signal handler + socket close | Signal handler → cleanup |
| Hard crash (`SIGKILL` / `TerminateProcess`) | **Stays stuck** until logout or `--reset` | **Stays stuck** until external reset | **Auto-restored** by compositor | **May stay stuck** until mode/profile change or `--reset` |

- **Defense-in-depth strategy:**
  1. Capture original ramps **before** the first modification (single gamma owner).
  2. Hold an RAII **`GammaGuard`** (`Drop`) and keep `panic = "unwind"` in `Cargo.toml`.
  3. Install a **`std::panic::set_hook`** that performs best-effort synchronous restoration before chaining the default hook.
  4. Optionally persist an active-session marker and provide an **`ezeyes --reset`** CLI flag that restores linear / ColorSync ramps and exits immediately.
  5. On **Windows**, avoid blindly resetting to a hardcoded linear ramp if the user had a `vcgt` calibration profile; restore the exact ramp captured by `GetDeviceGammaRamp` at startup (falling back to linear `i * 257` only if reading failed).

### 5.3 HDR and Auto Color Management (ACM)
- **Why a 1D LUT fails:** Under HDR (absolute **PQ/ST.2084** or **HLG** curves), altering a 1D SDR gamma table distorts absolute luminance, causing highlight *clipping*, crushed blacks, and severe *banding*. That is why Windows (HDR/ACM), macOS (XDR/EDR), and several modern Wayland compositors lock out or ignore legacy gamma APIs.
- **Recommended phased strategy:**
  - **Phase 1 (Safe MVP):** Detect whether a monitor is in HDR / Advanced Color mode:
    - Windows: `DisplayConfigGetDeviceInfo` with `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO` (`advancedColorEnabled` flag).
    - macOS: query EDR headroom / display reference mode capabilities.
    - Linux: detect HDR state where exposed by the compositor/protocol, or document the limitation.
    - **Action:** Pause gamma writes on that monitor (leaving it untouched) and display a clear indicator in the UI and tray tooltip/menu (e.g., *"HDR detected — filter paused on Monitor 2"*).
  - **Phase 2 (Advanced):** Evaluate generating ICC profiles with the **`MHC2`** tag on Windows (compatible with HDR/ACM) and native Night Light/profile integration on GNOME and KDE.

---

## 6. Concrete Crate, Version, and Adapter Architecture Recommendations

### 6.1 Consolidated Recommended Dependencies Table

| Crate | Recommended version | Target crate | Key feature flags | `deny.toml` compatibility | Role |
| --- | --- | --- | --- | --- | --- |
| `iced` | `0.14.0` | `ezeyes` (`app::ui`) | `default-features = false`, `tiny-skia`, `advanced` (only if needed) | MIT | `iced::daemon` multi-window GUI |
| `tray-icon` | `0.28.0` | `ezeyes` (`app::ui`) | Linux: `ksni` (no GTK) | MIT / Apache-2.0 | Native system tray icon |
| `muda` | `0.22` | `ezeyes` (`app::ui`) | Minimal defaults | MIT / Apache-2.0 | Tray context menu (paired with `tray-icon`) |
| `windows` | `0.101.0` | `ezeyes-platform` (`cfg(windows)`) | `Win32_Graphics_Gdi`, `Win32_Devices_Display`, `Win32_System_Registry`, `Win32_System_Console`, `Win32_UI_WindowsAndMessaging` | MIT / Apache-2.0 | GDI gamma, DisplayConfig HDR, `GdiIccGammaRange` read, power/session events |
| `x11rb` | `0.14.0` | `ezeyes-platform` (`cfg(target_os = "linux")`) | `randr` | MIT / Apache-2.0 | Pure-Rust X11 CRTC gamma |
| `wayland-client` | `0.31.15` | `ezeyes-platform` (`cfg(target_os = "linux")`) | Defaults | MIT | Wayland client |
| `wayland-protocols-wlr` | `0.3.12` | `ezeyes-platform` (`cfg(target_os = "linux")`) | `client` | MIT | `wlr-gamma-control-unstable-v1` |
| `zbus` | `6.7` | `ezeyes-platform` (`cfg(target_os = "linux")`) | `tokio` (or chosen runtime) | MIT | D-Bus for GNOME/KDE Night Light and `logind` events |
| `objc2-core-graphics` | `0.3.2` | `ezeyes-platform` (`cfg(target_os = "macos")`) | Minimal `CGDirectDisplay` features | Zlib / Apache-2.0 / MIT | CoreGraphics gamma and `CGDisplayRestoreColorSyncSettings` |
| `objc2-core-foundation` | *(match `objc2-*`)* | `ezeyes-platform` (`cfg(target_os = "macos")`) | Minimal defaults | Zlib / Apache-2.0 / MIT | CoreFoundation types |
| `auto-launch` | `0.6.1` | `ezeyes` (`app::infra`) | Defaults | MIT | Autostart registration |
| `single-instance` | `0.3.3` | `ezeyes` (`app`) | Defaults | MIT | Enforce single gamma owner |
| `solar-positioning` | `0.8.0` | `ezeyes` (`app::infra`) | Defaults | Apache-2.0 / MIT | Continuous solar elevation (lighter alternative: `sunrise` `3.0.0`) |
| `sunrise` | `3.0.0` | `ezeyes` (`app::infra`, *optional*) | Defaults | MIT | Simple sunrise/sunset times |
| `directories` | `6.0.0` | `ezeyes` (`app::infra`) | Defaults | MIT OR Apache-2.0 | XDG / Known Folders / macOS paths |
| `serde` | `1.0` (`>=1.0.210`) | `ezeyes` (`app::infra`) / `ezeyes-core` *(optional feature)* | `derive` | MIT / Apache-2.0 | Config serialization |
| `toml` | `1.2.3+spec-1.1.0` | `ezeyes` (`app::infra`) | Defaults | MIT / Apache-2.0 | TOML config persistence |

> **License verification against `deny.toml`:** `directories` `6.0.0` is dual-licensed `MIT OR Apache-2.0` on crates.io, already allowed in `deny.toml`. Still run `cargo deny check` when adding any dependency to verify transitive licenses, and review the `multiple-versions` warning for `windows-sys` pulled in transitively by `tray-icon`/`muda`.

---

### 6.2 Adapter Architecture (Hexagonal / Ports and Adapters)

```mermaid
flowchart TD
    app["ezeyes (app: composition root, app::ui with iced::daemon + tray-icon/muda, app::infra with TOML config, auto-launch, solar, single-instance, signals, panic hook, --reset)"]
    platform["ezeyes-platform (isolated FFI/OS adapters, RAII GammaGuard)"]
    core["ezeyes-core (pure domain & application: Ramp, DisplayId, Kelvin, Schedule, gamma port trait, Clock trait)"]

    app --> platform
    app --> core
    platform --> core
```

#### Traits vs. Concrete Boundaries

Per [ADR-0001](../adr/0001-stack.md), traits are strictly limited to boundaries with multiple real implementations plus the explicit deterministic time seam. All other boundaries use concrete types and functions:

- **Traits (defined in `ezeyes-core`):**
  - **Gamma backend port:** multiple real OS implementations (Win32 GDI, XRandR, Wayland wlroots, GNOME/KDE D-Bus, macOS CoreGraphics) plus `FakeGamma` for deterministic tests.
  - **`Clock`:** explicit deterministic time seam (system clock in production vs. `FakeClock` in tests).
- **Concrete types and functions (no speculative traits):**
  - **Display topology and power event watchers:** concrete platform helpers in `ezeyes-platform` emitting plain event enums (display changes, sleep/resume, protocol loss).
  - **Configuration persistence (`load` / `save_atomic`):** concrete functions/types in `ezeyes` (`app::infra`).
  - **Autostart (`is_enabled` / `set_enabled`):** concrete functions in `ezeyes` (`app::infra`).
  - **Solar calculations (`sun_elevation` / `sun_times`):** pure concrete functions in `ezeyes` (`app::infra`).

#### `unsafe` Isolation Rules
- Keep `#[deny(unsafe_code)]` across `ezeyes-core` and `ezeyes` (`app`).
- Inside `ezeyes-platform`, enable `#[allow(unsafe_code)]` **only** in the concrete FFI submodules (`windows_gdi.rs`, `macos_cg.rs`), wrapping each native call in a safe function that returns `Result` and validates lengths/pointers beforehand.
- `x11rb`, `wayland-client`, `wayland-protocols-wlr`, and `zbus` require no `unsafe` in adapter code.

#### Runtime Backend Auto-Selection Matrix (`ezeyes-platform`)

```text
If target_os == "windows":
    1. Query per-monitor HDR/ACM status (DisplayConfig).
    2. Read (read-only) GdiIccGammaRange from HKLM to report ~3400K limit.
    3. Use Win32 GDI backend (SetDeviceGammaRamp) for SDR monitors.
    4. [Phase 2] Evaluate ICC/MHC2 backend when HDR/ACM is active.

If target_os == "linux":
    1. If WAYLAND_DISPLAY is set:
       a. Attempt to bind zwlr_gamma_control_manager_v1 -> wlroots backend.
       b. Otherwise, detect GNOME session (org.gnome.SettingsDaemon.Color) -> GNOME D-Bus backend.
       c. Otherwise, detect KDE Plasma 6 session (org.kde.KWin.NightLight) -> KDE D-Bus backend.
       d. If none applies, fall back to "no compatible backend" mode (UI/config only + clear notice).
    2. If DISPLAY is set (X11 session):
       -> XRandR CRTC gamma backend (x11rb).

If target_os == "macos":
    -> CoreGraphics backend (objc2-core-graphics).
       Pause/warn on monitors with a reference mode or active HDR.
       Restore on exit via CGDisplayRestoreColorSyncSettings().
```

---

## 7. References and Consulted Sources

- **Microsoft Learn:** `SetDeviceGammaRamp`, `GetDeviceGammaRamp`, *Windows Hardware Display Color Calibration Pipeline (`MHC2`)*, guidance regarding HDR and ACM.
- **f.lux / Iris Tech:** 3400K range limit behavior and registry key `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ICM\GdiIccGammaRange`.
- **Wayland Protocol Docs (`wayland.app`):** `wlr-gamma-control-unstable-v1` (exclusive lifecycle and automatic restoration).
- **GNOME & KDE Plasma 6:** D-Bus interfaces `org.gnome.SettingsDaemon.Color` and `org.kde.KWin.NightLight` (`/org/kde/KWin/NightLight`).
- **Apple Developer Docs:** `CGSetDisplayTransferByTable`, `CGDisplayRestoreColorSyncSettings`, and HDR/Apple Silicon considerations.
- **Crates.io / Docs.rs (Dec 2026):** `iced` `0.14.0`, `tray-icon` `0.28.0`, `muda` `0.22`, `windows` `0.101.0`, `x11rb` `0.14.0`, `wayland-client` `0.31.15`, `wayland-protocols-wlr` `0.3.12`, `zbus` `6.7`, `objc2-core-graphics` `0.3.2`, `auto-launch` `0.6.1`, `single-instance` `0.3.3`, `sunrise` `3.0.0`, `solar-positioning` `0.8.0`, `directories` `6.0.0`, `toml` `1.2.3+spec-1.1.0`, `serde` `1.0`.
- **Reference projects:** `f.lux`, `redshift`, `gammastep`, `wlsunset`.
