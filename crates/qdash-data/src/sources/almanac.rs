//! `almanac`: QMystic `GET …/khk/api/lich-ngay` (contract B1, B1b), native
//! only. Task R1-03 builds the adapter (R1-PAYLOADS § 2): ETag revalidation,
//! expiry at the next local midnight, a daily cross-check with `qplat-astro`
//! (QMystic wins; a mismatch is logged), stable keys for the closed sets.
//!
//! Accepted only with `ok`, schema [`SCHEMA`] and today's date; a partial
//! answer (`hop` and `ky` null with a `YIJI_UNAVAILABLE` warning) is valid
//! and retried on the short steps. The solar term is not in `lich-ngay`: it
//! comes from `qplat-astro` (`/api/today` `lunar.solar_term`).
//!
//! Keys are the unaccented Vietnamese reading in kebab case, looked up by
//! the Han string (`tru`, `bao-quang`, `hai-trung-kim`, `dong-bac`,
//! `at-suu`); the page words come from Fluent (`calendar.ftl`).

use std::fmt;
use std::sync::{Mutex, MutexGuard};

use jiff::Timestamp;
use jiff::civil::Date;
use qplat_astro::terms::{SolarTerm, solar_term_date, solar_term_of};
use qplat_astro::{
    SolarDate, StemBranch, day_stem_branch, lunar_from_solar, month_stem_branch, year_stem_branch,
};
use serde::{Deserialize, Serialize};

use super::{LogOnce, Setup};
use crate::clock::{SharedClock, Zone};
use crate::http::{ErrorKind, FetchError, Request};
use crate::source::{FetchCx, Fetched, Policy, Source, Update};

/// The config id.
pub const ID: &str = "almanac";
/// `true`: the adapter is built (R1-03).
pub const BUILT: bool = true;
/// The only `schema` value accepted.
pub const SCHEMA: &str = "KHK_LICH_NGAY_V1";

/// Today's almanac; stored, and the `almanac` envelope value of `/api/today`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Almanac {
    /// The day the answer is for (must be today at the configured offset).
    pub date: Date,
    /// QMystic's lunar date (cross-checked with `qplat-astro`).
    pub lunar: Lunar,
    pub can_chi: CanChi,
    pub quality: Quality,
    /// The day's god (`than`), key: `bao-quang`, `thien-hinh`, …
    pub god: String,
    /// Trực of the day; `null` is allowed by QMystic (never seen).
    pub truc: Option<Truc>,
    /// Nạp âm key (`hai-trung-kim`, …).
    pub nap_am: String,
    /// Ngũ hành of the day (the nạp âm's element).
    pub element: Element,
    /// Hợp: `None` in a partial answer (`YIJI_UNAVAILABLE`).
    pub good_for: Option<Vec<Activity>>,
    /// Kỵ: `None` in a partial answer.
    pub avoid: Option<Vec<Activity>>,
    pub directions: Directions,
    /// Tam Nương, Nguyệt Kỵ.
    pub folk: Vec<Folk>,
    /// The printed-almanac reading on a day a solar term begins.
    pub alt: Option<Alt>,
    pub tomorrow: Tomorrow,
    /// QMystic's source note, Vietnamese only (`lang="vi"` on `/en/`).
    pub note: String,
}

impl Almanac {
    /// Hợp and Kỵ are missing (partial answer).
    pub fn is_partial(&self) -> bool {
        self.good_for.is_none() || self.avoid.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lunar {
    pub day: u8,
    pub month: u8,
    pub leap: bool,
    /// Lunar year number (`date`'s year or the one before).
    pub year: i32,
}

/// Can chi keys (`at-suu`, `canh-ty`, `binh-ngo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanChi {
    pub day: String,
    pub month: String,
    pub year: String,
}

/// Hoàng đạo or hắc đạo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    HoangDao,
    HacDao,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Truc {
    /// `kien`, `tru`, `man`, … (12).
    pub key: String,
    /// QMystic's `tot`.
    pub good: bool,
}

/// Ngũ hành.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Element {
    Kim,
    Moc,
    Thuy,
    Hoa,
    Tho,
}

/// One activity of Hợp or Kỵ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    /// Key of the 26 known activities (`cung-te`, …); `None`: a phrase
    /// QMystic added later, shown in Vietnamese and logged once.
    pub key: Option<String>,
    /// QMystic's Vietnamese text.
    pub vi: String,
}

/// The three directions; keys `bac`, `dong-bac`, `dong`, … (8 trigrams).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Directions {
    /// Hỷ thần.
    pub joy: String,
    /// Tài thần.
    pub wealth: String,
    /// Phúc thần.
    pub fortune: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Folk {
    TamNuong,
    NguyetKy,
}

