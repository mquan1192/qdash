//! qdash data layer: every background task and every cached value
//! (ARCHITECTURE-D0 § 4). Requests only read snapshots; they never start an
//! upstream call.
//!
//! Skeleton from task R0-01; the modules are filled by R0-11 and R0-12.

#![forbid(unsafe_code)]

pub mod clock;
pub mod health;
pub mod http;
pub mod hub;
pub mod source;
pub mod store;
