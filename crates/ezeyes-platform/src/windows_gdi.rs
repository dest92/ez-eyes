//! Isolated Win32 GDI FFI wrapper for per-display gamma ramps.
// Justified: calling Win32 GDI gamma and monitor enumeration APIs requires `unsafe`.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};

use ezeyes_core::Error;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, LPARAM, RECT, WAIT_OBJECT_0,
};
use windows::Win32::Graphics::Gdi::{
    CreateDCW, DeleteDC, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, GetExitCodeProcess, INFINITE, OpenEventW,
    SetEvent, WaitForSingleObject,
};
use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
use windows::Win32::UI::ColorSystem::{GetDeviceGammaRamp, SetDeviceGammaRamp};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{BOOL, PCWSTR, w};

/// Fixed Win32 GDI gamma ramp layout: 3 channels x 256 `u16` entries (1536 bytes).
pub(crate) const GDI_RAMP_LEN: usize = 256;

/// Raw RGB gamma lookup table in Win32 GDI memory layout.
pub(crate) type RawRamp = [[u16; GDI_RAMP_LEN]; 3];

/// RAII guard that releases an acquired GDI device context on every exit path.
struct DcGuard(HDC);

impl Drop for DcGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: `self.0` was returned by `CreateDCW` and is valid until deleted here.
            let _ = unsafe { DeleteDC(self.0) };
        }
    }
}

fn open_display_dc(device: &str) -> Result<DcGuard, Error> {
    if device.contains('\0') {
        return Err(Error::NoDisplay);
    }
    let wide: Vec<u16> = device.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `wide` is null-terminated and lives for the duration of `CreateDCW`.
    // Passing null driver/port and `None` devmode selects the display device by name.
    let hdc = unsafe { CreateDCW(PCWSTR::null(), PCWSTR(wide.as_ptr()), PCWSTR::null(), None) };
    if hdc.is_invalid() {
        return Err(Error::Unsupported);
    }
    Ok(DcGuard(hdc))
}

/// Win32 `EnumDisplayMonitors` callback collecting device names into `lparam`.
///
/// # Safety
/// - `hmonitor` must be a valid monitor handle provided by `EnumDisplayMonitors`.
/// - `lparam` must be either `0` or a valid, exclusively borrowed `*mut Vec<String>`
///   that remains live for the synchronous duration of `EnumDisplayMonitors`.
unsafe extern "system" fn monitor_enum_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    catch_unwind(AssertUnwindSafe(|| {
        if lparam.0 == 0 {
            return BOOL(0);
        }
        let mut info = MONITORINFOEXW::default();
        let Ok(cb_size) = u32::try_from(size_of::<MONITORINFOEXW>()) else {
            return BOOL(0);
        };
        info.monitorInfo.cbSize = cb_size;
        // SAFETY: `hmonitor` is provided by `EnumDisplayMonitors`, and `info` is a valid
        // `MONITORINFOEXW` whose `monitorInfo.cbSize` is initialized to its full size.
        if !unsafe { GetMonitorInfoW(hmonitor, (&raw mut info).cast()) }.as_bool() {
            return BOOL(1);
        }
        let end = info
            .szDevice
            .iter()
            .position(|&ch| ch == 0)
            .unwrap_or(info.szDevice.len());
        if let Some(slice) = info.szDevice.get(..end) {
            let name = String::from_utf16_lossy(slice);
            if !name.is_empty() {
                // SAFETY: `enum_display_names` passes a valid `&mut Vec<String>` pointer via
                // `lparam` that remains live and exclusively borrowed for this synchronous call.
                let names = unsafe { &mut *(lparam.0 as *mut Vec<String>) };
                names.push(name);
            }
        }
        BOOL(1)
    }))
    .unwrap_or(BOOL(0))
}

pub(crate) fn enum_display_names() -> Result<Vec<String>, Error> {
    let mut names: Vec<String> = Vec::new();
    let lparam = LPARAM(std::ptr::from_mut(&mut names) as isize);
    // SAFETY: `monitor_enum_proc` only mutates `names` synchronously during this call,
    // and `names` outlives `EnumDisplayMonitors`.
    let ok = unsafe { EnumDisplayMonitors(None, None, Some(monitor_enum_proc), lparam) }.as_bool();
    if !ok {
        return Err(Error::Unsupported);
    }
    Ok(names)
}

