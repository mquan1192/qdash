//! The markets page (B4, B7, B8, B8a; owner task R1-12, layout v3): the
//! compact prices card, the one-line price strip of the overview, the
//! ticker frame and the Đu đỉnh card and zone content, from the `markets`
//! and `dudinh` sources. The brokers' links moved to the overview's
//! Shortcut zone (`views/shortcut.rs`, owner 18/12/2026). Templates:
//! `components/{prices,price-strip,ticker,dudinh,dudinh-zone}.html`;
//! strings: `markets.ftl`; API: `routes/api/markets.rs`; script:
//! `features/{prices,dudinh}.js`.
//!
//! Every price row is its own live node (`data-qd-src="markets.usd"` …)
//! with its own state and age (R1-PLAN § 5): the strip and the card read
//! the same envelopes and the same `text` keys. The Đu đỉnh content comes
//! in two shapes: the card of the markets page (`wide`) and the
//! overview's Đu đỉnh zone.

use std::cmp::Ordering;

use jiff::Timestamp;
use qdash_config::Lang;
use qdash_data::clock::{Zone, seconds_between};
use qdash_data::hub::{Envelope, Part};
use qdash_data::sources::dudinh::{self, AgeClass, DuDinh};
use qdash_data::sources::markets::{self, ChangeFrom, DayPrices, Fuel, Gold, Markets as Rows, Usd};
use qplat_web::fmt as qfmt;
use serde_json::json;

use super::history::{self, Chart};
use super::kit::{self, About, Cx, Embed, Group, Link, Live, Text};
use super::{Inputs, Text as Arg, args, icons, locale, placeholders, tag};

/// How often the page re-reads `/api/markets` (the feed changes every
/// 10 min at most; ages keep counting in between).
pub const EVERY_S: u32 = 300;

/// The "Thị trường" group.
pub struct Markets {
    pub group: Group,
    /// B8, B8a: the prices card; `None` when `markets` is not configured.
    pub prices: Option<Prices>,
    /// B4: the ticker frame (config `[[embeds]]` with id `ticker`).
    pub ticker: Option<Ticker>,
    /// B7: the Đu đỉnh card under the prices.
    pub dudinh: Option<DuDinhTile>,
}

/// The prices card.
pub struct Prices {
    pub title: String,
    pub about: About,
    pub rows: Vec<Row>,
    /// "Bấm một dòng để xem biểu đồ lớn", beside the shared age line.
    pub hint: String,
}

/// One price row (USD, gold, petrol) in the card or in the strip.
pub struct Row {
    /// `usd`, `gold`, `fuel`.
    pub key: &'static str,
    /// `data-qd-src`: `markets.<key>`.
    pub src: &'static str,
    pub live: Live,
    /// "USD bán", "Vàng miếng SJC", "Xăng E10 RON 95-V".
    pub name: String,
    /// "USD", "SJC", "E10" (the strip).
    pub short: String,
    /// The source's short name: "Vietcombank", "PNJ", "Petrolimex".
    pub by: String,
    /// The row's part of the card's shared age line, `{ago}` for the age:
    /// "xăng {ago}". Empty: the usual words ("Cập nhật …").
    pub foot_fmt: String,
    /// That part at render.
    pub foot: String,
    /// Gold only: in the state of USD and as old, so the card's line says one
    /// age for both (`data-same-age`; kept current by `core/live.js` through
    /// `data-qd-twin`).
    pub same_age: bool,
    /// "/lượng", "/lít" or "".
    pub unit: String,
    /// "—" and what it means for a screen reader.
    pub none: String,
    /// The row's `text` keys at render (see [`usd_text`]); "" for a key
    /// without a value.
    pub text: Text,
    /// The 30-day chart behind the price (the card).
    pub chart: Chart,
}

impl Row {
    /// The text of `key` at render ("" when absent).
    pub fn val(&self, key: &str) -> &str {
        self.text.get(key).map_or("", String::as_str)
    }
}

/// The one-line price strip under the Today card (B8).
pub struct Strip {
    /// `false` without a `markets` source: nothing is printed.
    pub shown: bool,
    /// "Giá trong nước" (screen readers; the strip links to the card).
    pub label: String,
    pub title: String,
    pub items: Vec<Row>,
}

/// The ticker card (B4).
pub struct Ticker {
    pub title: String,
    pub about: Option<About>,
    pub embed: Embed,
}

