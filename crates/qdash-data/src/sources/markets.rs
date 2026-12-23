//! `markets` (contract B8, B8a): the dollar from Vietcombank's rate XML, SJC
//! gold from PNJ's price JSON, petrol from the table of giaxanghomnay.com
//! (Petrolimex publishes its own prices as pictures only).
//!
//! Three rows, each with its own time (`fetched_at`) and limits: USD and gold
//! [`USD_GOLD`], petrol [`FUEL`]. Each row is read and checked alone; a row
//! that fails keeps the one we hold, with its own time, and the others are
//! not touched. No fresh row at all is a failed read. The slot's `as_of` is
//! the newest row's, and the slot policy (8 d / 30 d) is the loosest pair;
//! the row envelopes apply their own limits through `Snapshot::part`.
//!
//! What a row needs from the past is kept in the value, so it survives a
//! restart: the day's first prices ([`DayOpen`]), the petrol price before
//! the last adjustment, and one line per day for the chart
//! ([`HISTORY_DAYS`]). Petrol changes about once a week, so its page is read
//! every [`FUEL_EVERY`] only, and [`FUEL_RETRY`] after a failure.

use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use bytes::Bytes;
use jiff::civil::{Date, DateTime};
use jiff::{Timestamp, tz::Offset};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Setup;
use crate::clock::Zone;
use crate::http::{ErrorKind, FetchError, Http, Request};
use crate::hub::Limits;
use crate::source::{FetchCx, Fetched, Policy, Source, Update};
use crate::text::{is_word, unescape_html};
use crate::xml;

/// The config id.
pub const ID: &str = "markets";
/// USD and gold rows: stale after 6 h, expired after 72 h.
pub const USD_GOLD: Limits = Limits {
    stale_after: Some(Duration::from_secs(6 * 3600)),
    expire_after: Some(Duration::from_secs(72 * 3600)),
};
/// Petrol row: stale after 8 days, expired after 30 days.
pub const FUEL: Limits = Limits {
    stale_after: Some(Duration::from_secs(8 * 86_400)),
    expire_after: Some(Duration::from_secs(30 * 86_400)),
};
/// Days kept for the chart, today included.
pub const HISTORY_DAYS: usize = 31;
/// The petrol page is read again after this long.
pub const FUEL_EVERY: Duration = Duration::from_secs(3 * 3600);
/// A petrol page that failed is not asked again before this.
pub const FUEL_RETRY: Duration = Duration::from_secs(3600);

const USD_URL: &str =
    "https://portal.vietcombank.com.vn/Usercontrols/TVPortal.TyGia/pXML.aspx?b=10";
const GOLD_URL: &str = "https://edge-api.pnj.io/ecom-frontend/v1/get-gold-price?zone=00";
const FUEL_URL: &str = "https://giaxanghomnay.com/";

/// The three rows as held; stored. `None`: the row never had a valid value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Markets {
    pub usd: Option<Usd>,
    pub gold: Option<Gold>,
    pub fuel: Option<Fuel>,
    /// The first prices of the day.
    #[serde(default)]
    pub day_open: Option<DayOpen>,
    /// The last prices of each day, oldest first.
    #[serde(default)]
    pub history: Vec<DayPrices>,
}

/// The first prices read on `date`; the day's change counts from them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayOpen {
    pub date: Date,
    pub usd: Option<u64>,
    pub gold: Option<u64>,
}

/// The last prices read on `date`: USD and gold selling, E10 RON 95-V.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayPrices {
    pub date: Date,
    pub usd: Option<u64>,
    pub gold: Option<u64>,
    pub fuel: Option<u64>,
}

/// Vietcombank cash rate, đồng per USD; the `usd` envelope value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usd {
    pub buy: u64,
    pub transfer: u64,
    pub sell: u64,
    /// `sell` minus the day's opening sell; `None` without a basis.
    pub change: Option<i64>,
    pub change_from: Option<ChangeFrom>,
    /// The bank's own time of the quote.
    pub quoted_at: Timestamp,
    /// The row's `as_of`.
    pub fetched_at: Timestamp,
}

