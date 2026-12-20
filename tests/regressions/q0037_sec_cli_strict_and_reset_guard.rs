//! Security finding SEC-013: `--reset` ran before single-instance check and unknown CLI
//! flags were silently ignored.

use ezeyes::startup::{LaunchMode, parse_args, reset_allowed};

#[test]
fn q0037_sec_cli_strict_and_reset_guard() {
    assert_eq!(parse_args(&["--minized"]), LaunchMode::UnknownArg);
    assert_eq!(parse_args(&["--bogus"]), LaunchMode::UnknownArg);
    assert_eq!(parse_args(&["positional"]), LaunchMode::UnknownArg);
    assert_eq!(
        parse_args(&["--minimized", "--bad"]),
        LaunchMode::UnknownArg
    );
    assert!(reset_allowed(true));
    assert!(!reset_allowed(false));
}