/// The Đu đỉnh content (B7): the card of the markets page (`wide`) or the compact line of
/// the front door's tile, printed by `components/dudinh.html`.
pub struct DuDinhTile {
    /// The card of the Markets group, under the prices.
    pub wide: bool,
    pub live: Live,
    pub name: String,
    pub icon: Option<String>,
    pub icon_class: &'static str,
    /// The channel page and "Mở kênh Đu đỉnh".
    pub channel: Link,
    /// The video's page (the channel page while there is none).
    pub video_href: String,
    /// The `text` keys at render (see [`dudinh_text`]).
    pub text: Text,
    /// `data-age`: `h12` … `older`, "" without a video.
    pub age: &'static str,
    /// "Chưa đọc được video mới nhất."
    pub empty: String,
    pub about: About,
}

impl DuDinhTile {
    pub fn val(&self, key: &str) -> &str {
        self.text.get(key).map_or("", String::as_str)
    }
}

pub fn build(inp: &Inputs<'_>, lang: Lang) -> Markets {
    let l = tag(lang);
    let cx = Cx::of(inp, lang);
    Markets {
        group: Group::new("markets", inp.i18n.t(l, "nav-markets")),
        prices: inp.sources.markets.is_some().then(|| Prices {
            title: inp.i18n.t(l, "prices-title"),
            about: About::new(
                &cx,
                "prices",
                inp.i18n.t(l, "prices-title"),
                vec![
                    inp.i18n.t(l, "prices-about"),
                    inp.i18n.t(l, "prices-about-limits"),
                ],
            ),
            rows: rows(inp, &cx),
            hint: inp.i18n.t(l, "prices-hint"),
        }),
        ticker: ticker(inp, &cx),
        dudinh: tile(inp, lang, true),
    }
}

pub fn strip(inp: &Inputs<'_>, lang: Lang) -> Strip {
    let l = tag(lang);
    let cx = Cx::of(inp, lang);
    let shown = inp.sources.markets.is_some();
    Strip {
        shown,
        label: inp.i18n.t(l, "prices-title"),
        title: inp.i18n.t(l, "strip-title"),
        items: if shown { rows(inp, &cx) } else { Vec::new() },
    }
}

/// The Đu đỉnh zone of the overview; `None` without the `[dudinh]` item
/// or its source.
pub fn dudinh(inp: &Inputs<'_>, lang: Lang) -> Option<DuDinhTile> {
    tile(inp, lang, false)
}

/// Script strings of the markets group: the endpoint and how often to read
/// it (`features/prices.js`, `features/dudinh.js`).
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Option<serde_json::Value> {
    let s = &inp.config.sources;
    (s.markets.is_some() || s.dudinh.is_some()).then(|| {
        json!({
            "url": format!("/api/markets?lang={}", tag(lang)),
            "every_s": EVERY_S,
        })
    })
}

fn at(now: i64) -> Timestamp {
    Timestamp::from_second(now).unwrap_or(Timestamp::UNIX_EPOCH)
}

/// The three rows at render, each with its own envelope (the same rule as
/// `routes/api/markets.rs`).
fn rows(inp: &Inputs<'_>, cx: &Cx<'_>) -> Vec<Row> {
    let Some(slot) = &inp.sources.markets else {
        return Vec::new();
    };
    let now = at(inp.now);
    let snap = slot.snapshot_at(now);
    let held = snap.value.clone();
    let value = held.as_deref().map(|v| &v.value);
    let part = |pick: fn(&Rows) -> Option<Part>, limits| snap.part(now, limits, pick);
    let usd_env = part(
        |m| m.usd.as_ref().map(|r| Part::of(r, Some(r.fetched_at))),
        markets::USD_GOLD,
    );
    let gold_env = part(
        |m| m.gold.as_ref().map(|r| Part::of(r, Some(r.fetched_at))),
        markets::USD_GOLD,
    );
    let fuel_env = part(
        |m| m.fuel.as_ref().map(|r| Part::of(r, Some(r.fetched_at))),
        markets::FUEL,
    );
    // Days after today were written by a wrong clock: not in the chart.
    let today = Zone::from_minutes(cx.config.utc_offset_minutes()).date(now);
    let days = value.map_or(&[][..], |m| {
        &m.history[..m.history.partition_point(|d| d.date <= today)]
    });
    let mut rows = vec![
        row(
            cx,
            days,
            "usd",
            "markets.usd",
            &usd_env,
            value.and_then(|m| m.usd.as_ref()),
            usd_text,
        ),
        row(
            cx,
            days,
            "gold",
            "markets.gold",
            &gold_env,
            value.and_then(|m| m.gold.as_ref()),
            gold_text,
        ),
        row(
            cx,
            days,
            "fuel",
            "markets.fuel",
            &fuel_env,
            value.and_then(|m| m.fuel.as_ref()),
            fuel_text,
        ),
    ];
    let old = |env: &Envelope| {
        let age = env.age_s.map(|s| kit::duration(cx.i18n, cx.lang, s));
        (env.state, age)
    };
    rows[1].same_age = old(&gold_env) == old(&usd_env);
    rows
}