/// SJC bar listed by PNJ, đồng per lượng; the `gold` envelope value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gold {
    pub buy: u64,
    pub sell: u64,
    pub change: Option<i64>,
    pub change_from: Option<ChangeFrom>,
    pub per: Per,
    /// PNJ's product line, for the about text only.
    pub product: Option<String>,
    pub fetched_at: Timestamp,
}

/// Petrolimex region 1, E10 RON 95-V, đồng per litre; the `fuel` envelope
/// value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fuel {
    pub price: u64,
    /// Against the previous price adjustment, dated `changed_on`.
    pub change: Option<i64>,
    pub changed_on: Option<Date>,
    /// When qdash first read the new price; `None` when it was not running.
    #[serde(default)]
    pub changed_at: Option<Timestamp>,
    /// E10 RON 95-III and E5 RON 92, when the table lists them.
    #[serde(default)]
    pub ron95: Option<u64>,
    #[serde(default)]
    pub e5ron92: Option<u64>,
    pub per: Per,
    pub fetched_at: Timestamp,
}

/// The basis of a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeFrom {
    /// Against the first price of the day (USD, gold).
    DayOpen,
    /// Against the price before the last adjustment (petrol).
    LastAdjustment,
}

/// The unit a price is quoted per.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Per {
    Luong,
    Litre,
}

/// Vietnam's offset: the bank's quote time is written without one.
const LOCAL: i32 = 7 * 3600;
/// A bank quote may be this much older than the read (the Tết break), or
/// lead it by [`crate::source::MAX_FUTURE`].
const QUOTE_BEHIND: i64 = 15 * 86_400;
const QUOTE_AHEAD: i64 = 5 * 60;
const USD: (u64, u64) = (10_000, 100_000);
const GOLD: (u64, u64) = (10_000_000, 1_000_000_000);
const PETROL: (u64, u64) = (10_000, 60_000);
/// The column of the petrol table we read.
const ZONE_1: &str = "Giá vùng 1";

/// The adapter for `setup`.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Markets> + use<> {
    Adapter {
        usd: setup.url("usd", USD_URL),
        gold: setup.url("gold", GOLD_URL),
        fuel: setup.url("fuel", FUEL_URL),
        agent: setup.agent(),
        policy: setup.policy.clone(),
        fuel_failed: Mutex::new(None),
    }
}

/// No row at all.
pub fn is_empty(v: &Markets) -> bool {
    v.usd.is_none() && v.gold.is_none() && v.fuel.is_none()
}

/// One line for `qdash check-sources`.
pub fn describe(v: &Markets) -> String {
    let n = [v.usd.is_some(), v.gold.is_some(), v.fuel.is_some()];
    format!("{} of 3 prices", n.iter().filter(|x| **x).count())
}

struct Adapter {
    usd: String,
    gold: String,
    fuel: String,
    agent: String,
    policy: Policy,
    /// When the petrol page last failed while a price of the same read
    /// answered; a good answer clears it.
    fuel_failed: Mutex<Option<Timestamp>>,
}

impl Adapter {
    async fn get(&self, http: &Http, url: &str) -> Result<Bytes, FetchError> {
        let req = Request::get(url).user_agent(&self.agent).same_site();
        Ok(http.send(req).await?.ok()?.body)
    }

    fn last_failure(&self) -> MutexGuard<'_, Option<Timestamp>> {
        self.fuel_failed.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Source for Adapter {
    type Value = Markets;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx<Markets>) -> Result<Update<Markets>, FetchError> {
        let held = cx.held();
        let due = held
            .and_then(|h| h.fuel.as_ref())
            .is_none_or(|f| older(f.fetched_at, cx.now(), FUEL_EVERY))
            && self
                .last_failure()
                .is_none_or(|at| older(at, cx.now(), FUEL_RETRY));
        let (usd, gold, fuel) = tokio::join!(
            self.get(&cx.http, &self.usd),
            self.get(&cx.http, &self.gold),
            async {
                if due {
                    Some(self.get(&cx.http, &self.fuel).await)
                } else {
                    None
                }
            }
        );
        let now = cx.now();
        let read = Read {
            usd: usd.and_then(|b| decode_usd(&b, now)),
            gold: gold.and_then(|b| decode_gold(&b)),
            fuel: fuel.map(|b| b.and_then(|b| decode_fuel(&b))),
        };
        let said = |sell: u64| sell.to_string();
        cx.parts.report("usd", answer(&read.usd, |q| said(q.sell)));
        cx.parts
            .report("gold", answer(&read.gold, |q| said(q.sell)));
        if let Some(f) = &read.fuel {
            cx.parts.report("fuel", answer(f, |q| said(q.ron95v)));
            // With every address down it is our network: ask again soon.
            let theirs = f.is_err() && (read.usd.is_ok() || read.gold.is_ok());
            *self.last_failure() = theirs.then_some(now);
        }
        let markets = merge(held, read, now, cx.zone)?;
        let as_of = newest(&markets).unwrap_or(now);
        Ok(Update::New(Fetched::new(markets, as_of)))
    }