/// QMystic's `alt`: the reading with the new month on a solar-term day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alt {
    /// Earthly-branch key of the new month (`ty`, `suu`, …).
    pub month_branch: String,
    /// Trực key.
    pub truc: String,
    /// God key.
    pub god: String,
    pub quality: Quality,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tomorrow {
    pub date: Date,
    pub god: String,
    pub quality: Quality,
}

/// The adapter for `setup`: one `GET` of `lich-ngay`, revalidated with the
/// `ETag` of today's answer.
///
/// Schedule (on top of [`Policy::for_source`]: hourly, and 00:00:05 local):
/// while no complete answer for today is held (start, a new day, a partial
/// answer, failures), the wait after an attempt follows the short steps
/// (1, 2, 5, then 10 min, counted over the attempts in a row that did not
/// give a complete answer). The first complete answer of a day is
/// therefore confirmed once on the next step (usually a `304`), then the
/// hourly revalidation takes over.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Almanac> + use<> {
    LichNgay {
        url: setup.url("day", setup.cfg_url()),
        policy: setup.policy.clone(),
        memo: Mutex::new(Memo::default()),
    }
}

/// One line for `qdash check-sources`.
pub fn describe(v: &Almanac) -> String {
    format!(
        "{}, {}",
        v.date,
        if v.good_for.is_some() {
            "complete"
        } else {
            "partial"
        }
    )
}

/// The almanac has no list: never `empty` once held.
pub fn is_empty(_: &Almanac) -> bool {
    false
}

struct LichNgay {
    url: String,
    policy: Policy,
    memo: Mutex<Memo>,
}

/// What the adapter knows between attempts. It mirrors the value the hub
/// holds: every answer it returns as new is stored by the hub.
#[derive(Default)]
struct Memo {
    /// The job's clock and zone, from the first attempt ([`Source::policy`]
    /// has no other way to tell today's date).
    clock: Option<(SharedClock, Zone)>,
    held: Option<HeldDay>,
    /// Attempts in a row that did not end with a complete answer for today.
    streak: usize,
    /// The date of the last cross-check with `qplat-astro`.
    checked: Option<Date>,
    /// Activity phrases without a key, already logged.
    unknown: LogOnce,
}

struct HeldDay {
    date: Date,
    etag: Option<String>,
    complete: bool,
}

impl Memo {
    fn settled(&self) -> bool {
        let Some((clock, zone)) = &self.clock else {
            return false;
        };
        let today = zone.date(clock.now());
        self.held
            .as_ref()
            .is_some_and(|h| h.complete && h.date == today)
    }
}

fn lock(m: &Mutex<Memo>) -> MutexGuard<'_, Memo> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// `base` with `refresh` cut to the short step after `streak` attempts
/// without a complete answer (failures still use `base.retry`, capped by
/// that refresh, which then equals their own step).
fn short_steps(base: &Policy, streak: usize) -> Policy {
    let i = streak.min(base.retry.len().saturating_sub(1));
    let step = base.retry.get(i).copied().unwrap_or(base.refresh);
    Policy {
        refresh: step.min(base.refresh),
        ..base.clone()
    }
}

impl Source for LichNgay {
    type Value = Almanac;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        let memo = lock(&self.memo);
        if memo.settled() {
            self.policy.clone()
        } else {
            short_steps(&self.policy, memo.streak)
        }
    }

    async fn fetch(&self, cx: &FetchCx<Almanac>) -> Result<Update<Almanac>, FetchError> {
        let now = cx.now();
        let today = cx.zone.date(now);
        // Revalidate only an answer this adapter accepted for today and the
        // hub still holds; after a restart or a new day, a plain `GET`.
        let tag = {
            let mut memo = lock(&self.memo);
            memo.clock = Some((cx.clock.clone(), cx.zone));
            memo.streak = memo.streak.saturating_add(1);
            memo.held
                .as_ref()
                .filter(|h| h.date == today)
                .and_then(|h| h.etag.clone())
                .filter(|t| cx.etag() == Some(t.as_str()))
        };
        let resp = cx
            .http
            .send(Request::get(&self.url).if_none_match(tag.as_deref()))
            .await?;
        match resp.status {
            200 => {
                let almanac = decode(&resp.body, today, cx.zone)?;
                Ok(self.accept(almanac, resp.etag, now, cx.zone))
            }
            304 if tag.is_some() => {
                let mut memo = lock(&self.memo);
                if memo.settled() {
                    memo.streak = 0;
                }
                Ok(Update::NotModified)
            }
            304 => Err(FetchError::new(
                ErrorKind::Http,
                "status 304 to a request without If-None-Match",
            )),
            status => Err(FetchError::new(
                ErrorKind::Http,
                format!("status {status}{}", error_code(&resp.body)),
            )),
        }
    }

    fn is_empty(&self, value: &Almanac) -> bool {
        is_empty(value)
    }
}

