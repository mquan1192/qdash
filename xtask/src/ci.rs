//! Runs the `rust` and `deny` steps of `.github/workflows/ci.yml` locally,
//! in their order (ARCHITECTURE-D0 § 9). The `budgets` and `browser` jobs are
//! not here: run `cargo xtask assets`, `budget`, `loadtest` and
//! `tests/browser/run.sh` (README, "Checks").

use std::process::Command;

const STEPS: &[&[&str]] = &[
    &["fmt", "--all", "--check"],
    &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--",
        "-D",
        "warnings",
    ],
    &["test", "--workspace", "--locked"],
    &["deny", "--locked", "check"],
    &["xtask", "lint"],
    &["xtask", "fonts", "--check"],
    &["xtask", "art", "--check"],
];

/// Runs every step; stops at the first failure.
pub fn run(args: &[String]) -> Result<(), String> {
    if let Some(extra) = args.first() {
        return Err(format!("unexpected argument: {extra}"));
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    for step in STEPS {
        let line = format!("cargo {}", step.join(" "));
        eprintln!("xtask ci: {line}");
        let status = Command::new(&cargo)
            .args(*step)
            .status()
            .map_err(|e| format!("{line}: {e}"))?;
        if !status.success() {
            return Err(format!("{line}: {status}"));
        }
    }
    eprintln!("xtask ci: all steps passed");
    Ok(())
}