fn row<T>(
    cx: &Cx<'_>,
    days: &[DayPrices],
    key: &'static str,
    src: &'static str,
    env: &Envelope,
    value: Option<&T>,
    text: fn(&Cx<'_>, &T, &[DayPrices]) -> Text,
) -> Row {
    let i18n = cx.i18n;
    let l = tag(cx.lang);
    let [name, short] = names(cx, key);
    let source = kit::credit(cx, markets::ID, Some(key));
    let text = match value {
        Some(v) if env.value.is_some() => text(cx, v, days),
        _ => Text::new(),
    };
    let live = Live::new(cx, src, env, source);
    let words = match key {
        "gold" => "price-gold-ago",
        "fuel" => "price-fuel-ago",
        _ => "",
    };
    let (foot_fmt, foot) = if words.is_empty() {
        (String::new(), live.foot.clone())
    } else {
        let fmt = i18n.t_args(l, words, &placeholders(&[("ago", "{ago}")]));
        let foot = env
            .age_s
            .filter(|_| !live.foot.is_empty())
            .map(|age| fmt.replace("{ago}", &qfmt::relative(locale(cx.lang), age.max(0))));
        (fmt, foot.unwrap_or_default())
    };
    Row {
        key,
        src,
        live,
        short,
        by: kit::credit_name(cx, markets::ID, Some(key)),
        foot_fmt,
        foot,
        same_age: false,
        unit: match key {
            "gold" => i18n.t(l, "price-per-luong"),
            "fuel" => i18n.t(l, "price-per-litre"),
            _ => String::new(),
        },
        none: i18n.t_args(l, "price-none", &args(&[("name", Arg(&name))])),
        chart: match key {
            "usd" => history::chart(cx, key, &name, days, |d| d.usd, money),
            "gold" => history::chart(cx, key, &name, days, |d| d.gold, millions),
            _ => history::chart(cx, key, &name, days, |d| d.fuel, money),
        },
        name,
        text,
    }
}

fn ticker(inp: &Inputs<'_>, cx: &Cx<'_>) -> Option<Ticker> {
    let e = inp
        .config
        .embeds
        .iter()
        .find(|e| e.id.get_ref() == "ticker")?;
    let title = e.title.get_ref().get(cx.lang).to_owned();
    let about = e.about.as_ref().map(|a| {
        About::new(
            cx,
            "ticker",
            title.clone(),
            vec![a.get_ref().get(cx.lang).to_owned()],
        )
        .source(Some(Link {
            href: e.href.get_ref().clone(),
            label: cx.i18n.t_args(
                tag(cx.lang),
                "source-link",
                &args(&[("name", Arg("TradingView"))]),
            ),
        }))
    });
    let mut embed = Embed::of(cx, e, "ticker");
    embed.open = cx.i18n.t_args(
        tag(cx.lang),
        "open-link",
        &args(&[("name", Arg("TradingView"))]),
    );
    Some(Ticker {
        embed,
        title,
        about,
    })
}

/// The Đu đỉnh content: needs the `[dudinh]` item (link, warning) and its
/// source.
fn tile(inp: &Inputs<'_>, lang: Lang, wide: bool) -> Option<DuDinhTile> {
    let dd = inp.config.dudinh.as_ref()?;
    let slot = inp.sources.dudinh.as_ref()?;
    let l = tag(lang);
    let i18n = inp.i18n;
    let cx = Cx::of(inp, lang);
    let now = at(inp.now);
    let snap = slot.snapshot_at(now);
    let env = snap.envelope();
    let held = snap.value.clone();
    let video = held.as_deref().map(|v| &v.value);
    let name = dd.name.get_ref().get(lang).to_owned();
    let named = args(&[("name", Arg(&name))]);
    let channel = Link {
        href: dd.href.get_ref().clone(),
        label: i18n.t_args(l, "dudinh-open-channel", &named),
    };
    let warning = dd
        .about
        .as_ref()
        .map(|t| t.get_ref().get(lang).to_owned())
        .unwrap_or_else(|| i18n.t(l, "dudinh-warning"));
    let card = || {
        Live::new(&cx, "dudinh", &env, Some(channel_link(&channel)))
            .messages(i18n.t(l, "dudinh-empty"), i18n.t(l, "dudinh-empty"))
    };
    let live = card();
    let unread = |time: &str| i18n.t_args(l, "dudinh-unread", &args(&[("time", Arg(time))]));
    let mut read = card();
    read.badge = unread(&kit::duration(i18n, lang, env.age_s.unwrap_or(0)));
    let about = About::new(
        &cx,
        if wide { "dudinh-card" } else { "dudinh-tile" },
        name.clone(),
        vec![warning, i18n.t(l, "dudinh-about-age")],
    )
    .source(Some(Link {
        href: channel.href.clone(),
        label: channel.label.clone(),
    }))
    .read(
        read,
        i18n.t_args(l, "dudinh-unread", &placeholders(&[("time", "{time}")])),
    );
    let text = match video {
        Some(v) if env.value.is_some() => dudinh_text(&cx, v),
        _ => Text::new(),
    };
    let age = video
        .filter(|_| env.value.is_some())
        .map_or("", |v| age_key(dudinh::age_class(v.published_at, now)));
    Some(DuDinhTile {
        wide,
        live,
        icon: dd
            .icon
            .as_ref()
            .and_then(|i| icons::url(inp.assets, i.get_ref())),
        icon_class: icons::class(dd.icon.as_ref().map(|i| i.get_ref().as_str())),
        video_href: video
            .filter(|_| env.value.is_some())
            .map_or_else(|| channel.href.clone(), |v| v.url.clone()),
        channel,
        text,
        age,
        empty: i18n.t(l, "dudinh-empty"),
        about,
        name,
    })
}

fn channel_link(c: &Link) -> Link {
    Link {
        href: c.href.clone(),
        label: c.label.clone(),
    }
}

/// `data-age` of an age class.
pub fn age_key(class: AgeClass) -> &'static str {
    match class {
        AgeClass::H12 => "h12",
        AgeClass::H24 => "h24",
        AgeClass::H48 => "h48",
        AgeClass::H72 => "h72",
        AgeClass::Older => "older",
    }
}