impl LichNgay {
    fn accept(
        &self,
        almanac: Almanac,
        etag: Option<String>,
        now: Timestamp,
        zone: Zone,
    ) -> Update<Almanac> {
        let mut memo = lock(&self.memo);
        let complete = !almanac.is_partial();
        if !complete
            && memo
                .held
                .as_ref()
                .is_some_and(|h| h.complete && h.date == almanac.date)
        {
            // QMystic lost its copy and its activity engine failed: keep
            // the complete answer we already have.
            log::info!("source {ID}: partial answer while today's complete one is held, kept");
            memo.streak = 0;
            return Update::NotModified;
        }
        if memo.checked != Some(almanac.date) {
            memo.checked = Some(almanac.date);
            for m in cross_check(&almanac, zone.offset_seconds() / 60) {
                log::warn!("source {ID}: qplat-astro disagrees, QMystic kept: {m}");
            }
        }
        let lists = [&almanac.good_for, &almanac.avoid];
        for a in lists.into_iter().flatten().flatten() {
            if a.key.is_none()
                && let Some(vi) = memo.unknown.first(&a.vi)
            {
                log::warn!("source {ID}: activity without a key, shown in Vietnamese: {vi:?}");
            }
        }
        if complete {
            memo.streak = 0;
        } else {
            log::info!(
                "source {ID}: partial answer (YIJI_UNAVAILABLE), retried on the short steps"
            );
        }
        memo.held = Some(HeldDay {
            date: almanac.date,
            etag: etag.clone(),
            complete,
        });
        Update::New(
            Fetched::new(almanac, now)
                .expires_at(zone.next_midnight(now))
                .etag(etag),
        )
    }
}

/// ` (CODE)` of a QMystic error body, for the log.
fn error_code(body: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v.pointer("/error/code")
                .and_then(|c| c.as_str())
                .map(|c| c.chars().take(40).collect::<String>())
        })
        .map(|c| format!(" ({c})"))
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Decoding and validation (R1-PAYLOADS § 2)

#[derive(Deserialize)]
struct Raw {
    schema: String,
    date: String,
    weekday: i64,
    utc_offset: f64,
    lunar: RawLunar,
    ganzhi: RawGanzhi,
    nap_am: RawNapAm,
    truc: Option<RawTruc>,
    than: RawGod,
    quality: RawQuality,
    hop: Option<Vec<String>>,
    ky: Option<Vec<String>>,
    huong: RawHuong,
    folk: Vec<RawFolk>,
    alt: Option<RawAlt>,
    ngay_mai: RawTomorrow,
    note: String,
    #[serde(default)]
    ruleset: Option<RawRuleset>,
    #[serde(default)]
    warnings: Vec<String>,
}

#[derive(Deserialize)]
struct RawLunar {
    day: i64,
    month: i64,
    is_leap: bool,
    year: i64,
    year_ganzhi: String,
    year_vi: String,
}

#[derive(Deserialize)]
struct HanVi {
    han: String,
    vi: String,
}

#[derive(Deserialize)]
struct RawGanzhi {
    day: HanVi,
    month: HanVi,
    year: HanVi,
}

#[derive(Deserialize)]
struct RawNapAm {
    han: String,
    vi: String,
    element: String,
}

#[derive(Deserialize)]
struct RawTruc {
    han: String,
    vi: String,
    nghia: String,
    tot: bool,
}

#[derive(Deserialize)]
struct RawGod {
    han: String,
    vi: String,
    hoang_dao: bool,
}

#[derive(Deserialize)]
struct RawQuality {
    key: String,
    vi: String,
}

#[derive(Deserialize)]
struct RawHuong {
    hy_than: HanVi,
    tai_than: HanVi,
    phuc_than: HanVi,
}

#[derive(Deserialize)]
struct RawFolk {
    code: String,
    vi: String,
}

#[derive(Deserialize)]
struct RawAlt {
    month_branch: String,
    truc: HanVi,
    than: RawGod,
}

#[derive(Deserialize)]
struct RawTomorrow {
    date: String,
    than: RawGod,
    quality: RawQuality,
}

#[derive(Deserialize)]
struct RawRuleset {
    #[serde(default)]
    viec: Vec<HanVi>,
}

