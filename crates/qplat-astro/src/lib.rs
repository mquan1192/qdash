//! Pure calendar and sun arithmetic (ARCHITECTURE-D0 § 4.5): no I/O, no
//! dependencies, table-tested. Clean room: written from published method
//! descriptions and standard astronomical series; the sources are recorded in
//! the PR that fills it.
//!
//! Skeleton from task R0-01; filled by task R0-08.

#![forbid(unsafe_code)]

pub mod lunar;
pub mod moon;
pub mod sun;