// The `text` maps of `/api/markets?lang=` (R1-PLAN § 1 convention 2), one
// per row envelope. Keys: `sell` (the card's value), `strip` (the strip's
// value), `sr` (name and value for a screen reader), `buy`, one of `up`,
// `down`, `flat` (the others ""), `basis` (what the change is against);
// `t_up`, `t_down`, `t_flat` and `t_basis`, the same in percent since the
// first day of the 30-day chart;
// petrol also `new` ("Vừa điều chỉnh" for a day after a change) and
// `others` (E10 RON 95-III and E5 RON 92).
// The strip drops the currency unit (all three rows are in đồng; the card,
// the link title and `sr` keep it) so its one line fits a 360 px phone.

/// An amount in đồng: vi `26.290 ₫`, en `26,290 VND`.
fn money(cx: &Cx<'_>, v: u64) -> String {
    qfmt::money_vnd(locale(cx.lang), v as f64)
}

/// An amount in millions of đồng, the unit gold is quoted in ("tr" per
/// lượng, contract B8a): vi `135,5 tr ₫`, en `135.5M VND`.
fn millions(cx: &Cx<'_>, v: u64) -> String {
    let n = qfmt::number(locale(cx.lang), v as f64 / 1_000_000.0);
    cx.i18n
        .t_args(tag(cx.lang), "amount-million", &args(&[("n", Arg(&n))]))
}

/// An amount in đồng without its unit, for the strip: vi `26.290`, en `26,290`.
fn plain(cx: &Cx<'_>, v: u64) -> String {
    qfmt::number(locale(cx.lang), v as f64)
}

/// Millions of đồng without the currency, for the strip: vi `135,5 tr`,
/// en `135.5M`.
fn millions_short(cx: &Cx<'_>, v: u64) -> String {
    let n = qfmt::number(locale(cx.lang), v as f64 / 1_000_000.0);
    cx.i18n.t_args(
        tag(cx.lang),
        "amount-million-short",
        &args(&[("n", Arg(&n))]),
    )
}