fn invalid(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

/// Checks and converts one `lich-ngay` body for `today` at `zone`.
///
/// Errors: `parse` (not JSON), `http` (QMystic's error body, `ok: false`),
/// `invalid` (anything outside R1-PAYLOADS § 2: schema, date, ranges,
/// unknown Han strings in the closed sets, `hop`/`ky` null without the
/// `YIJI_UNAVAILABLE` warning). An unknown activity phrase is not an error:
/// its [`Activity::key`] is `None`.
pub fn decode(body: &[u8], today: Date, zone: Zone) -> Result<Almanac, FetchError> {
    let json: serde_json::Value = serde_json::from_slice(body)
        .map_err(|e| FetchError::new(ErrorKind::Parse, format!("JSON: {e}")))?;
    match json.get("ok") {
        Some(serde_json::Value::Bool(true)) => {}
        Some(serde_json::Value::Bool(false)) => {
            return Err(FetchError::new(
                ErrorKind::Http,
                format!("error answer{}", error_code(body)),
            ));
        }
        _ => return Err(invalid("`ok` is not true")),
    }
    let raw: Raw = serde_json::from_value(json).map_err(|e| invalid(format!("shape: {e}")))?;
    raw.check(today, zone)
}

fn text<'a>(field: &str, s: &'a str, max: usize) -> Result<&'a str, FetchError> {
    let n = s.chars().count();
    if s.trim().is_empty() || n > max {
        return Err(invalid(format!("`{field}`: empty or longer than {max}")));
    }
    Ok(s)
}

fn date_field(field: &str, s: &str) -> Result<Date, FetchError> {
    if s.len() != 10 {
        return Err(invalid(format!("`{field}` is not YYYY-MM-DD")));
    }
    s.parse::<Date>()
        .map_err(|e| invalid(format!("`{field}`: {e}")))
}

fn god(field: &str, raw: &RawGod) -> Result<(&'static str, Quality), FetchError> {
    text(field, &raw.vi, 32)?;
    let (_, key, hoang_dao) = GODS
        .iter()
        .find(|(han, _, _)| *han == raw.han)
        .ok_or_else(|| invalid(format!("`{field}.han` {:?} is not a known god", raw.han)))?;
    if *hoang_dao != raw.hoang_dao {
        return Err(invalid(format!(
            "`{field}.hoang_dao` disagrees with the god"
        )));
    }
    Ok((key, quality_of(raw.hoang_dao)))
}

fn quality_of(hoang_dao: bool) -> Quality {
    if hoang_dao {
        Quality::HoangDao
    } else {
        Quality::HacDao
    }
}

fn check_quality(field: &str, raw: &RawQuality, expected: Quality) -> Result<Quality, FetchError> {
    text(field, &raw.vi, 32)?;
    let q = match raw.key.as_str() {
        "hoang-dao" => Quality::HoangDao,
        "hac-dao" => Quality::HacDao,
        other => return Err(invalid(format!("`{field}.key` {other:?}"))),
    };
    if q != expected {
        return Err(invalid(format!("`{field}` disagrees with the god")));
    }
    Ok(q)
}

fn lookup(
    field: &str,
    table: &'static [(&'static str, &'static str)],
    han: &str,
) -> Result<&'static str, FetchError> {
    table
        .iter()
        .find(|(h, _)| *h == han)
        .map(|(_, k)| *k)
        .ok_or_else(|| invalid(format!("`{field}` {han:?} is not in its set")))
}

fn direction(field: &str, raw: &HanVi) -> Result<String, FetchError> {
    text(field, &raw.vi, 32)?;
    lookup(field, DIRECTIONS, &raw.han).map(str::to_owned)
}

fn activities(
    field: &str,
    items: Vec<String>,
    viec: &[HanVi],
) -> Result<Vec<Activity>, FetchError> {
    if items.len() > ACTIVITIES.len() {
        return Err(invalid(format!("`{field}` has {} items", items.len())));
    }
    items
        .into_iter()
        .map(|vi| {
            text(field, &vi, 64)?;
            let by_han = viec
                .iter()
                .find(|p| p.vi == vi)
                .and_then(|p| ACTIVITIES.iter().find(|(han, _, _)| *han == p.han));
            let by_vi = || ACTIVITIES.iter().find(|(_, v, _)| *v == vi);
            let key = by_han.or_else(by_vi).map(|(_, _, k)| (*k).to_owned());
            Ok(Activity { key, vi })
        })
        .collect()
}

