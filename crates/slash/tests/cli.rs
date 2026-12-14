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
fn help_prints_usage_to_stdout() {
    let output = slash().arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("usage: slash [--redact] [--diagnostics=json]"));
    assert!(stdout.contains("slash --version"));
}

#[test]
fn missing_command_prints_usage_to_stderr() {
    let output = slash().output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("usage: slash [--redact] [--diagnostics=json]"));
    assert!(stderr.contains("slash --help"));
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
fn diagnostics_json_for_parse_error() {
    let output = slash()
        .args(["--diagnostics=json", "/a ! /b"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let v: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(v["diagnostic"], "parse");
    assert_eq!(v["span"]["start"], 3);
    assert_eq!(v["span"]["end"], 4);
    assert_eq!(v["token"], "!");
}

#[test]
fn diagnostics_json_for_execution_error() {
    let output = slash()
        .args(["--diagnostics=json", "/nonexistentcmd"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let v: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(v["diagnostic"], "execution");
    assert!(v["message"].as_str().unwrap().contains("nonexistentcmd"));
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
