//! Command line: `qdash serve [--config <path>]`, `qdash check-config <path>`,
//! `qdash check-sources [--config <path>]`, `qdash --version` (ARCHITECTURE-D0 § 2, § 10).
//!
//! Exit codes: 0 success, 1 runtime failure, 2 invalid config, 64 usage error.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::VERSION_LINE;

/// Config path used when neither `--config` nor `QDASH_CONFIG` is given.
pub const DEFAULT_CONFIG: &str = "/etc/qdash/qdash.toml";

const USAGE: &str = "\
Usage:
  qdash serve [--config <path>]   run the server (config: --config, $QDASH_CONFIG or /etc/qdash/qdash.toml)
  qdash check-config <path>       validate a config file and print every problem
  qdash check-sources [--config <path>]
                                  ask every data source once and print the answers; writes nothing
  qdash --version                 print the version
  qdash --help                    print this help";

const EXIT_RUNTIME: u8 = 1;
const EXIT_INVALID_CONFIG: u8 = 2;
const EXIT_USAGE: u8 = 64;

/// One parsed command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Version,
    Help,
    CheckConfig(PathBuf),
    CheckSources { config: Option<PathBuf> },
    Serve { config: Option<PathBuf> },
}

/// Parses the arguments after the program name.
pub fn parse<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Err("missing command".to_owned());
    };
    let command = match first.to_str() {
        Some("--version" | "-V") => Command::Version,
        Some("--help" | "-h" | "help") => Command::Help,
        Some("check-config") => {
            let path = args
                .next()
                .ok_or_else(|| "check-config needs a path".to_owned())?;
            Command::CheckConfig(PathBuf::from(path))
        }
        Some(name @ ("serve" | "check-sources")) => {
            let mut config = None;
            while let Some(arg) = args.next() {
                if arg != "--config" {
                    return Err(format!("unknown argument: {}", arg.to_string_lossy()));
                }
                let path = args
                    .next()
                    .ok_or_else(|| "--config needs a path".to_owned())?;
                config = Some(PathBuf::from(path));
            }
            return Ok(match name {
                "serve" => Command::Serve { config },
                _ => Command::CheckSources { config },
            });
        }
        _ => return Err(format!("unknown command: {}", first.to_string_lossy())),
    };
    match args.next() {
        Some(extra) => Err(format!("unexpected argument: {}", extra.to_string_lossy())),
        None => Ok(command),
    }
}

/// Runs the program and returns its exit code.
pub fn main<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = OsString>,
{
    match parse(args) {
        Ok(Command::Version) => {
            println!("{VERSION_LINE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Help) => {
            println!("{VERSION_LINE}\n\n{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::CheckConfig(path)) => check_config(&path),
        Ok(Command::Serve { config }) => {
            let path = config_path(config);
            exit(&path, crate::serve::run(&path).map(|()| true))
        }
        Ok(Command::CheckSources { config }) => {
            let path = config_path(config);
            exit(&path, crate::serve::check_sources(&path))
        }
        Err(message) => {
            eprintln!("qdash: {message}\n\n{USAGE}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

/// `--config`, else `$QDASH_CONFIG`, else [`DEFAULT_CONFIG`].
fn config_path(given: Option<PathBuf>) -> PathBuf {
    given
        .or_else(|| std::env::var_os("QDASH_CONFIG").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(DEFAULT_CONFIG))
}

fn exit(path: &Path, result: Result<bool, crate::serve::Error>) -> ExitCode {
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(EXIT_RUNTIME),
        Err(crate::serve::Error::Config(problems)) => {
            eprintln!("{problems}\n\n{}: invalid", path.display());
            ExitCode::from(EXIT_INVALID_CONFIG)
        }
        Err(crate::serve::Error::Runtime(message)) => {
            eprintln!("qdash: {message}");
            ExitCode::from(EXIT_RUNTIME)
        }
    }
}

/// Runs both validation passes; every problem goes to stderr, each starting
/// with `error:` or `warning:` and pointing at `file:line:column`.
fn check_config(path: &Path) -> ExitCode {
    match qdash_config::load(path) {
        Ok(loaded) => {
            if let Err(problems) = crate::state::check_policy(&loaded.config) {
                for problem in &problems {
                    eprintln!("{problem}\n");
                }
                eprintln!("{}: invalid, {} error(s)", path.display(), problems.len());
                return ExitCode::from(EXIT_INVALID_CONFIG);
            }
            for warning in &loaded.warnings {
                eprintln!("{warning}\n");
            }
            let n = loaded.warnings.len();
            match n {
                0 => println!("{}: ok", path.display()),
                _ => println!("{}: ok, {n} warning(s)", path.display()),
            }
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}\n");
            }
            let errors = problems.iter().filter(|p| p.is_error()).count();
            eprintln!("{}: invalid, {errors} error(s)", path.display());
            ExitCode::from(EXIT_INVALID_CONFIG)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str]) -> Result<Command, String> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn parses_every_command() {
        assert_eq!(parse_strs(&["--version"]), Ok(Command::Version));
        assert_eq!(parse_strs(&["-V"]), Ok(Command::Version));
        assert_eq!(parse_strs(&["--help"]), Ok(Command::Help));
        assert_eq!(
            parse_strs(&["check-config", "a.toml"]),
            Ok(Command::CheckConfig(PathBuf::from("a.toml")))
        );
        assert_eq!(parse_strs(&["serve"]), Ok(Command::Serve { config: None }));
        assert_eq!(
            parse_strs(&["serve", "--config", "b.toml"]),
            Ok(Command::Serve {
                config: Some(PathBuf::from("b.toml"))
            })
        );
        assert_eq!(
            parse_strs(&["check-sources"]),
            Ok(Command::CheckSources { config: None })
        );
        assert_eq!(
            parse_strs(&["check-sources", "--config", "b.toml"]),
            Ok(Command::CheckSources {
                config: Some(PathBuf::from("b.toml"))
            })
        );
    }

    #[test]
    fn rejects_bad_command_lines() {
        for args in [
            &[][..],
            &["nope"],
            &["check-config"],
            &["check-config", "a", "b"],
            &["serve", "--config"],
            &["serve", "--port", "1"],
            &["check-sources", "b.toml"],
            &["--version", "x"],
        ] {
            assert!(parse_strs(args).is_err(), "{args:?} should be rejected");
        }
    }
}
