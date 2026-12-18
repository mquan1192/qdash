//! `cargo xtask <command>`: build and gate helpers (ARCHITECTURE-D0 § 2, § 9).
//! Each command lives in its own module with `run(args) -> Result<(), String>`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

mod assets;
mod budget;
mod ci;
mod fonts;
mod lint;
mod loadtest;

const USAGE: &str = "\
Usage: cargo xtask <command>
  assets           hash, rewrite and compress web/ into dist/   (R0-07)
  budget           check dist/ and served pages against 06-BUDGETS (R0-13)
  fonts [--check]  build the WOFF2 subset, or check its hash     (R0-06)
  lint             template, registry and Trusted Types lint     (R0-10)
  loadtest         RSS and p95 gates on the release binary       (R0-13)
  ci               run the CI steps locally";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(64);
    };
    let result = match command.as_str() {
        "assets" => assets::run(rest),
        "budget" => budget::run(rest),
        "ci" => ci::run(rest),
        "fonts" => fonts::run(rest),
        "lint" => lint::run(rest),
        "loadtest" => loadtest::run(rest),
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        other => {
            eprintln!("xtask: unknown command: {other}\n\n{USAGE}");
            return ExitCode::from(64);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask {command}: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The error every placeholder command returns until its task fills it.
fn not_implemented(task: &str) -> Result<(), String> {
    Err(format!("not implemented yet (task {task})"))
}
