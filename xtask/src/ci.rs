//! Runs the CI steps locally, in the order of `.github/workflows/ci.yml`
//! (ARCHITECTURE-D0 § 9). Later tasks append their steps (lint, assets,
//! budgets, browser tests) here and in the workflow together.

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