/// Name and short label of a row, each from a literal key (the
/// i18n key check reads only literals).
fn names(cx: &Cx<'_>, key: &str) -> [String; 2] {
    let (i, l) = (cx.i18n, tag(cx.lang));
    match key {
        "usd" => [i.t(l, "price-usd"), i.t(l, "price-usd-short")],
        "gold" => [i.t(l, "price-gold"), i.t(l, "price-gold-short")],
        _ => [i.t(l, "price-fuel"), i.t(l, "price-fuel-short")],
    }
}

fn common(cx: &Cx<'_>, key: &str, sell: String, strip: String) -> Text {
    let l = tag(cx.lang);
    let [name, ..] = names(cx, key);
    let mut t = Text::new();
    t.insert(
        "sr",
        cx.i18n.t_args(
            l,
            "price-sr",
            &args(&[("name", Arg(&name)), ("amount", Arg(&sell))]),
        ),
    );
    t.insert("sell", sell);
    t.insert("strip", strip);
    t
}

/// `up`, `down`, `flat` and `basis` of a change (all "" without one).
fn change(cx: &Cx<'_>, t: &mut Text, change: Option<i64>, amount: String, basis: String) {
    let l = tag(cx.lang);
    let a = args(&[("amount", Arg(&amount))]);
    let (up, down, flat) = match change {
        Some(c) if c > 0 => (
            cx.i18n.t_args(l, "price-up", &a),
            String::new(),
            String::new(),
        ),
        Some(c) if c < 0 => (
            String::new(),
            cx.i18n.t_args(l, "price-down", &a),
            String::new(),
        ),
        Some(_) => (String::new(), String::new(), cx.i18n.t(l, "price-flat")),
        None => (String::new(), String::new(), String::new()),
    };
    let basis = if change.is_some() {
        basis
    } else {
        String::new()
    };
    t.insert("up", up);
    t.insert("down", down);
    t.insert("flat", flat);
    t.insert("basis", basis);
}

/// `t_up`, `t_down`, `t_flat` and `t_basis`: how far the price has come
/// since the first day of its chart, in percent ("▼ 1,8%" "từ 23/12"). On
/// the first day, when there is no chart yet, the day's own change.
fn trend(
    cx: &Cx<'_>,
    t: &mut Text,
    history: &[DayPrices],
    pick: fn(&DayPrices) -> Option<u64>,
    now: u64,
) {
    let l = tag(cx.lang);
    let today = Zone::from_minutes(cx.config.utc_offset_minutes()).date(at(cx.now));
    let first = history
        .iter()
        .find_map(|d| Some((d.date, pick(d).filter(|v| *v > 0)?)))
        .filter(|(d, _)| *d < today);
    let Some((date, then)) = first else {
        for (key, day) in [
            ("t_up", "up"),
            ("t_down", "down"),
            ("t_flat", "flat"),
            ("t_basis", "basis"),
        ] {
            let same = t.get(day).cloned().unwrap_or_default();
            t.insert(key, same);
        }
        return;
    };
    let part = (now as f64 - then as f64) / then as f64;
    // one decimal; a move that small would read "0%" gets two
    let digits = if part.abs() < 0.000_5 { 2 } else { 1 };
    let amount = qfmt::percent(locale(cx.lang), part.abs().max(0.000_1), digits);
    let a = args(&[("amount", Arg(&amount))]);
    let (mut up, mut down, mut flat) = (String::new(), String::new(), String::new());
    match now.cmp(&then) {
        Ordering::Greater => up = cx.i18n.t_args(l, "price-up", &a),
        Ordering::Less => down = cx.i18n.t_args(l, "price-down", &a),
        Ordering::Equal => flat = cx.i18n.t(l, "price-flat"),
    }
    t.insert("t_up", up);
    t.insert("t_down", down);
    t.insert("t_flat", flat);
    t.insert(
        "t_basis",
        cx.i18n.t_args(
            l,
            "price-trend-since",
            &args(&[("date", Arg(&day_month(cx, date)))]),
        ),
    );
}

fn day_month(cx: &Cx<'_>, d: jiff::civil::Date) -> String {
    qfmt::Date::new(i32::from(d.year()), d.month() as u8, d.day() as u8)
        .map(|d| qfmt::day_month(locale(cx.lang), d))
        .unwrap_or_default()
}

