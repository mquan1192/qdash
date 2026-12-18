//! Shared web parts for QHome apps (ARCHITECTURE-D0 § 2). Depends on no
//! `qdash-*` crate.
//!
//! Skeleton from task R0-01; the modules are filled by R0-03, R0-04 and R0-07.

#![forbid(unsafe_code)]

pub mod assets;
pub mod fmt;
pub mod i18n;
pub mod ops;
pub mod proxy;
pub mod security;