impl Raw {
    fn check(self, today: Date, zone: Zone) -> Result<Almanac, FetchError> {
        if self.schema != SCHEMA {
            return Err(invalid(format!("schema {:?}", self.schema)));
        }
        let date = date_field("date", &self.date)?;
        if date != today {
            return Err(invalid(format!("`date` {date} is not today ({today})")));
        }
        if self.weekday != i64::from(date.weekday().to_monday_one_offset()) {
            return Err(invalid("`weekday` does not match `date`"));
        }
        let offset_s = self.utc_offset * 3600.0;
        if !offset_s.is_finite() || (offset_s - f64::from(zone.offset_seconds())).abs() > 0.5 {
            return Err(invalid(format!("`utc_offset` {}", self.utc_offset)));
        }

        let l = &self.lunar;
        let year = i64::from(date.year());
        if !(1..=30).contains(&l.day)
            || !(1..=12).contains(&l.month)
            || !(year.saturating_sub(1)..=year).contains(&l.year)
        {
            return Err(invalid("`lunar` day, month or year out of range"));
        }
        can_chi("lunar.year_ganzhi", &l.year_ganzhi)?;
        text("lunar.year_vi", &l.year_vi, 32)?;
        let lunar = Lunar {
            day: l.day as u8,
            month: l.month as u8,
            leap: l.is_leap,
            year: l.year as i32,
        };

        let mut keys = [String::new(), String::new(), String::new()];
        for (slot, (field, hv)) in keys.iter_mut().zip([
            ("ganzhi.day", &self.ganzhi.day),
            ("ganzhi.month", &self.ganzhi.month),
            ("ganzhi.year", &self.ganzhi.year),
        ]) {
            text(field, &hv.vi, 32)?;
            *slot = can_chi(field, &hv.han)?.key();
        }
        let [day, month, year] = keys;
        let can_chi = CanChi { day, month, year };

        let (nap_am, element) = nap_am(&self.nap_am)?;

        let truc = match &self.truc {
            None => None,
            Some(t) => {
                text("truc.vi", &t.vi, 32)?;
                text("truc.nghia", &t.nghia, 64)?;
                Some(Truc {
                    key: lookup("truc.han", TRUC, &t.han)?.to_owned(),
                    good: t.tot,
                })
            }
        };

        let (god_key, day_quality) = god("than", &self.than)?;
        let quality = check_quality("quality", &self.quality, day_quality)?;

        let yiji_unavailable = self
            .warnings
            .iter()
            .any(|w| w.starts_with("YIJI_UNAVAILABLE"));
        let viec = self.ruleset.as_ref().map_or(&[][..], |r| &r.viec[..]);
        for p in viec {
            text("ruleset.viec", &p.han, 16)?;
            text("ruleset.viec", &p.vi, 64)?;
        }
        let (good_for, avoid) = match (self.hop, self.ky) {
            (Some(hop), Some(ky)) => {
                let hop = activities("hop", hop, viec)?;
                let ky = activities("ky", ky, viec)?;
                if hop.iter().any(|h| ky.iter().any(|k| k.vi == h.vi)) {
                    return Err(invalid("`hop` and `ky` share an activity"));
                }
                (Some(hop), Some(ky))
            }
            (None, None) if yiji_unavailable => (None, None),
            _ => {
                return Err(invalid(
                    "`hop`/`ky` null without both null and a YIJI_UNAVAILABLE warning",
                ));
            }
        };

        let directions = Directions {
            joy: direction("huong.hy_than", &self.huong.hy_than)?,
            wealth: direction("huong.tai_than", &self.huong.tai_than)?,
            fortune: direction("huong.phuc_than", &self.huong.phuc_than)?,
        };

        if self.folk.len() > 2 {
            return Err(invalid("`folk` has more than 2 items"));
        }
        let mut folk = Vec::with_capacity(self.folk.len());
        for f in &self.folk {
            text("folk.vi", &f.vi, 32)?;
            let code = match f.code.as_str() {
                "TAM_NUONG" => Folk::TamNuong,
                "NGUYET_KY" => Folk::NguyetKy,
                other => return Err(invalid(format!("`folk.code` {other:?}"))),
            };
            if folk.contains(&code) {
                return Err(invalid("`folk` repeats a code"));
            }
            folk.push(code);
        }

        let alt = match &self.alt {
            None => None,
            Some(a) => {
                text("alt.truc.vi", &a.truc.vi, 32)?;
                let (god, quality) = god("alt.than", &a.than)?;
                Some(Alt {
                    month_branch: lookup("alt.month_branch", BRANCHES, &a.month_branch)?.to_owned(),
                    truc: lookup("alt.truc.han", TRUC, &a.truc.han)?.to_owned(),
                    god: god.to_owned(),
                    quality,
                })
            }
        };

        let next = date_field("ngay_mai.date", &self.ngay_mai.date)?;
        if date.tomorrow().ok() != Some(next) {
            return Err(invalid("`ngay_mai.date` is not the day after `date`"));
        }
        let (next_god, next_quality) = god("ngay_mai.than", &self.ngay_mai.than)?;
        let tomorrow = Tomorrow {
            date: next,
            god: next_god.to_owned(),
            quality: check_quality("ngay_mai.quality", &self.ngay_mai.quality, next_quality)?,
        };

        let note = text("note", &self.note, 300)?.to_owned();
        for w in &self.warnings {
            text("warnings", w, 500)?;
        }

        Ok(Almanac {
            date,
            lunar,
            can_chi,
            quality,
            god: god_key.to_owned(),
            truc,
            nap_am: nap_am.to_owned(),
            element,
            good_for,
            avoid,
            directions,
            folk,
            alt,
            tomorrow,
            note,
        })
    }
}

