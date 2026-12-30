//! qdash data layer: every background task and every cached value
//! (ARCHITECTURE-D0 § 4). Requests only read snapshots; they never start an
//! upstream call.
//!
//! - [`clock`]: wall, monotonic and fake clocks; the fixed UTC offset.
//! - [`http`]: the one shared client (https only, no redirects, limits).
//! - [`source`]: `trait Source`, `Policy`, the state model.
//! - [`store`]: disk copy of the last good value per source.
//! - [`hub`]: one job per source, slots, snapshots, envelopes.
//! - [`health`]: service checks (task R0-12).
//! - [`sources`]: the six sources, their value types and [`sources::apply`].
//! - [`xml`] and [`text`]: readers for what the publishers send.
//! - [`calendar`]: the month grid of `/api/calendar/{yyyy-mm}` (R1-10).

#![forbid(unsafe_code)]
// This crate reads outside input (feeds, upstream answers, disk copies): no
// panic on it (R1-PLAN § 6, R1-21 M1). Checked arithmetic, `get` instead of
// indexing, char-safe string cuts, no `unwrap` / `expect` / `panic!`. A line
// proven safe carries a local `allow` with its reason. Unit tests are exempt.
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::string_slice,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )
)]

pub mod calendar;
pub mod clock;
pub mod health;
pub mod http;
pub mod hub;
pub mod pets;
pub mod source;
pub mod sources;
pub mod store;
pub mod text;
pub mod xml;
