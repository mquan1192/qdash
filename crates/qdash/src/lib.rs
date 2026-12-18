//! qdash: wiring only (ARCHITECTURE-D0 § 2). Handlers build a view model from
//! `Hub` views, `I18n` and `Config` and render a template.
//!
//! Skeleton from task R0-01: the command line works; the other modules are
//! filled by R0-09 (routes, views, serve) and R0-12 (`routes::api`).

#![forbid(unsafe_code)]

pub mod assets;
pub mod cli;
pub mod routes;
pub mod serve;
pub mod state;
pub mod views;

/// The program name and version, as printed by `qdash --version`.
pub const VERSION_LINE: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
