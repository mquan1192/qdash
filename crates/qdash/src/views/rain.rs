//! The rain card (B3, B3a; owner task R1-11): a native six-hour summary,
//! three days and hourly bars from the `weather` source, above the
//! sandboxed Windy frame. Template: `components/rain.html`; strings:
//! `rain.ftl`. It sits in the calendar group until the coordinator moves it.

use qdash_config::Lang;

use super::Inputs;

/// The rain card; `shown` is `false` until R1-11 (nothing is printed).
pub struct Rain {
    pub shown: bool,
}

pub fn build(_inp: &Inputs<'_>, _lang: Lang) -> Rain {
    Rain { shown: false }
}

/// Script strings of the rain card; R1-11.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}