pub(crate) fn get_gamma_ramp(device: &str) -> Result<RawRamp, Error> {
    let dc = open_display_dc(device)?;
    let mut raw: RawRamp = [[0; GDI_RAMP_LEN]; 3];
    // SAFETY: `dc.0` is a valid display DC and `raw` is a writable 3 x 256 `u16` buffer
    // matching the exact Win32 GDI gamma ramp layout.
    let ok = unsafe { GetDeviceGammaRamp(dc.0, (&raw mut raw).cast::<c_void>()) }.as_bool();
    if ok { Ok(raw) } else { Err(Error::Unsupported) }
}

pub(crate) fn set_gamma_ramp(device: &str, ramp: &RawRamp) -> Result<(), Error> {
    let dc = open_display_dc(device)?;
    // SAFETY: `dc.0` is a valid display DC and `ramp` is a readable 3 x 256 `u16` buffer
    // matching the exact Win32 GDI gamma ramp layout.
    let ok = unsafe { SetDeviceGammaRamp(dc.0, (&raw const *ramp).cast::<c_void>()) }.as_bool();
    if ok { Ok(()) } else { Err(Error::Unsupported) }
}

/// Returns the local UTC offset in seconds (e.g., `-10_800` for UTC-3).
#[must_use]
pub fn local_utc_offset_secs() -> i32 {
    let mut info = TIME_ZONE_INFORMATION::default();
    // SAFETY: `info` is a valid, initialized `TIME_ZONE_INFORMATION` buffer for the call.
    let id = unsafe { GetTimeZoneInformation(&raw mut info) };
    let bias_mins = match id {
        1 => info.Bias.saturating_add(info.StandardBias),
        2 => info.Bias.saturating_add(info.DaylightBias),
        u32::MAX => 0, // TIME_ZONE_ID_INVALID: fall back to UTC+0.
        _ => info.Bias,
    };
    bias_mins.saturating_neg().saturating_mul(60)
}

const FOCUS_EVENT_NAME: PCWSTR = w!("Local\\ezeyes-focus-event");

/// Named Win32 auto-reset event used to wake the running instance to open/focus settings.
/// Chosen over a TCP port to avoid port collisions, firewall prompts, and leftover files.
pub struct FocusEvent(HANDLE);

// SAFETY: Win32 event `HANDLE` is a kernel object safe to transfer and wait on across threads.
unsafe impl Send for FocusEvent {}

impl FocusEvent {
    /// Creates the session-local focus event, refusing pre-existing squatted events.
    #[must_use]
    pub fn create() -> Option<Self> {
        // SAFETY: `FOCUS_EVENT_NAME` is a valid static null-terminated UTF-16 string.
        let handle = unsafe { CreateEventW(None, false, false, FOCUS_EVENT_NAME) }.ok()?;
        // SAFETY: `GetLastError` reads the calling thread's error code immediately after create.
        let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        if handle.is_invalid() || already_exists {
            if !handle.is_invalid() {
                // SAFETY: `handle` was returned by `CreateEventW` and is closed once here.
                let _ = unsafe { CloseHandle(handle) };
            }
            None
        } else {
            Some(Self(handle))
        }
    }

    /// Blocks until another instance signals the event. Returns `false` if waiting fails.
    #[must_use]
    pub fn wait(&self) -> bool {
        // SAFETY: `self.0` is a valid event handle owned until `Drop`.
        unsafe { WaitForSingleObject(self.0, INFINITE) == WAIT_OBJECT_0 }
    }
}

impl Drop for FocusEvent {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: `self.0` was returned by `CreateEventW` and is closed once here.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
}

/// Signals an already-running instance on Windows to open/focus its settings window.
#[must_use]
pub fn signal_focus_window() -> bool {
    // SAFETY: `FOCUS_EVENT_NAME` is a valid static null-terminated UTF-16 string.
    let Ok(handle) = (unsafe { OpenEventW(EVENT_MODIFY_STATE, false, FOCUS_EVENT_NAME) }) else {
        return false;
    };
    // SAFETY: `handle` is valid and closed immediately after signaling.
    let ok = unsafe { SetEvent(handle) }.is_ok();
    // SAFETY: `handle` was returned by `OpenEventW` and is not used afterward.
    let _ = unsafe { CloseHandle(handle) };
    ok
}