fn basis_of(cx: &Cx<'_>, from: Option<ChangeFrom>, on: Option<jiff::civil::Date>) -> String {
    let l = tag(cx.lang);
    match (from, on) {
        (Some(ChangeFrom::LastAdjustment), Some(d)) | (None, Some(d)) => {
            let date = day_month(cx, d);
            cx.i18n
                .t_args(l, "price-since-change", &args(&[("label", Arg(&date))]))
        }
        (Some(ChangeFrom::LastAdjustment), None) => cx.i18n.t(l, "price-since-last"),
        _ => cx.i18n.t(l, "price-since-open"),
    }
}

fn buy(cx: &Cx<'_>, amount: String) -> String {
    cx.i18n.t_args(
        tag(cx.lang),
        "price-buy",
        &args(&[("amount", Arg(&amount))]),
    )
}

pub fn usd_text(cx: &Cx<'_>, value: &Usd, history: &[DayPrices]) -> Text {
    let sell = money(cx, value.sell);
    let mut t = common(cx, "usd", sell, plain(cx, value.sell));
    t.insert("buy", buy(cx, money(cx, value.buy)));
    let amount = money(cx, value.change.unwrap_or(0).unsigned_abs());
    change(
        cx,
        &mut t,
        value.change,
        amount,
        basis_of(cx, value.change_from, None),
    );
    trend(cx, &mut t, history, |d| d.usd, value.sell);
    t
}

pub fn gold_text(cx: &Cx<'_>, value: &Gold, history: &[DayPrices]) -> Text {
    let sell = millions(cx, value.sell);
    let mut t = common(cx, "gold", sell, millions_short(cx, value.sell));
    t.insert("buy", buy(cx, millions(cx, value.buy)));
    let amount = millions(cx, value.change.unwrap_or(0).unsigned_abs());
    change(
        cx,
        &mut t,
        value.change,
        amount,
        basis_of(cx, value.change_from, None),
    );
    trend(cx, &mut t, history, |d| d.gold, value.sell);
    t
}

pub fn fuel_text(cx: &Cx<'_>, value: &Fuel, history: &[DayPrices]) -> Text {
    let price = money(cx, value.price);
    let mut t = common(cx, "fuel", price, plain(cx, value.price));
    // petrol has one price: the day it came into force, in the same place
    let term = value.changed_on.map(|d| {
        cx.i18n.t_args(
            tag(cx.lang),
            "price-term",
            &args(&[("date", Arg(&day_month(cx, d)))]),
        )
    });
    t.insert("buy", term.unwrap_or_default());
    let amount = money(cx, value.change.unwrap_or(0).unsigned_abs());
    change(
        cx,
        &mut t,
        value.change,
        amount,
        basis_of(
            cx,
            Some(ChangeFrom::LastAdjustment),
            value.changed_on.filter(|_| value.change.is_some()),
        ),
    );
    trend(cx, &mut t, history, |d| d.fuel, value.price);
    let l = tag(cx.lang);
    let new = value
        .changed_at
        .is_some_and(|t| seconds_between(t, at(cx.now)) < JUST_CHANGED_S);
    t.insert(
        "new",
        if new {
            cx.i18n.t(l, "price-just-changed")
        } else {
            String::new()
        },
    );
    let others: Vec<String> = [
        (value.ron95, cx.i18n.t(l, "price-fuel-95-iii")),
        (value.e5ron92, cx.i18n.t(l, "price-fuel-e5")),
    ]
    .into_iter()
    .filter_map(|(price, name)| {
        let price = money(cx, price?);
        let pair = args(&[("name", Arg(&name)), ("amount", Arg(&price))]);
        // a line breaks between the two fuels, never inside one
        Some(cx.i18n.t_args(l, "price-sr", &pair).replace(' ', "\u{a0}"))
    })
    .collect();
    t.insert("others", others.join(" · "));
    t
}

/// How long petrol says that its price has just changed.
const JUST_CHANGED_S: i64 = 24 * 3600;

