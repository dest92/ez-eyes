//! Isolated Win32 GDI FFI wrapper for per-display gamma ramps.
// Justified: calling Win32 GDI gamma and monitor enumeration APIs requires `unsafe`.
#![allow(unsafe_code)]
#![deny(clippy::undocumented_unsafe_blocks)]

use std::ffi::c_void;
use std::mem::size_of;

use ezeyes_core::Error;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateDCW, DeleteDC, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
use windows::Win32::UI::ColorSystem::{GetDeviceGammaRamp, SetDeviceGammaRamp};
use windows::core::{BOOL, PCWSTR};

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
    let wide: Vec<u16> = device.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `wide` is null-terminated and lives for the duration of `CreateDCW`.
    // Passing null driver/port and `None` devmode selects the display device by name.
    let hdc = unsafe { CreateDCW(PCWSTR::null(), PCWSTR(wide.as_ptr()), PCWSTR::null(), None) };
    if hdc.is_invalid() {
        return Err(Error::Unsupported);
    }
    Ok(DcGuard(hdc))
}

unsafe extern "system" fn monitor_enum_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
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
        _ => info.Bias,
    };
    bias_mins.saturating_neg().saturating_mul(60)
}
