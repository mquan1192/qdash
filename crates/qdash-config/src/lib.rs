//! qdash configuration: one TOML file → typed config (ARCHITECTURE-D0 § 5, RQ-02).
//!
//! [`load`] reads a file in two passes and reports every problem at once, each
//! with `file:line:column`, the source line and a caret. [`reload::Reloader`]
//! re-reads the file on change or `SIGHUP` and keeps the last good config.

#![forbid(unsafe_code)]

use std::fmt;
use std::path::Path;
use std::time::SystemTime;

pub mod load;
pub mod model;
pub mod reload;
pub mod sites;
pub mod tradingview;
pub mod validate;

pub use model::{Config, Lang, Text};

/// A valid configuration and the warnings found while loading it.
#[derive(Debug)]
#[non_exhaustive]
pub struct Loaded {
    pub config: Config,
    /// Problems that do not stop the file from loading (for example a missing `en` text).
    pub warnings: Vec<Problem>,
    /// When the file was read (shown by `/version`).
    pub loaded_at: SystemTime,
}

/// How bad a problem is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The file is rejected.
    Error,
    /// The file loads; the page falls back (for example to Vietnamese).
    Warning,
}

/// Where in the file a problem is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    /// The file as the operator named it.
    pub file: String,
    /// 1-based line.
    pub line: usize,
    /// 1-based column, in characters.
    pub column: usize,
    /// The whole source line, without its line break.
    pub source_line: String,
    /// Caret width in characters (at least 1, at most to the end of the line).
    pub width: usize,
}

/// One problem found in a configuration file.
///
/// `Display` prints it the way `rustc` prints a diagnostic:
///
/// ```text
/// error: duplicate id `passwords`
///   --> qdash.toml:14:6
///    |
/// 14 | id = "passwords"
///    |      ^^^^^^^^^^^
///    = help: first used on line 9; ids must be unique in the whole file
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    severity: Severity,
    message: String,
    location: Option<Location>,
    help: Option<String>,
}

impl Problem {
    /// An error without a position (for example an unreadable file).
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            location: None,
            help: None,
        }
    }

    pub(crate) fn located(
        severity: Severity,
        message: String,
        location: Option<Location>,
        help: Option<String>,
    ) -> Self {
        Self {
            severity,
            message,
            location,
            help,
        }
    }

    pub fn severity(&self) -> Severity {
        self.severity
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// One sentence saying what is wrong.
    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }

    /// What to write instead, when known.
    pub fn help(&self) -> Option<&str> {
        self.help.as_deref()
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{label}: {}", self.message)?;
        let pad = match &self.location {
            Some(at) => {
                let pad = " ".repeat(at.line.to_string().len());
                write!(
                    f,
                    "\n{pad}--> {}:{}:{}\n{pad} |\n{} | {}\n{pad} | {}{}",
                    at.file,
                    at.line,
                    at.column,
                    at.line,
                    at.source_line,
                    " ".repeat(at.column - 1),
                    "^".repeat(at.width),
                )?;
                pad
            }
            None => String::new(),
        };
        if let Some(help) = &self.help {
            write!(f, "\n{pad} = help: {help}")?;
        }
        Ok(())
    }
}

/// Reads and validates the file at `path`, reporting every problem at once.
///
/// `Err` holds at least one error, plus any warnings, in file order.
pub fn load(path: &Path) -> Result<Loaded, Vec<Problem>> {
    load::load(path)
}

/// Same as [`load`] for text already in memory; `file` names it in messages.
pub fn load_str(source: &str, file: &str) -> Result<Loaded, Vec<Problem>> {
    load::load_str(source, file)
}
