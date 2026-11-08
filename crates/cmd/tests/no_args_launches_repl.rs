//! Verifies that invoking `slash` with no arguments launches the REPL
//! instead of the one-shot usage error.

use std::process::{Command, Stdio};

#[test]
fn no_args_does_not_print_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_slash"))
        .stdin(Stdio::null())
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("usage: slash [--redact] <command-string>"));
}
