//! The 30-day chart of a price (USD, gold, petrol): a popover of the prices
//! card with one line, its highest and lowest price and a tooltip for each
//! day. Drawn here as SVG; no script and nothing fetched. The days come
//! from `markets::Markets::history`, one per day qdash ran, so the line
//! starts short on a new server. USD and gold move from day to day; petrol
//! holds its price until the next adjustment, so its line has steps.
//! Template: `components/price-chart.html`; strings: `markets.ftl`.

use jiff::civil::Date;
use qdash_data::sources::markets::DayPrices;
use qplat_web::fmt as qfmt;

use super::kit::Cx;
use super::{Text as Arg, args, locale, tag};

/// The drawing's own units (`viewBox="0 0 300 96"`), with room for the
/// marks at the edges.
const W: f64 = 300.0;
const TOP: f64 = 10.0;
const BOTTOM: f64 = 82.0;
const LEFT: f64 = 6.0;
const RIGHT: f64 = 294.0;

/// The days of a full chart, both ends counted.
const FULL: i32 = 30;

/// The popover of one price.
pub struct Chart {
    /// `usd`, `gold`, `fuel`; the popover is `ph-<key>`.
    pub key: &'static str,
    /// "USD bán, 30 ngày qua"; "USD bán, từ 23/12" until the line is that long.
    pub title: String,
    /// The button's words after the price: "Xem biểu đồ giá".
    pub open: String,
    /// `None` with fewer than two days.
    pub plot: Option<Plot>,
    /// Shown instead of the plot.
    pub wait: String,
}

pub struct Plot {
    /// What the picture shows, in one sentence.
    pub label: String,
    /// `points` of the line.
    pub line: String,
    /// The last price's mark.
    pub last: (String, String),
    pub days: Vec<Day>,
    pub from: String,
    pub to: String,
    pub high: String,
    pub low: String,
}

/// The column of one day: its tooltip and where the pointer finds it.
pub struct Day {
    pub x: String,
    pub w: String,
    pub text: String,
}

/// The chart of `key` with `pick` its price and `money` how it is written.
pub fn chart(
    cx: &Cx<'_>,
    key: &'static str,
    name: &str,
    history: &[DayPrices],
    pick: fn(&DayPrices) -> Option<u64>,
    money: fn(&Cx<'_>, u64) -> String,
) -> Chart {
    let l = tag(cx.lang);
    let points: Vec<(Date, u64)> = history
        .iter()
        .filter_map(|d| Some((d.date, pick(d)?)))
        .collect();
    let title = match (points.first(), points.last()) {
        (Some(first), Some(last)) if days(first.0, last.0) + 1 < FULL => cx.i18n.t_args(
            l,
            "price-chart-since",
            &args(&[("name", Arg(name)), ("date", Arg(&date(cx, first.0)))]),
        ),
        _ => cx
            .i18n
            .t_args(l, "price-chart-title", &args(&[("name", Arg(name))])),
    };
    Chart {
        key,
        title,
        open: cx.i18n.t(l, "price-chart-open"),
        plot: plot(cx, &points, key == "fuel", money),
        wait: cx.i18n.t(l, "price-chart-wait"),
    }
}

fn plot(
    cx: &Cx<'_>,
    points: &[(Date, u64)],
    steps: bool,
    money: fn(&Cx<'_>, u64) -> String,
) -> Option<Plot> {
    let ((first, _), (last, _)) = (*points.first()?, *points.last()?);
    let span = days(first, last);
    if span < 1 {
        return None;
    }
    let low = points.iter().map(|p| p.1).min()?;
    let high = points.iter().map(|p| p.1).max()?;
    let x = |d: Date| LEFT + (RIGHT - LEFT) * f64::from(days(first, d)) / f64::from(span);
    let y = |v: u64| {
        if high == low {
            return (TOP + BOTTOM) / 2.0;
        }
        BOTTOM - (BOTTOM - TOP) * (v - low) as f64 / (high - low) as f64
    };
    let mut line = String::new();
    let mut before = None;
    for (d, v) in points {
        let (px, py) = (num(x(*d)), num(y(*v)));
        if steps && let Some(old) = before.replace(py.clone()) {
            line.push_str(&format!("{px},{old} "));
        }
        line.push_str(&format!("{px},{py} "));
    }
    line.truncate(line.trim_end().len());
    let (_, now) = *points.last()?;
    let l = tag(cx.lang);
    let (from, to) = (date(cx, first), date(cx, last));
    let (high, low) = (money(cx, high), money(cx, low));
    Some(Plot {
        label: cx.i18n.t_args(
            l,
            "price-chart-label",
            &args(&[
                ("from", Arg(&from)),
                ("to", Arg(&to)),
                ("high", Arg(&high)),
                ("low", Arg(&low)),
            ]),
        ),
        line,
        last: (num(x(last)), num(y(now))),
        days: columns(points, x)
            .map(|(d, v, at, w)| Day {
                x: num(at),
                w: num(w),
                text: cx.i18n.t_args(
                    l,
                    "price-chart-day",
                    &args(&[("date", Arg(&date(cx, d))), ("amount", Arg(&money(cx, v)))]),
                ),
            })
            .collect(),
        from,
        to,
        high: cx
            .i18n
            .t_args(l, "price-chart-high", &args(&[("amount", Arg(&high))])),
        low: cx
            .i18n
            .t_args(l, "price-chart-low", &args(&[("amount", Arg(&low))])),
    })
}

/// Each point with the column around it: halfway to its neighbours, and to
/// the edge of the drawing at both ends.
fn columns<'a>(
    points: &'a [(Date, u64)],
    x: impl Fn(Date) -> f64 + 'a,
) -> impl Iterator<Item = (Date, u64, f64, f64)> + 'a {
    points.iter().enumerate().map(move |(i, (d, v))| {
        let middle = |j: usize| points.get(j).map(|p| f64::midpoint(x(*d), x(p.0)));
        let left = i.checked_sub(1).and_then(&middle).unwrap_or(0.0);
        let right = middle(i + 1).unwrap_or(W);
        (*d, *v, left, right - left)
    })
}

