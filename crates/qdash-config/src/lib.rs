//! qdash configuration: one TOML file → typed config (ARCHITECTURE-D0 § 5, RQ-02).
//!
//! Skeleton from task R0-01. Task R0-02 fills every module and may reshape
//! [`Problem`] and [`Loaded`].

#![forbid(unsafe_code)]

use std::fmt;
use std::path::Path;

pub mod load;
pub mod model;
pub mod reload;
pub mod validate;

/// A valid configuration and the warnings found while loading it.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Loaded {
    /// Problems that do not stop the file from loading (for example a missing `en` text).
    pub warnings: Vec<Problem>,
}

/// One problem found in a configuration file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    message: String,
}

impl Problem {
    /// A problem with a plain message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// Reads and validates the file at `path`, reporting every problem at once.
pub fn load(path: &Path) -> Result<Loaded, Vec<Problem>> {
    load::load(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_is_not_implemented_yet() {
        let problems = load(Path::new("config/example/qdash.toml")).unwrap_err();
        assert_eq!(problems.len(), 1);
        assert!(problems[0].to_string().contains("R0-02"));
    }
}