/// A stem and a branch as indexes into [`STEMS`] and [`BRANCHES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pair {
    stem: usize,
    branch: usize,
}

impl Pair {
    fn key(self) -> String {
        let name = |list: &[(&str, &'static str)], i: usize| list.get(i).map_or("", |n| n.1);
        format!("{}-{}", name(STEMS, self.stem), name(BRANCHES, self.branch))
    }

    /// Position in the sexagenary cycle, 0 = Giáp Tý.
    fn cycle(self) -> usize {
        // stem < 10 and branch < 12: the products are small.
        let (s, b) = (self.stem as i64, self.branch as i64);
        (s.saturating_mul(6).saturating_sub(b.saturating_mul(5))).rem_euclid(60) as usize
    }

    fn of(sb: StemBranch) -> Self {
        use qplat_astro::canchi::{Branch, Stem};
        Self {
            stem: Stem::ALL.iter().position(|s| *s == sb.stem).unwrap_or(0),
            branch: Branch::ALL
                .iter()
                .position(|b| *b == sb.branch)
                .unwrap_or(0),
        }
    }
}

/// Two Han characters, stem then branch of the same parity.
fn can_chi(field: &str, han: &str) -> Result<Pair, FetchError> {
    let mut chars = han.chars().map(|c| c.to_string());
    let pair = match (chars.next(), chars.next(), chars.next()) {
        (Some(s), Some(b), None) => STEMS
            .iter()
            .position(|(h, _)| *h == s)
            .zip(BRANCHES.iter().position(|(h, _)| *h == b))
            .map(|(stem, branch)| Pair { stem, branch }),
        _ => None,
    };
    pair.filter(|p| p.stem % 2 == p.branch % 2)
        .ok_or_else(|| invalid(format!("`{field}` {han:?} is not a can chi")))
}

fn element(s: &str) -> Option<Element> {
    Some(match s {
        "Kim" => Element::Kim,
        "Mộc" => Element::Moc,
        "Thủy" | "Thuỷ" => Element::Thuy,
        "Hỏa" | "Hoả" => Element::Hoa,
        "Thổ" => Element::Tho,
        _ => return None,
    })
}

/// Nạp âm by its Han name (known variants) or, failing that, its
/// Vietnamese name; the element must be the name's own.
fn nap_am(raw: &RawNapAm) -> Result<(&'static str, Element), FetchError> {
    text("nap_am.han", &raw.han, 8)?;
    text("nap_am.vi", &raw.vi, 32)?;
    let found = NAP_AM
        .iter()
        .find(|n| n.han.contains(&raw.han.as_str()))
        .or_else(|| NAP_AM.iter().find(|n| n.vi == raw.vi))
        .ok_or_else(|| invalid(format!("`nap_am` {:?} is not in its set", raw.han)))?;
    let el = element(&raw.element)
        .ok_or_else(|| invalid(format!("`nap_am.element` {:?}", raw.element)))?;
    if el != found.element {
        return Err(invalid("`nap_am.element` disagrees with the nạp âm"));
    }
    Ok((found.key, el))
}

// ---------------------------------------------------------------------------
// Cross-check with `qplat-astro`

/// One field where QMystic and `qplat-astro` disagree (QMystic is kept).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    /// `lunar`, `can_chi.day`, `can_chi.month`, `can_chi.year`, `nap_am`.
    pub field: &'static str,
    pub qmystic: String,
    pub computed: String,
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: QMystic {}, qplat-astro {}",
            self.field, self.qmystic, self.computed
        )
    }
}

