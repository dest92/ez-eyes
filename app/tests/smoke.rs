use std::process::Command;

#[test]
fn binary_starts() -> std::io::Result<()> {
    let status = Command::new(env!("CARGO_BIN_EXE_ezeyes"))
        .arg("--version")
        .status()?;
    assert!(status.success());
    Ok(())
}

#[test]
#[ignore = "needs display"]
fn single_instance_blocks_second_process() {
    // Run manually on Windows with an active desktop session:
    // 1. Launch `ezeyes` and confirm settings window and tray icon appear.
    // 2. Close the settings window (process stays alive in tray).
    // 3. Launch a second `ezeyes` and confirm it exits 0 and reopens/focuses settings.
}

#[test]
#[ignore = "needs display"]
fn second_launch_ipc_focuses_window() {
    // Run manually on Windows:
    // Verify `Local\ezeyes-focus-event` wakes the first instance when a second instance launches.
}

#[test]
#[ignore = "needs display"]
fn interactive_gui_tray_smoke() {
    // Run manually on Windows with an SDR display:
    // 1. Launch `ezeyes` (no startup window).
    // 2. Open settings from tray, click presets, drag sliders, release, toggle off/on.
    // 3. Close settings window (process stays alive).
    // 4. Quit from tray and confirm original gamma is restored.
}