    fn is_empty(&self, value: &Markets) -> bool {
        is_empty(value)
    }

    fn same(&self, old: &Markets, new: &Markets) -> bool {
        let timeless = |m: &Markets| {
            let mut m = m.clone();
            let t = Timestamp::UNIX_EPOCH;
            if let Some(r) = &mut m.usd {
                r.fetched_at = t;
            }
            if let Some(r) = &mut m.gold {
                r.fetched_at = t;
            }
            if let Some(r) = &mut m.fuel {
                r.fetched_at = t;
            }
            m
        };
        timeless(old) == timeless(new)
    }
}

fn answer<T>(r: &Result<T, FetchError>, say: impl Fn(&T) -> String) -> Result<String, FetchError> {
    r.as_ref().map(say).map_err(Clone::clone)
}

/// `at` lies `wait` or more before `now`, or ahead of the clock.
fn older(at: Timestamp, now: Timestamp, wait: Duration) -> bool {
    let age = crate::clock::seconds_between(at, now);
    !(0..wait.as_secs() as i64).contains(&age)
}

fn newest(m: &Markets) -> Option<Timestamp> {
    [
        m.usd.as_ref().map(|r| r.fetched_at),
        m.gold.as_ref().map(|r| r.fetched_at),
        m.fuel.as_ref().map(|r| r.fetched_at),
    ]
    .into_iter()
    .flatten()
    .max()
}

/// What the bank says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsdQuote {
    pub buy: u64,
    pub transfer: u64,
    pub sell: u64,
    pub quoted_at: Timestamp,
}

/// What PNJ says of the SJC bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldQuote {
    pub buy: u64,
    pub sell: u64,
    pub product: Option<String>,
}

/// What the petrol table says, region 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuelQuote {
    pub ron95v: u64,
    pub ron95: Option<u64>,
    pub e5ron92: Option<u64>,
}

/// The answers of one fetch; `fuel: None` when its page was not due.
pub struct Read {
    pub usd: Result<UsdQuote, FetchError>,
    pub gold: Result<GoldQuote, FetchError>,
    pub fuel: Option<Result<FuelQuote, FetchError>>,
}

