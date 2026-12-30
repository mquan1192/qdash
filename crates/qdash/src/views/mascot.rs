//! The zodiac mascot on the Today card (A13; R2-PLAN § 2.4): the animal of
//! the lunar year, drawn inline by `components/mascot.html` from
//! `web/art/`, so it costs no request and the first paint never waits for
//! it. A year without a drawing shows no mascot. The switch in the control
//! sheet is `features/mascot.js`.
//!
//! The occasion's outfit (`web/art/acc-<outfit>.svg`) is merged into the
//! mascot's `#acc` group on the server, so the animal and its accessory are
//! one `<svg>` with one blink. The year turns at Tết, local time: the
//! lunar date of the configured offset decides the animal.

use qdash_config::Lang;
use qplat_astro::{lunar_from_solar, year_stem_branch};

use super::{Inputs, Moment, icons, occasion};

/// What `components/mascot.html` prints.
pub struct Mascot {
    /// The art by its file stem (`mascot-ngo`); `None`: no drawing for this year.
    pub art: Option<&'static str>,
    /// The accessory by its outfit id (`tet`, `non-la`, …), merged into `#acc`.
    pub outfit: Option<&'static str>,
    /// The occasion's line for `features/mascot.js` (`data-greeting`), also
    /// said by a visitor's own pet (`components/pet.html`), so without `art` too;
    /// `None` without a greeting or with `[mascot] hints = false`.
    pub greeting: Option<String>,
}

/// The mascot of the lunar year at `moment`, dressed for the day.
pub fn build(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Mascot {
    let art = lunar_from_solar(moment.local.date, moment.offset_s / 60)
        .and_then(|ld| icons::mascot(year_stem_branch(ld.year).branch))
        .map(icons::stem);
    let look = occasion::look(inp, moment);
    Mascot {
        art,
        outfit: look.as_ref().and_then(|l| l.outfit()).map(|o| o.id()),
        greeting: look
            .as_ref()
            .filter(|_| inp.config.mascot.hints)
            .and_then(|l| occasion::greeting(l, lang)),
    }
}