/// Compares an answer with `qplat-astro` at `offset_min`: lunar date, can
/// chi of the day, of the month and of the year (both counted by solar
/// terms, as QMystic does: the month changes at each sectional term, the
/// year at Lập xuân) and the nạp âm of the day. Empty: they agree, or the
/// date is outside `qplat-astro`'s range.
pub fn cross_check(a: &Almanac, offset_min: i32) -> Vec<Mismatch> {
    let mut out = Vec::new();
    let Some(sd) = u8::try_from(a.date.month())
        .ok()
        .zip(u8::try_from(a.date.day()).ok())
        .and_then(|(m, d)| SolarDate::new(i32::from(a.date.year()), m, d))
    else {
        return out;
    };
    let Some(l) = lunar_from_solar(sd, offset_min) else {
        return out;
    };
    let mut check = |field: &'static str, qmystic: String, computed: String| {
        if qmystic != computed {
            out.push(Mismatch {
                field,
                qmystic,
                computed,
            });
        }
    };
    let show = |day: u8, month: u8, leap: bool, year: i32| {
        format!("{day}/{month}{}/{year}", if leap { "+" } else { "" })
    };
    check(
        "lunar",
        show(a.lunar.day, a.lunar.month, a.lunar.leap, a.lunar.year),
        show(l.day, l.month, l.leap, l.year),
    );
    let day = Pair::of(day_stem_branch(sd));
    check("can_chi.day", a.can_chi.day.clone(), day.key());
    let lap_xuan = solar_term_date(sd.year(), SolarTerm::LapXuan, offset_min);
    let term_year = if sd >= lap_xuan {
        sd.year()
    } else {
        sd.year().saturating_sub(1)
    };
    // Lập xuân (index 2) opens month 1 (Dần); every two terms, one month.
    let month =
        ((solar_term_of(sd, offset_min).index().saturating_add(22) % 24) / 2).saturating_add(1);
    check(
        "can_chi.month",
        a.can_chi.month.clone(),
        Pair::of(month_stem_branch(term_year, month as u8)).key(),
    );
    check(
        "can_chi.year",
        a.can_chi.year.clone(),
        Pair::of(year_stem_branch(term_year)).key(),
    );
    if let Some(nap_am) = NAP_AM.get(day.cycle() / 2) {
        check("nap_am", a.nap_am.clone(), nap_am.key.to_owned());
    }
    out
}

// ---------------------------------------------------------------------------
// Closed vocabularies (R1-PAYLOADS § 2.1): Han string → stable key.

/// Heavenly stems.
pub const STEMS: &[(&str, &str)] = &[
    ("甲", "giap"),
    ("乙", "at"),
    ("丙", "binh"),
    ("丁", "dinh"),
    ("戊", "mau"),
    ("己", "ky"),
    ("庚", "canh"),
    ("辛", "tan"),
    ("壬", "nham"),
    ("癸", "quy"),
];

/// Earthly branches. Tý (子) and Tỵ (巳) read the same without marks: Tỵ
/// is `ti` (its other spelling, Tị), as in `qplat-astro`.
pub const BRANCHES: &[(&str, &str)] = &[
    ("子", "ty"),
    ("丑", "suu"),
    ("寅", "dan"),
    ("卯", "mao"),
    ("辰", "thin"),
    ("巳", "ti"),
    ("午", "ngo"),
    ("未", "mui"),
    ("申", "than"),
    ("酉", "dau"),
    ("戌", "tuat"),
    ("亥", "hoi"),
];

/// The 12 Trực.
pub const TRUC: &[(&str, &str)] = &[
    ("建", "kien"),
    ("除", "tru"),
    ("滿", "man"),
    ("平", "binh"),
    ("定", "dinh"),
    ("執", "chap"),
    ("破", "pha"),
    ("危", "nguy"),
    ("成", "thanh"),
    ("收", "thu"),
    ("開", "khai"),
    ("閉", "be"),
];

/// The 12 day gods: Han, key, hoàng đạo.
pub const GODS: &[(&str, &str, bool)] = &[
    ("青龍", "thanh-long", true),
    ("明堂", "minh-duong", true),
    ("金匱", "kim-quy", true),
    ("寶光", "bao-quang", true),
    ("玉堂", "ngoc-duong", true),
    ("司命", "tu-menh", true),
    ("天刑", "thien-hinh", false),
    ("朱雀", "chu-tuoc", false),
    ("白虎", "bach-ho", false),
    ("天牢", "thien-lao", false),
    ("元武", "huyen-vu", false),
    ("勾陳", "cau-tran", false),
];

/// The 8 directions (trigrams).
pub const DIRECTIONS: &[(&str, &str)] = &[
    ("坎", "bac"),
    ("艮", "dong-bac"),
    ("震", "dong"),
    ("巽", "dong-nam"),
    ("離", "nam"),
    ("坤", "tay-nam"),
    ("兌", "tay"),
    ("乾", "tay-bac"),
];

/// The 26 activities of Hợp and Kỵ: Han, QMystic's Vietnamese, key.
pub const ACTIVITIES: &[(&str, &str, &str)] = &[
    ("祭祀", "Cúng tế", "cung-te"),
    ("祈福", "Cầu phúc", "cau-phuc"),
    ("出行", "Xuất hành", "xuat-hanh"),
    ("會親友", "Gặp họ hàng", "gap-ho-hang"),
    ("嫁娶", "Cưới gả", "cuoi-ga"),
    ("納采問名", "Dạm hỏi", "dam-hoi"),
    ("移徙", "Chuyển nhà", "chuyen-nha"),
    ("開市", "Khai trương", "khai-truong"),
    ("交易", "Giao dịch", "giao-dich"),
    ("立券", "Ký kết", "ky-ket"),
    ("納財", "Thu tiền", "thu-tien"),
    ("修造動土", "Sửa nhà", "sua-nha"),
    ("興造動土", "Động thổ", "dong-tho"),
    ("豎柱上梁", "Cất nóc", "cat-noc"),
    ("安牀", "Kê giường", "ke-giuong"),
    ("入學", "Nhập học", "nhap-hoc"),
    ("求醫療病", "Chữa bệnh", "chua-benh"),
    ("裁衣", "Cắt may", "cat-may"),
    ("剃頭", "Cắt tóc", "cat-toc"),
    ("掃舍宇", "Dọn nhà", "don-nha"),
    ("栽種", "Trồng trọt", "trong-trot"),
    ("納畜", "Mua gia súc", "mua-gia-suc"),
    ("求嗣", "Cầu con", "cau-con"),
    ("上官赴任", "Nhậm chức", "nham-chuc"),
    ("破土", "Phá thổ", "pha-tho"),
    ("安葬", "An táng", "an-tang"),
];

