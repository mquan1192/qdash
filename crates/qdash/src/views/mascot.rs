//! The zodiac mascot on the Today card (A13; R2-PLAN § 2.4): the animal of
//! the lunar year, drawn inline by `components/mascot.html` from
//! `web/art/`, so it costs no request and the first paint never waits for
//! it. A year without a drawing shows no mascot. The switch in the control
//! sheet is `features/mascot.js`.
//!
//! R2-02 moved the mascot here from `today.rs` as a seam: R2-05 adds the
//! occasion's outfit (merged into `#acc`), the hints and the greeting
//! without touching the page composition in `views/mod.rs`.

use qdash_config::Lang;
use qplat_astro::{lunar_from_solar, year_stem_branch};

use super::{Inputs, Moment, icons};

/// What `components/mascot.html` prints.
pub struct Mascot {
    /// The art by its file stem (`mascot-ngo`); `None`: no drawing for this year.
    pub art: Option<&'static str>,
}

/// The mascot of the lunar year at `moment`.
pub fn build(_inp: &Inputs<'_>, _lang: Lang, moment: &Moment) -> Mascot {
    let art = lunar_from_solar(moment.local.date, moment.offset_s / 60)
        .and_then(|ld| icons::mascot(year_stem_branch(ld.year).branch))
        .map(icons::stem);
    Mascot { art }
}
