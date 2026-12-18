//! qdash data layer: every background task and every cached value
//! (ARCHITECTURE-D0 § 4). Requests only read snapshots; they never start an
//! upstream call.
//!
//! - [`clock`]: wall, monotonic and fake clocks; the fixed UTC offset.
//! - [`http`]: the one shared client (https only, no redirects, limits).
//! - [`source`]: `trait Source`, `Policy`, the state model, the feed adapter.
//! - [`store`]: disk copy of the last good value per source.
//! - [`hub`]: one job per source, slots, snapshots, envelopes.
//! - [`health`]: service checks (task R0-12).
//! - [`sources`]: the six R1 sources, their value types and [`sources::apply`].
//! - [`ics`]: the holiday calendar reader (R1-04).
//! - [`calendar`]: the month grid of `/api/calendar/{yyyy-mm}` (R1-10).

#![forbid(unsafe_code)]

pub mod calendar;
pub mod clock;
pub mod health;
pub mod http;
pub mod hub;
pub mod ics;
pub mod source;
pub mod sources;
pub mod store;