/// The new value: each good answer makes a row dated `now`, each failed one
/// keeps the held row. No good answer at all is the first error. A row dated
/// ahead of `now` (read while the clock was wrong) counts as read now.
pub fn merge(
    held: Option<&Markets>,
    read: Read,
    now: Timestamp,
    zone: Zone,
) -> Result<Markets, FetchError> {
    let today = zone.date(now);
    if let (Err(e), Err(_)) = (&read.usd, &read.gold)
        && !matches!(read.fuel, Some(Ok(_)))
    {
        return Err(e.clone());
    }
    let (usd, gold) = (read.usd.ok(), read.gold.ok());
    let fuel = read.fuel.and_then(Result::ok);

    let mut open = opening(held, today, zone);
    if let Some(q) = &usd {
        open.usd.get_or_insert(q.sell);
    }
    if let Some(q) = &gold {
        open.gold.get_or_insert(q.sell);
    }
    let mut history = held.map(|h| h.history.clone()).unwrap_or_default();
    // Days after today stay: this clock or the one that wrote them was wrong,
    // and a clock some days behind must not cost the real days. The chart
    // leaves them out.
    let at = match history.binary_search_by_key(&today, |d| d.date) {
        Ok(i) => i,
        Err(i) => {
            history.insert(
                i,
                DayPrices {
                    date: today,
                    usd: None,
                    gold: None,
                    fuel: None,
                },
            );
            i
        }
    };
    if let Some(d) = history.get_mut(at) {
        d.usd = usd.as_ref().map(|q| q.sell).or(d.usd);
        d.gold = gold.as_ref().map(|q| q.sell).or(d.gold);
        d.fuel = fuel.as_ref().map(|q| q.ron95v).or(d.fuel);
    }
    let extra = history.len().saturating_sub(HISTORY_DAYS);
    history.drain(..extra);

    let day_open = ChangeFrom::DayOpen;
    let usd = match usd {
        Some(q) => Some(Usd {
            buy: q.buy,
            transfer: q.transfer,
            sell: q.sell,
            change: open.usd.map(|v| delta(q.sell, v)),
            change_from: open.usd.map(|_| day_open),
            quoted_at: q.quoted_at,
            fetched_at: now,
        }),
        None => held.and_then(|h| h.usd.clone()).map(|mut r| {
            // Yesterday's change says nothing about today.
            if zone.date(r.fetched_at) != today {
                (r.change, r.change_from) = (None, None);
            }
            r.fetched_at = r.fetched_at.min(now);
            r
        }),
    };
    let gold = match gold {
        Some(q) => Some(Gold {
            buy: q.buy,
            sell: q.sell,
            change: open.gold.map(|v| delta(q.sell, v)),
            change_from: open.gold.map(|_| day_open),
            per: Per::Luong,
            product: q.product,
            fetched_at: now,
        }),
        None => held.and_then(|h| h.gold.clone()).map(|mut r| {
            if zone.date(r.fetched_at) != today {
                (r.change, r.change_from) = (None, None);
            }
            r.fetched_at = r.fetched_at.min(now);
            r
        }),
    };
    let old = held.and_then(|h| h.fuel.as_ref());
    let fuel = match fuel {
        Some(q) => Some(petrol(old, &q, now, today)),
        None => old.cloned().map(|mut r| {
            r.fetched_at = r.fetched_at.min(now);
            r
        }),
    };
    Ok(Markets {
        usd,
        gold,
        fuel,
        day_open: Some(open),
        history,
    })
}

/// The first prices of `today` so far. A copy kept by a version before
/// 1.4.0 has none: they follow from its rows of today.
fn opening(held: Option<&Markets>, today: Date, zone: Zone) -> DayOpen {
    let none = DayOpen {
        date: today,
        usd: None,
        gold: None,
    };
    let Some(h) = held else { return none };
    if let Some(open) = &h.day_open {
        return if open.date == today {
            open.clone()
        } else {
            none
        };
    }
    let first = |sell: u64, change: Option<i64>, at: Timestamp| {
        (zone.date(at) == today)
            .then(|| sell.checked_add_signed(change?.saturating_neg()))
            .flatten()
    };
    DayOpen {
        date: today,
        usd: h
            .usd
            .as_ref()
            .and_then(|r| first(r.sell, r.change, r.fetched_at)),
        gold: h
            .gold
            .as_ref()
            .and_then(|r| first(r.sell, r.change, r.fetched_at)),
    }
}

/// The petrol row: a new price counts against the held one and dates the
/// adjustment; the same price keeps the last adjustment.
fn petrol(old: Option<&Fuel>, q: &FuelQuote, now: Timestamp, today: Date) -> Fuel {
    let (change, changed_on, changed_at) = match old {
        Some(o) if o.price != q.ron95v => (Some(delta(q.ron95v, o.price)), Some(today), Some(now)),
        Some(o) => (o.change, o.changed_on, o.changed_at),
        None => (None, None, None),
    };
    Fuel {
        price: q.ron95v,
        change,
        changed_on,
        changed_at,
        ron95: q.ron95,
        e5ron92: q.e5ron92,
        per: Per::Litre,
        fetched_at: now,
    }
}

