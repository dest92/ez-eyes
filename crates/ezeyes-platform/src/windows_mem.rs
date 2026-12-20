//! Isolated Win32 working-set trim helper.
// Justified: calling `GetCurrentProcess` and `SetProcessWorkingSetSize` requires `unsafe`.
#![allow(unsafe_code)]

use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};

/// Hints Windows to trim unneeded resident physical pages from the process working set.
///
/// This lowers Working Set (by moving idle pages to the standby list/pagefile) and
/// does **not** reduce Private Bytes or free heap allocations.
pub fn trim_working_set() {
    // SAFETY: `GetCurrentProcess` returns a pseudo-handle for the current process
    // that is always valid and must not be closed.
    let process = unsafe { GetCurrentProcess() };
    // SAFETY: `process` is the current-process pseudo-handle, and passing `usize::MAX`
    // for both minimum and maximum asks the OS memory manager to trim idle pages.
    let _ = unsafe { SetProcessWorkingSetSize(process, usize::MAX, usize::MAX) };
}
