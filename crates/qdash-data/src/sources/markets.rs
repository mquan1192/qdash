//! `markets`: `https://feeds.qhome.cloud/qhome-vn-markets.js` (contract B8,
//! B8a), feed only. Task R1-06 builds the adapter (R1-PAYLOADS § 5).
//!
//! One file, three rows, each with its own time (`fetchedAt`) and limits:
//! USD and gold [`USD_GOLD`], petrol [`FUEL`]. A bad row keeps its previous
//! value and does not touch the others; a row may be `null`. The file's
//! `generatedAt` is never a row's `as_of`; the slot's `as_of` is the newest
//! row's `fetchedAt`, and the slot policy (8 d / 30 d) is the loosest pair.

use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::{NotBuilt, Setup};
use crate::hub::Limits;
use crate::source::Source;

/// The config id.
pub const ID: &str = "markets";
/// `true` once R1-06 lands the adapter.
pub const BUILT: bool = false;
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

/// The adapter for `setup` (stub until R1-06).
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Markets> + use<> {
    NotBuilt::new(ID, setup.policy.clone(), is_empty)
}

/// No row at all.
pub fn is_empty(v: &Markets) -> bool {
    v.usd.is_none() && v.gold.is_none() && v.fuel.is_none()
}