/// Vietcombank's rate XML: the `USD` row and the time of the quote.
pub fn decode_usd(body: &[u8], now: Timestamp) -> Result<UsdQuote, FetchError> {
    let root = xml::parse(body)?;
    let quoted = root
        .find("DateTime")
        .map(|e| e.text())
        .ok_or_else(|| bad("Vietcombank: `DateTime` is missing"))?;
    let quoted = DateTime::strptime("%m/%d/%Y %I:%M:%S %p", quoted.trim())
        .ok()
        .and_then(|t| Offset::from_seconds(LOCAL).ok()?.to_timestamp(t).ok())
        .ok_or_else(|| bad("Vietcombank: `DateTime` is not a time"))?;
    let lead = quoted.as_second().saturating_sub(now.as_second());
    if !(-QUOTE_BEHIND..=QUOTE_AHEAD).contains(&lead) {
        return Err(bad("Vietcombank: the quote is far from the read"));
    }
    let row = root
        .descendants("Exrate")
        .into_iter()
        .find(|e| e.attribute("CurrencyCode") == Some("USD"))
        .ok_or_else(|| bad("Vietcombank: no USD row"))?;
    let amount = |name: &str| {
        let text = row.attribute(name).unwrap_or_default().replace(',', "");
        let v: f64 = text
            .trim()
            .parse()
            .map_err(|_| bad(format!("Vietcombank: `{name}` is not a number")))?;
        dong(name, v, USD)
    };
    let (buy, transfer, sell) = (amount("Buy")?, amount("Transfer")?, amount("Sell")?);
    if !(buy <= transfer && transfer <= sell) {
        return Err(bad("Vietcombank: the rates are not in order"));
    }
    Ok(UsdQuote {
        buy,
        transfer,
        sell,
        quoted_at: quoted,
    })
}

/// PNJ's price list: the `SJC` row, thousand đồng per chỉ.
pub fn decode_gold(body: &[u8]) -> Result<GoldQuote, FetchError> {
    #[derive(Deserialize)]
    struct List {
        data: Vec<Value>,
    }
    let list: List = serde_json::from_slice(body)
        .map_err(|e| FetchError::new(ErrorKind::Parse, format!("PNJ: {e}")))?;
    let row = list
        .data
        .iter()
        .find(|r| r.get("masp").and_then(Value::as_str) == Some("SJC"))
        .ok_or_else(|| bad("PNJ: no SJC row"))?;
    let price = |name: &str| {
        let v = row.get(name);
        let v = v
            .and_then(Value::as_f64)
            .or_else(|| v?.as_str()?.trim().parse().ok())
            .ok_or_else(|| bad(format!("PNJ: `{name}` is not a number")))?;
        // Thousand đồng per chỉ, ten chỉ in a lượng.
        dong(name, v * 10_000.0, GOLD)
    };
    let (buy, sell) = (price("giamua")?, price("giaban")?);
    if buy > sell {
        return Err(bad("PNJ: `giamua` is above `giaban`"));
    }
    Ok(GoldQuote {
        buy,
        sell,
        product: row
            .get("tensp")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|p| !p.is_empty() && p.chars().count() <= 80)
            .map(str::to_owned),
    })
}

/// The petrol page: the first table with a `Giá vùng 1` column. E10 RON
/// 95-V must be there; the other two are extra.
pub fn decode_fuel(body: &[u8]) -> Result<FuelQuote, FetchError> {
    let page = String::from_utf8_lossy(body);
    for table in blocks(&page, &["table"]) {
        let mut rows = blocks(table, &["tr"]).into_iter().map(cells);
        let Some(column) = rows
            .next()
            .and_then(|head| head.iter().position(|c| c == ZONE_1))
        else {
            continue;
        };
        let (mut v, mut iii, mut e5) = (None, None, None);
        for row in rows {
            let (Some(name), Some(price)) = (row.first(), row.get(column)) else {
                continue;
            };
            let slot = match product(name) {
                Some(Product::Ron95V) => &mut v,
                Some(Product::Ron95III) => &mut iii,
                Some(Product::E5Ron92) => &mut e5,
                None => continue,
            };
            slot.get_or_insert_with(|| petrol_price(price));
        }
        return Ok(FuelQuote {
            ron95v: v.ok_or_else(|| bad("petrol: no E10 RON 95-V row"))??,
            ron95: iii.and_then(Result::ok),
            e5ron92: e5.and_then(Result::ok),
        });
    }
    Err(bad("petrol: no table with a region 1 column"))
}