/// One nạp âm: the Han spellings seen in almanacs, QMystic's Vietnamese
/// name, the key and the element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NapAm {
    pub han: &'static [&'static str],
    pub vi: &'static str,
    pub key: &'static str,
    pub element: Element,
}

const fn na(
    han: &'static [&'static str],
    vi: &'static str,
    key: &'static str,
    element: Element,
) -> NapAm {
    NapAm {
        han,
        vi,
        key,
        element,
    }
}

/// The 30 nạp âm in cycle order (Giáp Tý and Ất Sửu first).
pub const NAP_AM: [NapAm; 30] = {
    use Element::{Hoa, Kim, Moc, Tho, Thuy};
    [
        na(&["海中金"], "Hải Trung Kim", "hai-trung-kim", Kim),
        na(&["爐中火"], "Lư Trung Hỏa", "lu-trung-hoa", Hoa),
        na(&["大林木"], "Đại Lâm Mộc", "dai-lam-moc", Moc),
        na(&["路旁土"], "Lộ Bàng Thổ", "lo-bang-tho", Tho),
        na(&["劍鋒金"], "Kiếm Phong Kim", "kiem-phong-kim", Kim),
        na(&["山頭火"], "Sơn Đầu Hỏa", "son-dau-hoa", Hoa),
        na(&["澗下水"], "Giản Hạ Thủy", "gian-ha-thuy", Thuy),
        na(&["城頭土"], "Thành Đầu Thổ", "thanh-dau-tho", Tho),
        na(&["白蠟金", "白鑞金"], "Bạch Lạp Kim", "bach-lap-kim", Kim),
        na(&["楊柳木"], "Dương Liễu Mộc", "duong-lieu-moc", Moc),
        na(
            &["泉中水", "井泉水"],
            "Tuyền Trung Thủy",
            "tuyen-trung-thuy",
            Thuy,
        ),
        na(&["屋上土"], "Ốc Thượng Thổ", "oc-thuong-tho", Tho),
        na(&["霹靂火"], "Tích Lịch Hỏa", "tich-lich-hoa", Hoa),
        na(&["松柏木"], "Tùng Bách Mộc", "tung-bach-moc", Moc),
        na(&["長流水"], "Trường Lưu Thủy", "truong-luu-thuy", Thuy),
        na(&["沙中金", "砂中金"], "Sa Trung Kim", "sa-trung-kim", Kim),
        na(&["山下火"], "Sơn Hạ Hỏa", "son-ha-hoa", Hoa),
        na(&["平地木"], "Bình Địa Mộc", "binh-dia-moc", Moc),
        na(&["壁上土"], "Bích Thượng Thổ", "bich-thuong-tho", Tho),
        na(&["金箔金", "金薄金"], "Kim Bạch Kim", "kim-bach-kim", Kim),
        na(&["覆燈火", "佛燈火"], "Phú Đăng Hỏa", "phu-dang-hoa", Hoa),
        na(&["天河水"], "Thiên Hà Thủy", "thien-ha-thuy", Thuy),
        na(&["大驛土", "大澤土"], "Đại Trạch Thổ", "dai-trach-tho", Tho),
        na(
            &["釵釧金", "釵鏆金"],
            "Thoa Xuyến Kim",
            "thoa-xuyen-kim",
            Kim,
        ),
        na(&["桑柘木", "桑拓木"], "Tang Đố Mộc", "tang-do-moc", Moc),
        na(&["大溪水"], "Đại Khê Thủy", "dai-khe-thuy", Thuy),
        na(&["沙中土", "砂中土"], "Sa Trung Thổ", "sa-trung-tho", Tho),
        na(&["天上火"], "Thiên Thượng Hỏa", "thien-thuong-hoa", Hoa),
        na(&["石榴木"], "Thạch Lựu Mộc", "thach-luu-moc", Moc),
        na(&["大海水"], "Đại Hải Thủy", "dai-hai-thuy", Thuy),
    ]
};
