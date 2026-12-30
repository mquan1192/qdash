//! qdash: wiring only (ARCHITECTURE-D0 § 2). Handlers build a view model from
//! `Hub` views, `I18n` and `Config` and render a template.
//!

#![forbid(unsafe_code)]

pub mod account;
pub mod assets;
pub mod cli;
#[cfg(feature = "test-hooks")]
pub mod hooks;
pub mod routes;
pub mod serve;
pub mod state;
pub mod views;

/// The program name and version, as printed by `qdash --version`.
pub const VERSION_LINE: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
