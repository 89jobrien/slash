//! End-to-end tests for `--config`/`SLASH_CONFIG`-driven workflows.

use std::process::Command;

fn slash() -> Command {
    Command::new(env!("CARGO_BIN_EXE_slash"))
}

/// Creates a unique temp directory for a test, returning its path.
fn temp_dir(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "slash-config-driven-{label}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn config_flag_registers_and_runs_a_named_workflow() {
    let dir = temp_dir("workflow");
    let config_path = dir.join("slash.toml");
    std::fs::write(
        &config_path,
        r#"
            [[command]]
            kind = "workflow"
            name = "greet"
            program = "/echo(hi)"
        "#,
    )
    .unwrap();

    let output = slash()
        .args(["--config", config_path.to_str().unwrap(), "/greet"])
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_eq!(output.stdout, b"hi\n");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn config_driven_workflow_output_matches_literal_invocation() {
    let dir = temp_dir("roundtrip");
    let config_path = dir.join("slash.toml");
    let program = "/read(Cargo.toml) | /echo";
    std::fs::write(
        &config_path,
        format!(
            r#"
                [[command]]
                kind = "workflow"
                name = "pipeline"
                program = "{program}"
            "#
        ),
    )
    .unwrap();

    let via_config = slash()
        .args(["--config", config_path.to_str().unwrap(), "/pipeline"])
        .output()
        .unwrap();

    let literal = slash().args([program]).output().unwrap();

    assert!(via_config.status.success());
    assert!(literal.status.success());
    assert_eq!(via_config.stdout, literal.stdout);
    std::fs::remove_dir_all(dir).unwrap();
}
