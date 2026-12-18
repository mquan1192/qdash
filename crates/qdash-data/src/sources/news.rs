//! `news`: `https://feeds.qhome.cloud/qhome-news-index.js` (contract D1,
//! D2), feed only. Task R1-08 builds the adapter (R1-PAYLOADS § 7).
//!
//! Two lists from one file, both aged from `updatedAt` (stale 90 min,
//! expired 24 h). Items with a non-`http(s)` link, an empty title or an
//! unknown category are dropped (an unknown category is logged once);
//! fewer than [`MIN_PER_LIST`] valid items in a list is a failed update;
//! more than [`PER_LIST`] are cut. Titles stay text: templates escape them.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::{NotBuilt, Setup};
use crate::source::Source;

/// The config id.
pub const ID: &str = "news";
/// `true` once R1-08 lands the adapter.
pub const BUILT: bool = false;
/// The feed file's global name.
pub const GLOBAL: &str = "__QHOME_NEWS_INDEX__";
/// Items kept per list.
pub const PER_LIST: usize = 15;
/// Fewer valid items than this in a list rejects the update.
pub const MIN_PER_LIST: usize = 3;

/// Both lists; stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct News {
    /// `Trong nước`.
    pub domestic: Vec<Item>,
    /// `Thế giới`.
    pub world: Vec<Item>,
}

/// The `domestic` and `world` envelope values of `/api/news`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct List<'a> {
    pub items: &'a [Item],
}

/// One headline. Vietnamese in both languages (`lang="vi"` on `/en/`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub title: String,
    /// Absolute `http` or `https` URL with a host.
    pub url: String,
    /// Publisher shown before the headline (`VnExpress`, `CafeF`).
    pub source: String,
    /// `None` when the feed had `""`.
    pub published_at: Option<Timestamp>,
}

/// The adapter for `setup` (stub until R1-08).
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = News> + use<> {
    NotBuilt::new(ID, setup.policy.clone(), is_empty)
}

/// Both lists empty (only ever held from an old copy).
pub fn is_empty(v: &News) -> bool {
    v.domestic.is_empty() && v.world.is_empty()
}
