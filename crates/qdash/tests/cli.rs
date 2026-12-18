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

// shortcut: R0-01 only wires the command; until R0-02 fills qdash-config every
// file is reported as a problem. R0-02 replaces this test with real files.
#[test]
fn check_config_reports_problems_with_exit_2() {
    let out = qdash(&["check-config", "does-not-matter.toml"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8(out.stderr).unwrap().contains("R0-02"));
}
