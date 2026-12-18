//! Runs the built binary the way an operator would.

use std::process::Command;

fn qdash(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_qdash"))
        .args(args)
        .output()
        .expect("the qdash binary runs")
}

#[test]
fn version_prints_name_and_version() {
    let out = qdash(&["--version"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("qdash {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn usage_error_exits_64() {
    assert_eq!(qdash(&["no-such-command"]).status.code(), Some(64));
}

fn workspace_file(rel: &str) -> String {
    format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn check_config_accepts_the_example_with_exit_0() {
    let path = workspace_file("config/example/qdash.toml");
    let out = qdash(&["check-config", &path]);
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert_eq!(stderr, "", "the example must load without warnings");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("{path}: ok\n")
    );
}

#[test]
fn check_config_reports_every_problem_with_position_and_exit_2() {
    let path = workspace_file("crates/qdash-config/tests/fixtures/five-problems.toml");
    let out = qdash(&["check-config", &path]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8(out.stderr).unwrap();
    for at in [":8:", ":10:8", ":12:", ":15:6", ":17:"] {
        assert!(
            stderr.contains(&format!("--> {path}{at}")),
            "{at} missing in:\n{stderr}"
        );
    }
    assert_eq!(stderr.matches("error: ").count(), 4, "{stderr}");
    assert_eq!(stderr.matches("warning: ").count(), 1, "{stderr}");
    assert!(
        stderr.ends_with(&format!("{path}: invalid, 4 error(s)\n")),
        "{stderr}"
    );
}

#[test]
fn check_config_on_a_missing_file_exits_2() {
    let out = qdash(&["check-config", "/nonexistent/qdash.toml"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("cannot read the file")
    );
}