fn days(from: Date, to: Date) -> i32 {
    from.until(to).map_or(0, |s| s.get_days())
}

fn date(cx: &Cx<'_>, d: Date) -> String {
    qfmt::Date::new(i32::from(d.year()), d.month() as u8, d.day() as u8)
        .map(|d| qfmt::day_month(locale(cx.lang), d))
        .unwrap_or_default()
}

/// At most one decimal: `6`, `150.5`.
fn num(v: f64) -> String {
    let s = format!("{v:.1}");
    s.strip_suffix(".0").map(str::to_owned).unwrap_or(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdash_config::Lang;

    fn draw(points: &[(i8, u64)], steps: bool) -> Option<Plot> {
        let i18n = crate::state::i18n().expect("locales");
        let text = include_str!("../../../../config/example/qdash.toml");
        let config = qdash_config::load_str(text, "qdash.toml").unwrap().config;
        let cx = Cx {
            i18n: &i18n,
            lang: Lang::Vi,
            config: &config,
            now: 0,
        };
        let points: Vec<_> = points
            .iter()
            .map(|(d, v)| (jiff::civil::date(2026, 12, *d), *v))
            .collect();
        plot(&cx, &points, steps, |_, v| v.to_string())
    }

    #[test]
    fn a_line_from_the_lowest_to_the_highest_price() {
        let p = draw(&[(1, 100), (2, 300), (5, 200)], false).unwrap();
        assert_eq!(p.line, "6,82 78,10 294,46");
        assert_eq!(p.last, ("294".to_owned(), "46".to_owned()));
        assert_eq!((p.from.as_str(), p.to.as_str()), ("01/12", "05/12"));
        assert_eq!(p.high, "Cao nhất 300");
        assert_eq!(p.low, "Thấp nhất 100");
        assert_eq!(p.days[1].text, "02/12: 300");
        // The columns cover the drawing without a gap.
        let widths: Vec<_> = p
            .days
            .iter()
            .map(|d| (d.x.as_str(), d.w.as_str()))
            .collect();
        assert_eq!(widths, [("0", "42"), ("42", "144"), ("186", "114")]);
    }

    #[test]
    fn petrol_holds_its_price_until_the_next_one() {
        let p = draw(&[(1, 100), (2, 300), (5, 200)], true).unwrap();
        assert_eq!(p.line, "6,82 78,82 78,10 294,10 294,46");
    }

    #[test]
    fn one_day_is_no_line_and_a_still_price_is_level() {
        assert!(draw(&[], false).is_none());
        assert!(draw(&[(1, 100)], false).is_none());
        assert_eq!(
            draw(&[(1, 100), (2, 100)], false).unwrap().line,
            "6,46 294,46"
        );
    }
}
