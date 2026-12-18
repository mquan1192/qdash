//! Shared web parts for QHome apps (ARCHITECTURE-D0 § 2). Depends on no
//! `qdash-*` crate.
//!
//! Skeleton from task R0-01; the modules are filled by R0-03, R0-04 and R0-07.

#![forbid(unsafe_code)]

use std::sync::Arc;

pub mod assets;
pub mod fmt;
pub mod i18n;
pub mod ops;
pub mod proxy;
pub mod security;

/// Where this crate writes its few log lines (a missing Fluent key, a CSP
/// report). The logging crate is not chosen yet (ARCHITECTURE-D0 § 11), so the
/// app hands in a callback; the default prints one line to stdout (journald).
/// Lines never carry request bodies, addresses or other personal data.
#[derive(Clone)]
pub struct Log(Arc<dyn Fn(&str) + Send + Sync>);

impl Log {
    /// A log that calls `f` with each line.
    pub fn new(f: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Self(Arc::new(f))
    }

    /// One line on stdout per event.
    pub fn stdout() -> Self {
        Self::new(|line| println!("{line}"))
    }

    /// Writes one line.
    pub fn write(&self, line: &str) {
        (self.0)(line);
    }
}

impl Default for Log {
    fn default() -> Self {
        Self::stdout()
    }
}

impl std::fmt::Debug for Log {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Log(..)")
    }
}