/// Keys: `title`, `latest` ("Mới nhất · 2 giờ trước"), `ago` ("2 giờ
/// trước", the front door's tile), `age` (the age
/// class in words), `age_class` (`h12` …, for the script), `vid` (the
/// video id, "" for a channel link; the pulse is keyed on it).
pub fn dudinh_text(cx: &Cx<'_>, value: &DuDinh) -> Text {
    let l = tag(cx.lang);
    let now = at(cx.now);
    let ago = qfmt::relative(
        locale(cx.lang),
        seconds_between(value.published_at, now).max(0),
    );
    let age_class = dudinh::age_class(value.published_at, now);
    let class = age_key(age_class);
    let mut t = Text::new();
    t.insert("title", value.title.clone());
    t.insert("ago", ago.clone());
    t.insert(
        "latest",
        cx.i18n
            .t_args(l, "dudinh-latest", &args(&[("ago", Arg(&ago))])),
    );
    let word = match age_class {
        AgeClass::H12 => cx.i18n.t(l, "dudinh-age-h12"),
        AgeClass::H24 => cx.i18n.t(l, "dudinh-age-h24"),
        AgeClass::H48 => cx.i18n.t(l, "dudinh-age-h48"),
        AgeClass::H72 => cx.i18n.t(l, "dudinh-age-h72"),
        AgeClass::Older => cx.i18n.t(l, "dudinh-age-older"),
    };
    t.insert("age", word);
    t.insert("age_class", class.to_owned());
    t.insert("vid", value.video_id.clone().unwrap_or_default());
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdash_config::Config;

    fn config() -> Config {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../config/example/qdash.toml"
        );
        let text = std::fs::read_to_string(path).expect("example config");
        qdash_config::load_str(&text, "qdash.toml")
            .expect("valid example")
            .config
    }

    fn ts(s: &str) -> Timestamp {
        s.parse().expect("timestamp")
    }

    fn with<R>(lang: Lang, f: impl FnOnce(&Cx<'_>) -> R) -> R {
        let i18n = crate::state::i18n().expect("locales");
        let config = config();
        let cx = Cx {
            i18n: &i18n,
            lang,
            config: &config,
            now: ts("2026-12-17T03:12:00Z").as_second(),
        };
        f(&cx)
    }

    fn usd(change: Option<i64>) -> Usd {
        Usd {
            buy: 25_880,
            transfer: 25_910,
            sell: 26_290,
            change,
            change_from: change.map(|_| ChangeFrom::DayOpen),
            quoted_at: ts("2026-12-17T02:58:00Z"),
            fetched_at: ts("2026-12-17T03:00:02Z"),
        }
    }

    #[test]
    fn money_format_in_both_languages() {
        let vi = with(Lang::Vi, |cx| usd_text(cx, &usd(Some(30)), &[]));
        assert_eq!(vi["sell"], "26.290 ₫");
        assert_eq!(vi["strip"], "26.290");
        assert_eq!(vi["buy"], "mua 25.880 ₫");
        assert_eq!(vi["up"], "▲ 30 ₫");
        assert_eq!(vi["down"], "");
        assert_eq!(vi["basis"], "từ đầu ngày");
        assert_eq!(vi["sr"], "USD bán: 26.290 ₫");
        let en = with(Lang::En, |cx| usd_text(cx, &usd(Some(-30)), &[]));
        assert_eq!(en["sell"], "26,290 VND");
        assert_eq!(en["strip"], "26,290");
        assert_eq!(en["down"], "▼ 30 VND");
        assert_eq!(en["up"], "");
        let flat = with(Lang::Vi, |cx| usd_text(cx, &usd(Some(0)), &[]));
        assert_eq!(flat["flat"], "Không đổi");
        let none = with(Lang::Vi, |cx| usd_text(cx, &usd(None), &[]));
        assert_eq!((none["up"].as_str(), none["basis"].as_str()), ("", ""));
    }

    #[test]
    fn gold_in_millions_and_fuel_against_the_last_change() {
        let gold = Gold {
            buy: 131_500_000,
            sell: 135_500_000,
            change: Some(500_000),
            change_from: Some(ChangeFrom::DayOpen),
            per: markets::Per::Luong,
            product: None,
            fetched_at: ts("2026-12-17T03:00:02Z"),
        };
        let vi = with(Lang::Vi, |cx| gold_text(cx, &gold, &[]));
        assert_eq!(vi["sell"], "135,5 tr ₫");
        assert_eq!(vi["strip"], "135,5 tr");
        assert_eq!(vi["buy"], "mua 131,5 tr ₫");
        assert_eq!(vi["up"], "▲ 0,5 tr ₫");
        let en = with(Lang::En, |cx| gold_text(cx, &gold, &[]));
        assert_eq!(en["sell"], "135.5M VND");
        assert_eq!(en["strip"], "135.5M");
        let fuel = Fuel {
            price: 21_030,
            change: Some(-690),
            changed_on: Some(jiff::civil::date(2026, 12, 11)),
            changed_at: Some(ts("2026-12-11T08:10:00Z")),
            ron95: Some(20_530),
            e5ron92: None,
            per: markets::Per::Litre,
            fetched_at: ts("2026-12-17T01:30:01Z"),
        };
        let vi = with(Lang::Vi, |cx| fuel_text(cx, &fuel, &[]));
        assert_eq!(vi["sell"], "21.030 ₫");
        assert_eq!(vi["strip"], "21.030");
        assert_eq!(vi["down"], "▼ 690 ₫");
        assert_eq!(vi["basis"], "so với kỳ 11/12");
        assert_eq!(vi["buy"], "kỳ 11/12");
        assert_eq!(vi["others"], "E10\u{a0}RON\u{a0}95-III:\u{a0}20.530\u{a0}₫");
        assert_eq!(vi["new"], "", "changed six days ago");
        let today = Fuel {
            changed_at: Some(ts("2026-12-16T08:10:00Z")),
            e5ron92: Some(19_880),
            ..fuel.clone()
        };
        let vi = with(Lang::Vi, |cx| fuel_text(cx, &today, &[]));
        assert_eq!(vi["new"], "Vừa điều chỉnh");
        assert_eq!(
            vi["others"],
            "E10\u{a0}RON\u{a0}95-III:\u{a0}20.530\u{a0}₫ · E5\u{a0}RON\u{a0}92:\u{a0}19.880\u{a0}₫"
        );
        let en = with(Lang::En, |cx| fuel_text(cx, &fuel, &[]));
        assert_eq!(en["basis"], "since the 11 Dec change");
    }

    /// The row says the change since the chart's first day; without an older
    /// day it repeats the day's own change.
    #[test]
    fn the_trend_of_the_chart() {
        let day = |d: &str, usd: Option<u64>| DayPrices {
            date: d.parse().expect("date"),
            usd,
            gold: None,
            fuel: None,
        };
        let say = |history: &[DayPrices]| {
            let t = with(Lang::Vi, |cx| usd_text(cx, &usd(Some(30)), history));
            [&t["t_up"], &t["t_down"], &t["t_flat"], &t["t_basis"]]
                .map(|s| s.replace('\u{a0}', " "))
        };
        // a first day without a dollar rate is passed over
        let up = [
            day("2026-11-17", None),
            day("2026-11-18", Some(26_000)),
            day("2026-12-17", Some(26_290)),
        ];
        assert_eq!(say(&up), ["▲ 1,1%", "", "", "từ 18/11"]);
        assert_eq!(
            say(&[day("2026-11-18", Some(26_500))]),
            ["", "▼ 0,8%", "", "từ 18/11"]
        );
        assert_eq!(
            say(&[day("2026-11-18", Some(26_290))]),
            ["", "", "Không đổi", "từ 18/11"]
        );
        // never "0%" for a price that moved
        assert_eq!(say(&[day("2026-11-18", Some(26_289))])[0], "▲ 0,01%");
        // only today in the chart, or no chart
        for short in [&[day("2026-12-17", Some(26_290))][..], &[]] {
            assert_eq!(say(short), ["▲ 30 ₫", "", "", "từ đầu ngày"]);
        }
    }

    #[test]
    fn dudinh_latest_and_age_class() {
        let v = DuDinh {
            video_id: Some("qdTestVid01".to_owned()),
            title: "Phiên chiều".to_owned(),
            url: "https://www.youtube.com/watch?v=qdTestVid01".to_owned(),
            published_at: ts("2026-12-17T01:30:05Z"),
        };
        let vi = with(Lang::Vi, |cx| dudinh_text(cx, &v));
        assert_eq!(vi["latest"], "Mới nhất · 1 giờ trước");
        assert_eq!(vi["age_class"], "h12");
        assert_eq!(vi["vid"], "qdTestVid01");
        let old = DuDinh {
            published_at: ts("2026-12-09T01:30:05Z"),
            ..v
        };
        let en = with(Lang::En, |cx| dudinh_text(cx, &old));
        assert_eq!(en["latest"], "Latest · 8 days ago");
        assert_eq!(en["age_class"], "older");
    }
}
