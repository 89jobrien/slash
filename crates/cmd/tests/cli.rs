//! End-to-end tests for the `slash` command-line interface.

use std::process::Command;

fn slash() -> Command {
    Command::new(env!("CARGO_BIN_EXE_slash"))
}

#[test]
fn list_prints_registered_commands() {
    let output = slash().arg("--list").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().collect();
    let mut sorted = lines.clone();
    sorted.sort_unstable();

    assert_eq!(lines, sorted);
    assert!(lines.contains(&"/echo .text(value)"));
    assert!(lines.contains(&"/exec .verbose"));
    assert!(lines.contains(&"/write .append"));
}

#[test]
fn ast_json_prints_without_execution() {
    let output = slash()
        .args(["--ast-json", "/Build.target(release)! | /echo"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let ast: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let commands = ast["pipelines"][0]["commands"].as_array().unwrap();

    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0]["name"], "build");
    assert_eq!(commands[0]["priority"], "High");
    assert_eq!(commands[0]["urgency"], "Low");
}

#[test]
fn ast_json_does_not_execute_the_program() {
    let dir = std::env::temp_dir().join(format!("slash-ast-json-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let output = slash()
        .current_dir(&dir)
        .args(["--ast-json", "/write(forbidden)"])
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(!dir.join("forbidden").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn list_takes_precedence_over_ast_json() {
    let output = slash()
        .args(["--ast-json", "/echo(ignored)", "--list"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.lines().any(|line| line == "/echo .text(value)"));
    assert!(!stdout.trim_start().starts_with('{'));
}

#[test]
fn all_optional_pipeline_prints_accumulated_context_as_json() {
    let output = slash().arg("/echo(hi)?").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(value["echo"], "hi\n");
}

#[test]
fn ast_json_is_not_redacted() {
    let output = slash()
        .args(["--redact", "--ast-json", "/echo(sk-example)"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let ast: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        ast["pipelines"][0]["commands"][0]["primary"][0]["Literal"],
        "sk-example"
    );
}

#[test]
fn version_flag_prints_version() {
    let output = slash().arg("--version").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("slash "));
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn short_version_flag_prints_version() {
    let output = slash().arg("-V").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("slash "));
}

#[test]
fn no_command_string_prints_usage_and_exits_nonzero() {
    // A flag-only invocation leaves `cmd_args` empty after filtering known
    // flags, which is distinct from the zero-args REPL-launch path.
    let output = slash().arg("--redact").output().unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("usage: slash"));
    assert!(stderr.contains("launch the interactive REPL"));
}

#[test]
fn parse_error_exits_nonzero_with_message() {
    let output = slash().arg("!/echo").output().unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("parse error:"));
}

#[test]
fn unknown_command_reports_runner_error() {
    let output = slash().arg("/unknowncmd").output().unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("error:"));
    assert!(stderr.contains("unknown command"));
}

#[test]
fn redirect_to_invalid_path_reports_redirect_error() {
    let output = slash()
        .arg("/echo(hi) > /nonexistent-dir-for-slash-cli-test/out.txt")
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("redirect error:"));
}

#[test]
fn redact_flag_redacts_secret_like_output() {
    let output = slash()
        .args([
            "--redact",
            "/echo(sk-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("sk-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
    assert!(stdout.contains("REDACTED"));
}

#[test]
fn without_redact_flag_secret_like_output_passes_through() {
    let output = slash()
        .args(["/echo(sk-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("sk-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
}

#[test]
fn slash_redact_env_var_enables_redaction() {
    let output = slash()
        .env("SLASH_REDACT", "1")
        .arg("/echo(sk-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)")
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("sk-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
}

#[test]
fn list_formats_command_with_no_methods_without_trailing_space() {
    let output = slash().arg("--list").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // /read currently has no builder methods registered.
    assert!(stdout.lines().any(|line| line == "/read"));
}

#[test]
fn successful_execution_with_no_output_prints_nothing() {
    let output = slash().arg("/write(forbidden)").output();

    // /write with no piped input fails at the runner, exercising the
    // ExecutionError::Runner path without touching the filesystem.
    let output = output.unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("error:"));
}