/// RAII guard that closes an owned Win32 kernel handle on drop.
struct HandleGuard(HANDLE);

impl Drop for HandleGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: `self.0` is an owned Win32 handle closed once here.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
}
fn system_reg_exe_wide() -> Result<Vec<u16>, Error> {
    let mut buf = vec![0u16; 260];
    // SAFETY: `buf` is a writable UTF-16 slice of length `buf.len()`.
    let len = unsafe { GetSystemDirectoryW(Some(&mut buf)) } as usize;
    if len == 0 || len >= buf.len() {
        return Err(Error::Unsupported);
    }
    let slice = buf.get(..len).ok_or(Error::Unsupported)?;
    let dir = String::from_utf16_lossy(slice);
    let path = crate::format_reg_exe_path(&dir)?;
    Ok(path.encode_utf16().chain(std::iter::once(0)).collect())
}

/// Session-local Windows single-instance mutex (`Local\ezeyes-single-instance`).
pub struct SingleInstance {
    _guard: HandleGuard,
    is_single: bool,
}

impl SingleInstance {
    /// Attempts to acquire the session-scoped single-instance mutex.
    ///
    /// # Errors
    /// Returns [`Error::Unsupported`] if `CreateMutexW` fails.
    pub fn acquire() -> Result<Self, Error> {
        let name = w!("Local\\ezeyes-single-instance");
        // SAFETY: `name` is a valid static null-terminated UTF-16 literal.
        let handle = unsafe { CreateMutexW(None, false, name) }.map_err(|_| Error::Unsupported)?;
        if handle.is_invalid() {
            return Err(Error::Unsupported);
        }
        // SAFETY: `GetLastError` reads the calling thread's error code immediately after create.
        let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        Ok(Self {
            _guard: HandleGuard(handle),
            is_single: !already_exists,
        })
    }

    #[must_use]
    pub const fn is_single(&self) -> bool {
        self.is_single
    }
}

/// Launches an elevated `%SystemRoot%\System32\reg.exe` command via UAC (`runas`) to enable
/// full gamma range, waiting briefly and checking its exit code.
/// Never modifies HKLM silently; the user explicitly approves or cancels the UAC prompt.
///
/// # Errors
/// Returns [`Error::Unsupported`] if elevation is cancelled, fails to launch, times out,
/// or `reg.exe` exits with a non-zero status.
pub fn unlock_gamma_range() -> Result<(), Error> {
    const UNLOCK_WAIT_MS: u32 = 60_000;
    let file_wide = system_reg_exe_wide()?;
    let cb_size = u32::try_from(size_of::<SHELLEXECUTEINFOW>()).map_err(|_| Error::Unsupported)?;
    let mut info = SHELLEXECUTEINFOW {
        cbSize: cb_size,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file_wide.as_ptr()),
        lpParameters: w!(
            "add \"HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\ICM\" /v GdiIccGammaRange /t REG_DWORD /d 256 /f"
        ),
        nShow: SW_SHOWNORMAL.0,
        ..SHELLEXECUTEINFOW::default()
    };
    // SAFETY: `cbSize` is initialized, `file_wide` outlives the call, and verb/params are static.
    unsafe { ShellExecuteExW(&raw mut info) }.map_err(|_| Error::Unsupported)?;
    if info.hProcess.is_invalid() {
        return Err(Error::Unsupported);
    }
    let proc = HandleGuard(info.hProcess);
    // SAFETY: `proc.0` is a valid process handle returned by `ShellExecuteExW`.
    if unsafe { WaitForSingleObject(proc.0, UNLOCK_WAIT_MS) } != WAIT_OBJECT_0 {
        return Err(Error::Unsupported);
    }
    let mut exit_code: u32 = 1;
    // SAFETY: `proc.0` is valid and `exit_code` is writable.
    unsafe { GetExitCodeProcess(proc.0, &raw mut exit_code) }.map_err(|_| Error::Unsupported)?;
    crate::check_exit_code(exit_code)
}
