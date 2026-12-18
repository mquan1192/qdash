//! The occasion of the day (R2-PLAN § 2.4): at most one, server-rendered as
//! `<html data-occasion="<id>" data-fx="<effect>">` (`base.html`), its
//! decoration over the sky (`components/deco.html`) and the mascot's outfit
//! (`views/mascot.rs`). An ordinary day adds no byte.
//!
//! R2-02 seam: no occasion is active yet. R2-05 fills [`current`]
//! (`occasions::current` with the rain rule) and the fields the templates
//! need; `views/mod.rs` already calls it for every page.

use super::{Inputs, Moment};

/// The active occasion, as the page prints it.
pub struct Occasion {
    /// The config id (`data-occasion`).
    pub id: String,
    /// The one-shot effect (`data-fx`), if the occasion has one.
    pub fx: Option<&'static str>,
}

/// The occasion active at `moment`, if any.
pub fn current(_inp: &Inputs<'_>, _moment: &Moment) -> Option<Occasion> {
    None
}
