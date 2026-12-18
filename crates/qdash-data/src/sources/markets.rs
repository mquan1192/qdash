//! `markets`: `https://feeds.qhome.cloud/qhome-vn-markets.js` (contract B8,
//! B8a), feed only. Task R1-06 builds the adapter (R1-PAYLOADS § 5).
//!
//! One file, three rows, each with its own time (`fetchedAt`) and limits:
//! USD and gold [`USD_GOLD`], petrol [`FUEL`]. Each row is validated alone.
//! A row that is `null`, missing or invalid keeps the value the adapter
//! accepted before (and a row older than the held one never replaces it);
//! the other rows are not touched. The file's `generatedAt` is checked and
//! otherwise ignored: it is never a row's `as_of`. The slot's `as_of` is the
//! newest row's `fetchedAt`, and the slot policy (8 d / 30 d) is the loosest
//! pair; the row envelopes apply their own limits through
//! `Snapshot::part`. A file with no valid row at all is a failed read (the held
//! rows stay; `empty` until a first good read).
//!
//! The previous rows live in the adapter's memory, so a restart that meets a
//! bad row before a good one starts that row empty again.

use std::sync::Mutex;
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::Setup;
use crate::http::{ErrorKind, FetchError};
use crate::hub::Limits;
use crate::source::{
    FEED_WINDOW, FetchCx, Policy, Source, Update, cache_bust, check_as_of, parse_feed_file,
    parse_time,
};

/// The config id.
pub const ID: &str = "markets";
/// `true`: the adapter is built (R1-06).
pub const BUILT: bool = true;
/// The feed file's global name.
pub const GLOBAL: &str = "__QHOME_VN_MARKETS__";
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

/// The three rows as held; stored. `None`: the row never had a valid value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Markets {
    pub usd: Option<Usd>,
    pub gold: Option<Gold>,
    pub fuel: Option<Fuel>,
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

/// The feed's local offset (UTC+7, no daylight saving).
const LOCAL: i32 = 7 * 3600;
/// A bank quote may be this much older than the row's `fetchedAt` (weekend),
/// or lead it by [`crate::source::MAX_FUTURE`].
const QUOTE_BEHIND: i64 = 7 * 86_400;
const QUOTE_AHEAD: i64 = 5 * 60;
const USD: (u64, u64) = (10_000, 100_000);
const GOLD: (u64, u64) = (10_000_000, 1_000_000_000);
const PETROL: (u64, u64) = (10_000, 60_000);

/// The adapter for `setup`: the feed file, read every refresh, rows kept
/// one by one.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Markets> + use<> {
    MarketsFeed {
        url: setup.url.clone(),
        policy: setup.policy.clone(),
        held: Mutex::new(None),
    }
}

/// No row at all.
pub fn is_empty(v: &Markets) -> bool {
    v.usd.is_none() && v.gold.is_none() && v.fuel.is_none()
}

struct MarketsFeed {
    url: String,
    policy: Policy,
    /// The rows accepted so far, to fall back on.
    held: Mutex<Option<Markets>>,
}

impl Source for MarketsFeed {
    type Value = Markets;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx) -> Result<Update<Markets>, FetchError> {
        let now = cx.now();
        let url = cache_bust(&self.url, now, FEED_WINDOW);
        let resp = cx.http.get(&url).await?;
        if resp.status != 200 {
            return Err(FetchError::new(
                ErrorKind::Http,
                format!("status {}", resp.status),
            ));
        }
        let json = parse_feed_file(&resp.body, GLOBAL)?;
        let rows = read(&json, now)?;
        if rows.usd.is_none() && rows.gold.is_none() && rows.fuel.is_none() {
            return Err(bad("no row of the file is valid"));
        }
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        let merged = merge(held.as_ref(), rows);
        let Some(as_of) = newest(&merged) else {
            return Err(bad("no row of the file is valid"));
        };
        *held = Some(merged.clone());
        Ok(Update::New(crate::source::Fetched::new(merged, as_of)))
    }

    fn is_empty(&self, value: &Markets) -> bool {
        is_empty(value)
    }
}

