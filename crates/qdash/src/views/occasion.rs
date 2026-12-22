//! The occasion of the day (R2-PLAN § 2.4): at most one, server-rendered as
//! `<html data-occasion="<id>" data-fx="<effect>">` (`base.html`; and
//! `data-fx-lasts` when the effect goes on), its
//! decoration over the sky (`components/deco.html`) and the mascot's outfit
//! (`views/mascot.rs`). An ordinary day adds no byte.
//!
//! Which occasion: `occasions::current` (nearest day first, then config
//! order; the rain look only when no dated occasion dresses the day). The
//! page cache keys on the local date too (`routes/pages.rs`), so a new day
//! shows on the next load after midnight.

use jiff::Timestamp;
use qdash_config::Lang;
use qdash_data::source::State;
use qdash_data::sources::occasions::{self, Current};
use qdash_data::sources::weather;

use super::{Inputs, Moment};

/// The active occasion, as the page prints it.
pub struct Occasion {
    /// The config id (`data-occasion`), `rain` for the rain look.
    pub id: String,
    /// The one-shot effect (`data-fx`), if the occasion has one.
    pub fx: Option<&'static str>,
    /// The effect goes on while the page is in use (`data-fx-lasts`).
    pub fx_lasts: bool,
    /// The piece over the sky (`components/deco.html`): the config
    /// decoration's id, or `rain` for the rain layer.
    pub deco: Option<&'static str>,
}

/// The look of the day at `moment`, if any (shared with `views/mascot.rs`).
pub fn look<'a>(inp: &Inputs<'a>, moment: &Moment) -> Option<Current<'a>> {
    let date = civil(moment)?;
    occasions::current(inp.config, date, moment.offset_s / 60, raining(inp))
}

/// The occasion active at `moment`, if any.
pub fn current(inp: &Inputs<'_>, moment: &Moment) -> Option<Occasion> {
    let look = look(inp, moment)?;
    let deco = match &look {
        Current::Rain => Some("rain"),
        Current::Occasion { .. } => look.decoration().map(|d| d.id()),
    };
    Some(Occasion {
        id: look.id().to_owned(),
        fx: look.effect().map(|e| e.id()),
        fx_lasts: look.effect_lasts(),
        deco,
    })
}

/// The occasion's greeting in `lang`, for the mascot.
pub fn greeting(look: &Current<'_>, lang: Lang) -> Option<String> {
    look.greeting().map(|g| g.get(lang).to_owned())
}

/// The local date of `moment` as a `jiff` date.
pub(crate) fn civil(moment: &Moment) -> Option<jiff::civil::Date> {
    let d = moment.date();
    jiff::civil::Date::new(
        i16::try_from(d.year()).ok()?,
        i8::try_from(d.month()).ok()?,
        i8::try_from(d.day()).ok()?,
    )
    .ok()
}

/// The weather source holds a fresh value whose code is rain.
fn raining(inp: &Inputs<'_>) -> bool {
    let Some(slot) = &inp.sources.weather else {
        return false;
    };
    let ts = Timestamp::from_second(inp.now).unwrap_or(Timestamp::UNIX_EPOCH);
    let snap = slot.snapshot_at(ts);
    snap.state == State::Fresh
        && snap
            .value
            .as_ref()
            .is_some_and(|v| occasions::is_rain(weather::sky(v.value.weather.now.code)))
}
