//! `dudinh`: the latest video of the Đu đỉnh channel (contract B7). Two
//! modes return the same value (R1-PAYLOADS § 6): `native` reads the public
//! YouTube Atom feed `https://www.youtube.com/feeds/videos.xml?channel_id=…`
//! (a small hand-written reader in this module: no DTD, no entities beyond
//! the five predefined ones, no dependency); `feed` reads
//! `https://feeds.qhome.cloud/qhome-du-dinh.js`. Task R1-07 builds both.
//!
//! `as_of` is the last good read (the payload's only time is the video's).
//! Stale after 90 min without a good read; never expires; an empty or 404
//! feed keeps the last video.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::{NotBuilt, Setup};
use crate::source::Source;

/// The config id.
pub const ID: &str = "dudinh";
/// `true` once R1-07 lands the adapters.
pub const BUILT: bool = false;
/// The feed file's global name.
pub const GLOBAL: &str = "__QHOME_DU_DINH__";
/// Upper bounds of the age classes, hours (RQ-03; the feed's own values are
/// ignored).
pub const AGE_HOURS: [u32; 4] = [12, 24, 48, 72];

/// The latest video; stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuDinh {
    /// `[A-Za-z0-9_-]{11}`; `None` when the feed links the channel page
    /// (valid, no pulse).
    pub video_id: Option<String>,
    pub title: String,
    /// `https://www.youtube.com/…` only.
    pub url: String,
    pub published_at: Timestamp,
}

/// The `dudinh` envelope value of `/api/markets`: the video and its age
/// class at read time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Latest<'a> {
    #[serde(flatten)]
    pub video: &'a DuDinh,
    pub age_class: AgeClass,
}

/// How old the video is: ≤ 12 h, ≤ 24 h, ≤ 48 h, ≤ 72 h, older.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AgeClass {
    H12,
    H24,
    H48,
    H72,
    Older,
}

/// The age class of a video published at `published_at`, at `now`.
pub fn age_class(published_at: Timestamp, now: Timestamp) -> AgeClass {
    let hours = crate::clock::seconds_between(published_at, now).max(0) / 3600;
    match AGE_HOURS.iter().position(|&h| hours < i64::from(h)) {
        Some(0) => AgeClass::H12,
        Some(1) => AgeClass::H24,
        Some(2) => AgeClass::H48,
        Some(_) => AgeClass::H72,
        None => AgeClass::Older,
    }
}

/// The channel id of a native-mode URL (`…?channel_id=<id>`), which the
/// feed's `yt:channelId` must equal.
pub fn channel_id(url: &str) -> Option<&str> {
    let query = url.split_once('?')?.1;
    let query = query.split('#').next().unwrap_or(query);
    query
        .split('&')
        .find_map(|kv| kv.strip_prefix("channel_id="))
        .filter(|id| !id.is_empty())
}

/// The adapter for `setup` and its mode (stub until R1-07).
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = DuDinh> + use<> {
    NotBuilt::new(ID, setup.policy.clone(), is_empty)
}

/// The last video is always shown once held.
pub fn is_empty(_: &DuDinh) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_classes_and_channel_id() {
        let now: Timestamp = "2026-12-17T03:12:00Z".parse().unwrap();
        let at = |h: i64| now - jiff::SignedDuration::from_hours(h);
        assert_eq!(age_class(at(1), now), AgeClass::H12);
        assert_eq!(age_class(at(12), now), AgeClass::H24);
        assert_eq!(age_class(at(47), now), AgeClass::H48);
        assert_eq!(age_class(at(71), now), AgeClass::H72);
        assert_eq!(age_class(at(72), now), AgeClass::Older);
        assert_eq!(
            channel_id(
                "https://www.youtube.com/feeds/videos.xml?channel_id=UCKDEaSuvVRCaQ6VzwMoQuLQ"
            ),
            Some("UCKDEaSuvVRCaQ6VzwMoQuLQ")
        );
        assert_eq!(
            channel_id("https://feeds.qhome.cloud/qhome-du-dinh.js"),
            None
        );
    }
}
