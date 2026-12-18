//! The calendar card (B1a, B1b; owner task R1-10): the current month's grid
//! with lunar days, holidays and solar terms, month navigation and the day
//! details. The grid comes from `qdash_data::calendar::month`, the same
//! function `/api/calendar/{yyyy-mm}` answers with (`routes/api/calendar.rs`).
//! Templates: `components/calendar*.html`; strings: `calendar.ftl`.

use qdash_config::Lang;

use super::kit::Group;
use super::{Inputs, Moment, tag};

/// The "Lịch" group.
pub struct Calendar {
    pub group: Group,
    /// The R1 placeholder text; `None` once R1-10 ships the grid.
    pub soon: Option<String>,
}

/// The calendar group at `moment` (the month shown is the local one).
pub fn build(inp: &Inputs<'_>, lang: Lang, _moment: &Moment) -> Calendar {
    let l = tag(lang);
    Calendar {
        group: Group::new("calendar", inp.i18n.t(l, "nav-calendar")),
        soon: Some(inp.i18n.t(l, "soon-calendar")),
    }
}

/// Script strings of the calendar (month names, navigation); R1-10.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}