fn petrol_price(cell: &str) -> Result<u64, FetchError> {
    let digits = cell.replace([',', '.'], "");
    digits
        .parse::<u64>()
        .ok()
        .filter(|v| (PETROL.0..=PETROL.1).contains(v))
        .ok_or_else(|| bad("petrol: a price is not a number in range"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Product {
    Ron95V,
    Ron95III,
    E5Ron92,
}

/// `Xăng E10 RON 95-V`, `E10 RON 95 Mức 5` and the like, any case, any
/// spacing.
fn product(name: &str) -> Option<Product> {
    let name = name.to_lowercase();
    // `rest` after each token, spaces allowed before it.
    fn eat<'a>(s: &'a str, tokens: &[&str]) -> Option<&'a str> {
        tokens
            .iter()
            .try_fold(s, |s, t| s.trim_start().strip_prefix(t))
    }
    let ends = |s: &str| !s.chars().next().is_some_and(is_word);
    let kinds: [(&[&str], Product); 5] = [
        (&["e10", "ron", "95", "mức", "5"], Product::Ron95V),
        (&["e10", "ron", "95", "-", "v"], Product::Ron95V),
        (&["e10", "ron", "95", "mức", "3"], Product::Ron95III),
        (&["e10", "ron", "95", "-", "iii"], Product::Ron95III),
        (&["e5", "ron", "92"], Product::E5Ron92),
    ];
    name.char_indices().find_map(|(i, _)| {
        let from = name.get(i..)?;
        kinds
            .iter()
            .find(|(tokens, _)| eat(from, tokens).is_some_and(ends))
            .map(|(_, p)| *p)
    })
}

/// The insides of every `<tag …>…</tag>` for one of `tags`, in order; a
/// block ends at the first closing tag (the page nests none).
fn blocks<'a>(html: &'a str, tags: &[&str]) -> Vec<&'a str> {
    // Same byte positions as `html`.
    let lower = html.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut at = 0usize;
    // Where a tag of the set starts and where its name ends: one walk over
    // the marks, whatever the set, so that a hostile page costs one pass.
    let next = |mut from: usize, lead: &str| loop {
        let at = from.saturating_add(lower.get(from..)?.find(lead)?);
        from = at.saturating_add(lead.len());
        let rest = lower.get(from..)?;
        let name = tags.iter().find(|t| {
            rest.strip_prefix(**t)
                .is_some_and(|r| !r.chars().next().is_some_and(is_word))
        });
        if let Some(t) = name {
            return Some((at, from.saturating_add(t.len())));
        }
    };
    while let Some((_, name_end)) = next(at, "<") {
        let Some(gt) = lower.get(name_end..).and_then(|r| r.find('>')) else {
            break;
        };
        let start = name_end.saturating_add(gt).saturating_add(1);
        let Some((end, close)) = next(start, "</") else {
            break;
        };
        out.extend(html.get(start..end));
        at = close;
    }
    out
}

/// The cells of a table row as plain text.
fn cells(row: &str) -> Vec<String> {
    blocks(row, &["td", "th"])
        .into_iter()
        .map(|cell| {
            let mut text = String::with_capacity(cell.len());
            let mut tag = false;
            for c in cell.chars() {
                match c {
                    '<' => tag = true,
                    '>' if tag => tag = false,
                    _ if !tag => text.push(c),
                    _ => {}
                }
            }
            unescape_html(&text)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

fn delta(now: u64, before: u64) -> i64 {
    (now as i64).saturating_sub(before as i64)
}

fn bad(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

/// Whole đồng inside `range`.
fn dong(name: &str, v: f64, (lo, hi): (u64, u64)) -> Result<u64, FetchError> {
    let v = v.round_ties_even();
    if (lo as f64..=hi as f64).contains(&v) {
        Ok(v as u64)
    } else {
        Err(bad(format!("`{name}` {v} is outside {lo}..{hi}")))
    }
}
