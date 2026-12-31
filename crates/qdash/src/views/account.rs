//! The account button, its panel and the egg (owner, 28/12/2026): markup that
//! is the same for every visitor. Who is signed in is only known to the
//! browser, through `/api/me` (`features/account.js`), so the page can be
//! stored and shared as before. Templates: `components/{account,pet}.html`.

use qdash_config::Lang;
use qplat_astro::canchi::Branch;
use qplat_astro::{SolarDate, tet};

use super::{Inputs, placeholders, tag};

/// The first and the last lunar year `qplat-astro` knows.
pub const YEARS: (i32, i32) = (1900, 2100);

pub struct Account {
    /// `[account] button`: guests see the sign-in button.
    pub button: bool,
    /// Key and name of the twelve con giáp in order: `ty:Tý (chuột)|suu:…`.
    pub signs_line: String,
    /// Tết of every year of [`YEARS`]: one base-36 digit per year, the days
    /// after 20 January. The browser finds the con giáp with it, so the birth
    /// year is never sent.
    pub tet: String,
    pub first_year: i32,
    // Sentences the script completes (`{name}`, `{sign}`, …).
    pub noname: String,
    pub hello: String,
    pub open: String,
    pub is: String,
    pub tet_line: String,
    pub bad_year: String,
}

pub fn build(inp: &Inputs<'_>, lang: Lang) -> Account {
    let l = tag(lang);
    let i18n = inp.i18n;
    Account {
        button: inp.config.account.button,
        signs_line: Branch::ALL
            .map(|b| format!("{}:{}", b.key(), sign_name(inp, l, b)))
            .join("|"),
        tet: tet_table(inp.config.utc_offset_minutes()),
        first_year: YEARS.0,
        noname: i18n.t_args(l, "pet-noname", &placeholders(&[("sign", "{sign}")])),
        hello: i18n.t_args(l, "pet-hello", &placeholders(&[("name", "{name}")])),
        open: i18n.t_args(l, "pet-open", &placeholders(&[("name", "{name}")])),
        is: i18n.t_args(l, "pet-is", &placeholders(&[("sign", "{sign}")])),
        tet_line: i18n.t_args(
            l,
            "pet-tet",
            &placeholders(&[("year", "{year}"), ("date", "{date}")]),
        ),
        bad_year: i18n.t_args(
            l,
            "pet-year-bad",
            &placeholders(&[("from", "{from}"), ("to", "{to}")]),
        ),
    }
}

/// See [`Account::tet`]; `-` for a year without a date (none in the range).
fn tet_table(offset_min: i32) -> String {
    (YEARS.0..=YEARS.1)
        .map(|year| {
            let date = tet(year, offset_of(year, offset_min));
            date.and_then(|d| after_20_january(year, d))
                .and_then(|n| char::from_digit(n, 36))
                .unwrap_or('-')
        })
        .collect()
}

/// Vietnam's calendars counted the moon at UTC+8 until 1967
/// (`crates/qplat-astro/README.md`): Tết 1965 was on 2 February.
fn offset_of(year: i32, today: i32) -> i32 {
    if year < 1968 { 480 } else { today }
}

fn after_20_january(year: i32, date: SolarDate) -> Option<u32> {
    u32::try_from(date.jdn() - SolarDate::new(year, 1, 20)?.jdn()).ok()
}

/// "Ngọ (ngựa)", "Horse".
fn sign_name(inp: &Inputs<'_>, l: &str, sign: Branch) -> String {
    let i18n = inp.i18n;
    match sign {
        Branch::Ty => i18n.t(l, "sign-ty"),
        Branch::Suu => i18n.t(l, "sign-suu"),
        Branch::Dan => i18n.t(l, "sign-dan"),
        Branch::Mao => i18n.t(l, "sign-mao"),
        Branch::Thin => i18n.t(l, "sign-thin"),
        Branch::Ti => i18n.t(l, "sign-ti"),
        Branch::Ngo => i18n.t(l, "sign-ngo"),
        Branch::Mui => i18n.t(l, "sign-mui"),
        Branch::Than => i18n.t(l, "sign-than"),
        Branch::Dau => i18n.t(l, "sign-dau"),
        Branch::Tuat => i18n.t(l, "sign-tuat"),
        Branch::Hoi => i18n.t(l, "sign-hoi"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table the browser reads gives Tết back, for years on both sides of
    /// the range and the ones people ask about.
    #[test]
    fn the_table_holds_tet_of_every_year() {
        let table = tet_table(420);
        assert_eq!(table.len(), 201);
        assert!(!table.contains('-'), "{table}");
        let at = |year: i32| {
            let digit = table.as_bytes()[usize::try_from(year - YEARS.0).unwrap()] as char;
            let days = digit.to_digit(36).unwrap();
            let d = SolarDate::new(year, 1, 20)
                .unwrap()
                .add_days(i32::try_from(days).unwrap());
            (d.month(), d.day())
        };
        for (year, tet) in [
            (1903, (1, 29)),
            (1935, (2, 4)),
            (1965, (2, 2)),  // UTC+8 until 1967: a day after the UTC+7 date
            (1968, (1, 29)), // the North; a day later in the South
            (1984, (2, 2)),
            (1985, (1, 21)), // Vietnam a month before China
            (1990, (1, 27)),
            (2000, (2, 5)),
            (2007, (2, 17)), // a day before China
            (2026, (2, 17)),
            (2027, (2, 6)),
        ] {
            assert_eq!(at(year), tet, "{year}");
        }
    }
}