/// Checks the JSON of the feed file at `now`, with no earlier rows to fall
/// back on: a row that is `null`, missing or invalid is `None`. The file
/// itself must be an object with a valid `generatedAt` (not more than five
/// minutes ahead, never used as a row's time); none valid row at all is an
/// `invalid` read. `as_of` is the newest row's `fetchedAt`.
pub fn decode(json: Value, now: Timestamp) -> Result<crate::source::Fetched<Markets>, FetchError> {
    let rows = read(&json, now)?;
    let markets = merge(None, rows);
    match newest(&markets) {
        Some(as_of) => Ok(crate::source::Fetched::new(markets, as_of)),
        None => Err(bad("no row of the file is valid")),
    }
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

/// The rows of one read; `None`: absent, null or invalid.
struct Rows {
    usd: Option<Usd>,
    gold: Option<Gold>,
    fuel: Option<Fuel>,
}

/// Each row falls back alone: the new one wins unless it is older than the
/// held one.
fn merge(prev: Option<&Markets>, new: Rows) -> Markets {
    fn pick<T: Clone>(old: Option<&T>, new: Option<T>, at: impl Fn(&T) -> Timestamp) -> Option<T> {
        match (old, new) {
            (Some(o), Some(n)) if at(&n) < at(o) => Some(o.clone()),
            (_, Some(n)) => Some(n),
            (o, None) => o.cloned(),
        }
    }
    Markets {
        usd: pick(prev.and_then(|p| p.usd.as_ref()), new.usd, |r| r.fetched_at),
        gold: pick(prev.and_then(|p| p.gold.as_ref()), new.gold, |r| {
            r.fetched_at
        }),
        fuel: pick(prev.and_then(|p| p.fuel.as_ref()), new.fuel, |r| {
            r.fetched_at
        }),
    }
}

fn read(json: &Value, now: Timestamp) -> Result<Rows, FetchError> {
    let root = json
        .as_object()
        .ok_or_else(|| bad("the file is not an object"))?;
    // Checked, never kept: it is fresh even when every row is old.
    check_as_of(time(root, "generatedAt")?, now)?;
    let today = local_date(now);
    let day_open = root.get("dayOpen").and_then(Value::as_object);
    let usd = row("usd", root, |o| usd(o, day_open, today, now));
    let gold = row("gold", root, |o| gold(o, day_open, today, now));
    let fuel = row("fuel", root, |o| fuel(o, root, today, now));
    Ok(Rows { usd, gold, fuel })
}

/// One row: `null` or missing is `None` quietly, invalid is `None` with a
/// log line.
fn row<T>(
    key: &str,
    root: &Map<String, Value>,
    read: impl FnOnce(&Map<String, Value>) -> Result<T, FetchError>,
) -> Option<T> {
    match root.get(key)? {
        Value::Null => None,
        Value::Object(o) => match read(o) {
            Ok(v) => Some(v),
            Err(e) => {
                log::warn!("markets: row `{key}` rejected: {}", e.detail());
                None
            }
        },
        _ => {
            log::warn!("markets: row `{key}` rejected: not an object");
            None
        }
    }
}

fn usd(
    o: &Map<String, Value>,
    day_open: Option<&Map<String, Value>>,
    today: Date,
    now: Timestamp,
) -> Result<Usd, FetchError> {
    let fetched = time(o, "fetchedAt")?;
    check_as_of(fetched, now)?;
    let quoted = time(o, "quotedAt")?;
    let lead = quoted.as_second().saturating_sub(fetched.as_second());
    if !(-QUOTE_BEHIND..=QUOTE_AHEAD).contains(&lead) {
        return Err(bad("`quotedAt` is far from `fetchedAt`"));
    }
    let (buy, transfer, sell) = (
        int(o, "buy", USD)?,
        int(o, "transfer", USD)?,
        int(o, "sell", USD)?,
    );
    if !(buy <= transfer && transfer <= sell) {
        return Err(bad("`buy`, `transfer`, `sell` are not in order"));
    }
    let open = day_open_of(day_open, "usdSell", USD, today);
    Ok(Usd {
        buy,
        transfer,
        sell,
        change: open.map(|v| delta(sell, v)),
        change_from: open.map(|_| ChangeFrom::DayOpen),
        quoted_at: quoted,
        fetched_at: fetched,
    })
}

fn gold(
    o: &Map<String, Value>,
    day_open: Option<&Map<String, Value>>,
    today: Date,
    now: Timestamp,
) -> Result<Gold, FetchError> {
    let fetched = time(o, "fetchedAt")?;
    check_as_of(fetched, now)?;
    let (buy, sell) = (int(o, "buy", GOLD)?, int(o, "sell", GOLD)?);
    if buy > sell {
        return Err(bad("`buy` is above `sell`"));
    }
    let open = day_open_of(day_open, "goldSell", GOLD, today);
    Ok(Gold {
        buy,
        sell,
        change: open.map(|v| delta(sell, v)),
        change_from: open.map(|_| ChangeFrom::DayOpen),
        per: Per::Luong,
        product: o
            .get("product")
            .and_then(Value::as_str)
            .filter(|p| !p.is_empty() && p.chars().count() <= 80)
            .map(str::to_owned),
        fetched_at: fetched,
    })
}

fn fuel(
    o: &Map<String, Value>,
    root: &Map<String, Value>,
    today: Date,
    now: Timestamp,
) -> Result<Fuel, FetchError> {
    let fetched = time(o, "fetchedAt")?;
    check_as_of(fetched, now)?;
    if o.get("zone").and_then(Value::as_i64) != Some(1) {
        return Err(bad("`zone` is not 1"));
    }
    let price = int(o, "ron95v", PETROL)?;
    for key in ["ron95", "e5ron92"] {
        if o.get(key).is_some_and(|v| !v.is_null()) {
            int(o, key, PETROL)?;
        }
    }
    // The previous adjustment; unusable means no change is shown.
    let previous = root
        .get("fuelPrevious")
        .and_then(Value::as_object)
        .and_then(|p| {
            let before = int(p, "ron95v", PETROL).ok()?;
            let on: Date = p.get("changedOn")?.as_str()?.parse().ok()?;
            (on <= today).then_some((before, on))
        });
    Ok(Fuel {
        price,
        change: previous.map(|(before, _)| delta(price, before)),
        changed_on: previous.map(|(_, on)| on),
        per: Per::Litre,
        fetched_at: fetched,
    })
}

/// The day's opening value of `key`, when `dayOpen` is today's and the value
/// is inside the row's range.
fn day_open_of(
    day_open: Option<&Map<String, Value>>,
    key: &str,
    range: (u64, u64),
    today: Date,
) -> Option<u64> {
    let o = day_open?;
    let date: Date = o.get("date")?.as_str()?.parse().ok()?;
    if date != today {
        return None;
    }
    int(o, key, range).ok()
}

fn delta(now: u64, before: u64) -> i64 {
    (now as i64).saturating_sub(before as i64)
}

fn bad(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

fn text<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a str, FetchError> {
    o.get(key)
        .ok_or_else(|| bad(format!("`{key}` is missing")))?
        .as_str()
        .ok_or_else(|| bad(format!("`{key}` is not a string")))
}

fn time(o: &Map<String, Value>, key: &str) -> Result<Timestamp, FetchError> {
    parse_time(key, text(o, key)?)
}

/// A whole number of đồng (never a string or a fraction) inside `range`.
fn int(o: &Map<String, Value>, key: &str, (lo, hi): (u64, u64)) -> Result<u64, FetchError> {
    let v = o
        .get(key)
        .ok_or_else(|| bad(format!("`{key}` is missing")))?
        .as_u64()
        .ok_or_else(|| bad(format!("`{key}` is not a whole number")))?;
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else {
        Err(bad(format!("`{key}` {v} is outside {lo}..{hi}")))
    }
}

/// Through the offset, never `t` plus seven hours (R1-21 M1 (d)).
fn local_date(t: Timestamp) -> Date {
    Offset::from_seconds(LOCAL)
        .unwrap_or(Offset::UTC)
        .to_datetime(t)
        .date()
}
