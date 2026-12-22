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

/// `check-config` runs the origin check `serve` runs, so a file one accepts
/// never stops the other (R0 security review m3): both exit 2.
#[test]
fn check_config_and_serve_refuse_the_same_origins() {
    let example = std::fs::read_to_string(workspace_file("config/example/qdash.toml")).unwrap();
    let bad = example.replace(
        "\"https://www.google.com/search\"",
        "\"https://www.google.com:99999/search\"",
    );
    assert_ne!(bad, example, "the example has a search form");
    let dir = std::env::temp_dir().join(format!("qdash-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("qdash.toml");
    std::fs::write(&path, bad).unwrap();
    let path = path.to_str().unwrap();

    let check = qdash(&["check-config", path]);
    let stderr = String::from_utf8(check.stderr).unwrap();
    assert_eq!(check.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("bad port"), "{stderr}");

    let serve = Command::new(env!("CARGO_BIN_EXE_qdash"))
        .args(["serve", "--config", path])
        .env("QDASH_LISTEN", "127.0.0.1:0")
        .output()
        .unwrap();
    let stderr = String::from_utf8(serve.stderr).unwrap();
    assert_eq!(serve.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("bad port"), "{stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `check-sources` before a release is switched on: one line per answer, exit
/// 1 when a source does not answer, 2 for a broken file, nothing written.
#[test]
fn check_sources_reports_every_source_and_writes_nothing() {
    let example = std::fs::read_to_string(workspace_file("config/example/qdash.toml")).unwrap();
    let start = example.find("[sources]").unwrap();
    let end = example.find("# Days off the Government").unwrap();
    let dir = std::env::temp_dir().join(format!("qdash-check-sources-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let data = dir.join("data");
    let run = |name: &str, sources: &str| {
        let text = format!("{}{sources}\n{}", &example[..start], &example[end..])
            .replace("/var/lib/qdash", data.to_str().unwrap());
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        let out = qdash(&["check-sources", "--config", path.to_str().unwrap()]);
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
        (out.status.code(), text(out.stdout), text(out.stderr))
    };
    let holidays = "[sources]\nholidays = { mode = \"native\" }\n";
    let (code, stdout, stderr) = run("good.toml", holidays);
    assert_eq!(code, Some(0), "{stdout}{stderr}");
    assert!(stdout.starts_with("ok    holidays "), "{stdout}");
    assert!(stdout.ends_with("1 answers, 0 failed\n"), "{stdout}");
    // port 9 of this machine: refused at once, no network needed
    let dead = "almanac = { mode = \"native\", url = \"https://127.0.0.1:9/api\" }\n";
    let (code, stdout, stderr) = run("dead.toml", &format!("{holidays}{dead}"));
    assert_eq!(code, Some(1), "{stdout}{stderr}");
    assert!(stdout.contains("FAIL  almanac "), "{stdout}");
    assert!(stdout.ends_with("2 answers, 1 failed\n"), "{stdout}");
    let (code, _, stderr) = run("broken.toml", "[sources]\nholidays = { mode = \"feed\" }\n");
    assert_eq!(code, Some(2), "{stderr}");
    assert!(!data.exists(), "the data directory is not touched");
    std::fs::remove_dir_all(&dir).unwrap();
}
