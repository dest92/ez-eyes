use std::process::Command;

#[test]
fn binary_starts() -> std::io::Result<()> {
    let status = Command::new(env!("CARGO_BIN_EXE_ezeyes")).status()?;
    assert!(status.success());
    Ok(())
}
