//! `news` (contract D1, D2): fourteen RSS files of five publishers, made
//! into two lists, `Trong nước` and `Thế giới`.
//!
//! The files are read [`AT_ONCE`] at a time, each with its own limits. A
//! file that fails keeps the headlines it gave last (for a day at most), so
//! one publisher down changes little. Then, for each list: company notices
//! and stock codes are left out, the same story in several files counts
//! once, foreign news leaves the domestic list, the newest come first, each
//! publisher has a share ([`Plan`]), and a story close to one already chosen
//! is passed over. The list shows what was chosen by time, newest first
//! (owner, 30/12/2026). Fewer than [`MIN_PER_LIST`] headlines in a list, or no
//! file read at all, is a failed update.
//!
//! The choice follows the script that made the list before 1.4.0; the test
//! `news` compares both on the same files. Titles stay text: templates
//! escape them.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;
use serde::{Deserialize, Serialize};

use super::Setup;
use crate::clock::{add, seconds_between};
use crate::http::{BodyLimit, ErrorKind, FetchError, Http, Request};
use crate::source::{FetchCx, Fetched, Policy, Source, Update};
use crate::text::{has_phrase, unescape_html};
use crate::xml;

/// The config id.
pub const ID: &str = "news";
/// Items kept per list.
pub const PER_LIST: usize = 15;
/// Fewer valid items than this in a list rejects the update.
pub const MIN_PER_LIST: usize = 3;
/// Longest title kept, in characters (longer ones end in `…`).
pub const MAX_TITLE: usize = 300;
/// Longest publisher name kept, in characters.
pub const MAX_SOURCE: usize = 40;
/// Longest link kept, in bytes (longer ones are dropped).
pub const MAX_URL: usize = 2048;
/// Files read at the same time.
pub const AT_ONCE: usize = 4;
/// Limits of one file.
const FILE_TIMEOUT: Duration = Duration::from_secs(8);
const FILE_BYTES: usize = xml::MAX_BYTES;
/// A failing file's last headlines are used for this long.
const KEEP: Duration = Duration::from_secs(86_400);
/// Headlines of a list that are looked at, newest first.
const LOOKED_AT: usize = 320;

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
    /// `None` when the file had no usable time.
    pub published_at: Option<Timestamp>,
}

/// Which list a file feeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Domestic,
    World,
}

/// One RSS file. Order matters: of two headlines of the same minute, the
/// earlier file's comes first.
#[derive(Debug, Clone, Copy)]
pub struct File {
    /// Its name in `urls` (`[sources.news]`) and in the status.
    pub name: &'static str,
    pub list: Side,
    pub publisher: &'static str,
    url: &'static str,
}

const fn file(name: &'static str, list: Side, publisher: &'static str, url: &'static str) -> File {
    File {
        name,
        list,
        publisher,
        url,
    }
}

/// The fourteen files.
#[rustfmt::skip]
pub const FILES: [File; 14] = {
    use Side::{Domestic, World};
    [
        // CafeF's own files carry mostly company notices.
        file("cafef", Domestic, "CafeF", "https://news.google.com/rss/search?q=site:cafef.vn%20kinh%20te%20OR%20thi%20truong%20OR%20doanh%20nghiep%20-cophieu%20-stock&hl=vi&gl=VN&ceid=VN:vi"),
        file("vnexpress-thoi-su", Domestic, "VnExpress", "https://vnexpress.net/rss/thoi-su.rss"),
        file("vnexpress-kinh-doanh", Domestic, "VnExpress", "https://vnexpress.net/rss/kinh-doanh.rss"),
        file("thanhnien-home", Domestic, "Thanh Niên", "https://thanhnien.vn/rss/home.rss"),
        file("thanhnien-kinh-te", Domestic, "Thanh Niên", "https://thanhnien.vn/rss/kinh-te.rss"),
        file("thanhnien-thoi-su", Domestic, "Thanh Niên", "https://thanhnien.vn/rss/thoi-su.rss"),
        file("tuoitre-kinh-doanh", Domestic, "Tuổi Trẻ", "https://tuoitre.vn/rss/kinh-doanh.rss"),
        file("tuoitre-thoi-su", Domestic, "Tuổi Trẻ", "https://tuoitre.vn/rss/thoi-su.rss"),
        file("dantri-thoi-su", Domestic, "Dân trí", "https://dantri.com.vn/rss/thoi-su.rss"),
        file("dantri-kinh-doanh", Domestic, "Dân trí", "https://dantri.com.vn/rss/kinh-doanh.rss"),
        file("vnexpress-the-gioi", World, "VnExpress", "https://vnexpress.net/rss/the-gioi.rss"),
        file("dantri-the-gioi", World, "Dân trí", "https://dantri.com.vn/rss/the-gioi.rss"),
        file("thanhnien-the-gioi", World, "Thanh Niên", "https://thanhnien.vn/rss/the-gioi.rss"),
        file("tuoitre-the-gioi", World, "Tuổi Trẻ", "https://tuoitre.vn/rss/the-gioi.rss"),
    ]
};

/// The adapter for `setup`.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = News> + use<> {
    Adapter {
        urls: FILES.map(|f| setup.url(f.name, f.url)),
        agent: setup.agent(),
        policy: setup.policy.clone(),
        last: Mutex::new([const { None }; FILES.len()]),
    }
}

/// What a file gave the last time it was read.
#[derive(Clone)]
struct Last {
    items: Vec<Item>,
    etag: Option<String>,
    at: Timestamp,
}

struct Adapter {
    urls: [String; FILES.len()],
    agent: String,
    policy: Policy,
    last: Mutex<[Option<Last>; FILES.len()]>,
}

/// A file's answer: its headlines and tag, or `None` for "not modified".
type Answer = Result<Option<(Vec<Item>, Option<String>)>, FetchError>;

impl Adapter {
    async fn read(
        &self,
        http: &Http,
        file: File,
        url: &str,
        etag: Option<String>,
        now: Timestamp,
    ) -> Answer {
        let req = Request::get(url)
            .user_agent(&self.agent)
            .same_site()
            .timeout(FILE_TIMEOUT)
            .body(BodyLimit::Keep(FILE_BYTES))
            .if_none_match(etag.as_deref());
        let resp = http.send(req).await?;
        if resp.status == 304 && etag.is_some() {
            return Ok(None);
        }
        let resp = resp.ok()?;
        Ok(Some((decode(&resp.body, file.publisher, now)?, resp.etag)))
    }

    /// Reads files off the queue until it is empty.
    async fn worker(
        &self,
        http: &Http,
        next: &AtomicUsize,
        now: Timestamp,
    ) -> Vec<(usize, Answer)> {
        let mut out = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let (Some(file), Some(url)) = (FILES.get(i), self.urls.get(i)) else {
                return out;
            };
            let etag = self
                .last()
                .get(i)
                .and_then(Option::as_ref)
                .and_then(|l| l.etag.clone());
            out.push((i, self.read(http, *file, url, etag, now).await));
        }
    }

    fn last(&self) -> std::sync::MutexGuard<'_, [Option<Last>; FILES.len()]> {
        self.last.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Source for Adapter {
    type Value = News;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx<News>) -> Result<Update<News>, FetchError> {
        const { assert!(AT_ONCE == 4) };
        let (now, next) = (cx.now(), AtomicUsize::new(0));
        let work = || self.worker(&cx.http, &next, now);
        let (a, b, c, d) = tokio::join!(work(), work(), work(), work());
        let mut answers: Vec<(usize, Answer)> = [a, b, c, d].into_iter().flatten().collect();
        answers.sort_by_key(|(i, _)| *i);

        let now = cx.now();
        let mut failed: Option<FetchError> = None;
        let mut read = 0usize;
        let mut last = self.last();
        let mut files: Vec<(File, Vec<Item>)> = Vec::with_capacity(FILES.len());
        for (i, answer) in answers {
            let (Some(file), Some(slot)) = (FILES.get(i).copied(), last.get_mut(i)) else {
                continue;
            };
            let said = match answer {
                Ok(new) => {
                    read = read.saturating_add(1);
                    match (new, slot.as_mut()) {
                        (Some((items, etag)), _) => {
                            *slot = Some(Last {
                                items,
                                etag,
                                at: now,
                            });
                        }
                        (None, Some(l)) => l.at = now,
                        (None, None) => {}
                    }
                    let n = slot.as_ref().map_or(0, |l| l.items.len());
                    Ok(format!("{n} headlines"))
                }
                Err(e) => {
                    if slot
                        .as_ref()
                        .is_some_and(|l| seconds_between(l.at, now) > KEEP.as_secs() as i64)
                    {
                        *slot = None;
                    }
                    failed.get_or_insert_with(|| e.clone());
                    Err(e)
                }
            };
            cx.parts.report(file.name, said);
            let items = match slot {
                Some(l) => l.items.clone(),
                // After a restart: what the lists we hold have of it.
                None => held(cx.held(), file, now),
            };
            files.push((file, items));
        }
        drop(last);
        if let (0, Some(e)) = (read, failed) {
            return Err(e);
        }
        Ok(Update::New(Fetched::new(choose(files)?, now)))
    }

    fn is_empty(&self, value: &News) -> bool {
        is_empty(value)
    }

    fn same(&self, old: &News, new: &News) -> bool {
        old == new
    }
}

/// The headlines of `file`'s publisher in the lists we hold, as old as
/// [`KEEP`] at most.
fn held(news: Option<&News>, file: File, now: Timestamp) -> Vec<Item> {
    let list = news.map_or(&[][..], |n| match file.list {
        Side::Domestic => &n.domestic,
        Side::World => &n.world,
    });
    list.iter()
        .filter(|i| i.source == file.publisher)
        .filter(|i| {
            i.published_at
                .is_some_and(|t| seconds_between(t, now) <= KEEP.as_secs() as i64)
        })
        .cloned()
        .collect()
}

/// One line for `qdash check-sources`.
pub fn describe(v: &News) -> String {
    format!("{} domestic, {} world", v.domestic.len(), v.world.len())
}

/// Both lists empty (only ever held from an old copy).
pub fn is_empty(v: &News) -> bool {
    v.domestic.is_empty() && v.world.is_empty()
}

fn bad(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

/// The headlines of one RSS file read at `now`. An item without a title, a
/// link a browser may open, or a publisher is left out; so are stock codes
/// and company notices.
pub fn decode(body: &[u8], publisher: &str, now: Timestamp) -> Result<Vec<Item>, FetchError> {
    let root = xml::parse(body)?;
    let channel = root
        .find("channel")
        .ok_or_else(|| bad("the RSS file has no `channel`"))?;
    let read = |item: &xml::Element, name: &str| {
        let text = item.find(name).map(xml::Element::text).unwrap_or_default();
        unescape_html(text.trim()).into_owned()
    };
    let items = channel
        .elements()
        .filter(|e| e.ns.is_none() && e.local == "item");
    Ok(items
        .filter_map(|e| {
            let source = clean(&read(e, "source"), MAX_SOURCE);
            let source = if source.is_empty() {
                publisher.to_owned()
            } else {
                source
            };
            let title = clean(headline(&read(e, "title"), &source), MAX_TITLE);
            let url = read(e, "link");
            if title.is_empty() || !web_url(&url) || is_notice(&title, &source) {
                return None;
            }
            Some(Item {
                title,
                url,
                source,
                published_at: time(&read(e, "pubDate"), now),
            })
        })
        .collect())
}

/// The title without the ` - CafeF` that Google News adds.
fn headline<'a>(title: &'a str, source: &str) -> &'a str {
    let title = title.trim();
    let suffix = format!(" - {source}");
    if !title.to_lowercase().ends_with(&suffix.to_lowercase()) {
        return title;
    }
    let keep = title.chars().count().saturating_sub(suffix.chars().count());
    let end = title
        .char_indices()
        .nth(keep)
        .map_or(title.len(), |(i, _)| i);
    title.get(..end).unwrap_or(title).trim_end()
}

/// Company notices of CafeF.
const NOTICES: [&str; 11] = [
    "báo cáo thường niên",
    "báo cáo tài chính",
    "công bố thông tin",
    "giao dịch cổ phiếu",
    "giấy chứng nhận đăng ký doanh nghiệp",
    "ngày đăng ký cuối cùng",
    "nghị quyết hđqt",
    "nghị quyết hội đồng quản trị",
    "quy chế hoạt động",
    "thay đổi nhân sự",
    "trái phiếu",
];

/// `HPG: …`, or one of [`NOTICES`] from CafeF.
fn is_notice(title: &str, source: &str) -> bool {
    if let Some((code, rest)) = title.split_once(':') {
        let n = code.len();
        let shape = (2..=16).contains(&n)
            && code
                .bytes()
                .enumerate()
                .all(|(i, b)| b.is_ascii_digit() || (i < 10 && b.is_ascii_uppercase()));
        if shape && rest.starts_with(char::is_whitespace) {
            return true;
        }
    }
    if !source.eq_ignore_ascii_case("cafef") {
        return false;
    }
    let title = title.to_lowercase();
    NOTICES.iter().any(|n| title.contains(n))
}

const VIETNAM: [&str; 3] = ["việt nam", "việt", "trong nước"];
const ABROAD: [&str; 23] = [
    "mỹ",
    "hoa kỳ",
    "trump",
    "iran",
    "israel",
    "gaza",
    "ukraine",
    "nga",
    "trung quốc",
    "đài loan",
    "nhật bản",
    "hàn quốc",
    "triều tiên",
    "singapore",
    "thái lan",
    "indonesia",
    "malaysia",
    "philippines",
    "châu âu",
    "eu",
    "nato",
    "canada",
    "australia",
];
/// What makes a CafeF headline domestic. A phrase that ends in a space asks
/// for a name after it (`bộ công thương`).
const AT_HOME: [&str; 22] = [
    "việt nam",
    "thủ tướng",
    "chính phủ",
    "quốc hội",
    "bộ ",
    "tỉnh ",
    "thành phố",
    "hà nội",
    "hồ chí minh",
    "hải phòng",
    "đà nẵng",
    "doanh nghiệp",
    "ngân hàng",
    "bất động sản",
    "đất ",
    "nhà ở",
    "cao tốc",
    "sân bay",
    "xuất khẩu",
    "nhập khẩu",
    "vnd",
    "đồng",
];

/// Whether a headline belongs in the domestic list: about Vietnam, or not
/// about another country; CafeF, which writes of world markets too, must
/// also name something at home.
fn is_domestic(item: &Item) -> bool {
    let title = item.title.to_lowercase();
    let any = |list: &[&str]| list.iter().any(|p| has_phrase(&title, p));
    if any(&VIETNAM) {
        return true;
    }
    if item.source.eq_ignore_ascii_case("cafef") && !any(&AT_HOME) && !names_hcmc(&title) {
        return false;
    }
    !any(&ABROAD)
}

/// `tphcm`, `tp hcm`, `tp.hcm`, `tp. hcm`.
fn names_hcmc(title: &str) -> bool {
    let joined: String = title
        .replace("tp.", "tp")
        .split("tp")
        .map(str::trim_start)
        .collect::<Vec<_>>()
        .join("tp");
    has_phrase(&joined, "tphcm")
}

/// How a list is filled: a share for each publisher in turn, then these
/// publishers without a share, then anyone.
struct Plan {
    shares: &'static [(&'static str, usize)],
    then: &'static [&'static str],
    /// At most two headlines about each of [`TOPICS`].
    topics: bool,
}

const DOMESTIC: Plan = Plan {
    shares: &[
        ("cafef", 5),
        ("vnexpress", 4),
        ("tuổi trẻ", 2),
        ("thanh niên", 2),
        ("dân trí", 2),
    ],
    then: &["vnexpress", "tuổi trẻ", "thanh niên", "dân trí"],
    topics: false,
};
const WORLD: Plan = Plan {
    shares: &[
        ("vnexpress", 4),
        ("dân trí", 4),
        ("thanh niên", 4),
        ("tuổi trẻ", 3),
    ],
    then: &["vnexpress", "dân trí", "thanh niên", "tuổi trẻ"],
    topics: true,
};

const TOPICS: [&[&str]; 5] = [
    &["mỹ", "hoa kỳ", "trump"],
    &["iran"],
    &["trung quốc", "đài loan"],
    &["ukraine", "nga"],
    &["israel", "gaza"],
];
const PER_TOPIC: usize = 2;

/// Words that say nothing about the topic of a headline.
const STOPWORDS: [&str; 37] = [
    "các", "cái", "cho", "của", "cùng", "đang", "được", "giữa", "hơn", "khi", "lại", "mới", "một",
    "này", "những", "nhiều", "sau", "sẽ", "theo", "thêm", "trên", "trong", "trước", "tại", "với",
    "vẫn", "vào", "về", "vì", "đến", "để", "đã", "từ", "là", "và", "hay", "không",
];

/// Both lists from what each file gave, in the order of [`FILES`].
pub fn choose(files: Vec<(File, Vec<Item>)>) -> Result<News, FetchError> {
    let (mut domestic, mut world) = (Vec::new(), Vec::new());
    for (file, items) in files {
        match file.list {
            Side::Domestic => domestic.push(items),
            Side::World => world.push(items),
        }
    }
    let list = |name: &str, files, plan: &Plan| {
        let chosen = pick(files, plan);
        if chosen.len() < MIN_PER_LIST {
            return Err(bad(format!(
                "{name}: {} headlines, fewer than {MIN_PER_LIST}",
                chosen.len()
            )));
        }
        Ok(chosen)
    };
    Ok(News {
        domestic: list("domestic", domestic, &DOMESTIC)?,
        world: list("world", world, &WORLD)?,
    })
}

/// A headline being considered.
struct Entry {
    item: Item,
    /// Publisher, link and title, lower case: where a share looks.
    text: String,
    words: BTreeSet<String>,
    topics: Vec<usize>,
}

fn pick(files: Vec<Vec<Item>>, plan: &Plan) -> Vec<Item> {
    let mut seen = BTreeSet::new();
    let mut items: Vec<(usize, Item)> = files
        .into_iter()
        .enumerate()
        .flat_map(|(rank, items)| items.into_iter().map(move |i| (rank, i)))
        .filter(|(_, i)| seen.insert((i.title.to_lowercase(), i.url.clone())))
        .filter(|(_, i)| plan.topics || is_domestic(i))
        .collect();
    let at = |i: &Item| i.published_at.unwrap_or(Timestamp::UNIX_EPOCH);
    items.sort_by(|(ra, a), (rb, b)| at(b).cmp(&at(a)).then(ra.cmp(rb)));
    items.truncate(LOOKED_AT);
    let mut left: Vec<Option<Entry>> = items
        .into_iter()
        .map(|(_, item)| Some(entry(item, plan.topics)))
        .collect();

    let mut rows: Vec<Entry> = Vec::with_capacity(PER_LIST);
    let mut count = [0usize; TOPICS.len()];
    // Takes from `left` what matches, until `quota` rows were added.
    let mut take = |quota: usize, wanted: &dyn Fn(&Entry) -> bool| {
        let mut added = 0usize;
        for slot in &mut left {
            if added >= quota || rows.len() >= PER_LIST {
                break;
            }
            // Looked at once: a story passed over does not come back.
            let Some(e) = slot.take_if(|e| wanted(e)) else {
                continue;
            };
            let full = |t: &usize| count.get(*t).is_some_and(|n| *n >= PER_TOPIC);
            if rows.iter().any(|r| alike(&e.words, &r.words)) || e.topics.iter().any(full) {
                continue;
            }
            for t in &e.topics {
                if let Some(n) = count.get_mut(*t) {
                    *n = n.saturating_add(1);
                }
            }
            rows.push(e);
            added = added.saturating_add(1);
        }
    };
    for (publisher, quota) in plan.shares {
        take(*quota, &|e| e.text.contains(publisher));
    }
    take(PER_LIST, &|e| plan.then.iter().any(|p| e.text.contains(p)));
    take(PER_LIST, &|_| true);
    // The shares choose, the time orders: a reader sees the newest first.
    // Stable, so headlines of the same minute keep the order of the shares.
    rows.sort_by_key(|e| std::cmp::Reverse(at(&e.item)));
    rows.into_iter().map(|e| e.item).collect()
}

fn entry(item: Item, topics: bool) -> Entry {
    let title = item.title.to_lowercase();
    let letter = |c: char| matches!(c, '0'..='9' | 'a'..='z' | '\u{e0}'..='\u{1ef9}');
    Entry {
        text: format!("{} {} {}", item.source, item.url, item.title).to_lowercase(),
        words: title
            .split(|c| !letter(c))
            .filter(|w| w.chars().count() >= 3 && !STOPWORDS.contains(w))
            .map(str::to_owned)
            .collect(),
        topics: TOPICS
            .iter()
            .enumerate()
            .filter(|(_, names)| topics && names.iter().any(|n| has_phrase(&title, n)))
            .map(|(i, _)| i)
            .collect(),
        item,
    }
}

/// Two headlines about one story: three words in common or more, and at
/// least 42 % of the shorter one's.
fn alike(new: &BTreeSet<String>, old: &BTreeSet<String>) -> bool {
    let shared = new.intersection(old).count();
    let shorter = new.len().min(old.len());
    shared >= 3 && shared.saturating_mul(100) >= shorter.saturating_mul(42)
}

/// An RSS time (`Thu, 17 Dec 2026 10:00:00 +0700`), also as the Vietnamese
/// papers write it: `17 Dec 26`, `GMT+7`. No zone, or one we do not know,
/// is UTC. A time before 1990 or more than two days ahead is no time.
pub fn time(s: &str, now: Timestamp) -> Option<Timestamp> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let rest = s.split_once(',').map_or(s, |(_, r)| r).to_lowercase();
    let mut words = rest.split_whitespace();
    let day: i8 = words.next()?.parse().ok()?;
    let month = words.next()?.get(..3)?;
    let month = MONTHS.iter().position(|m| *m == month)?.checked_add(1)?;
    let year: i16 = match words.next()?.parse().ok()? {
        y @ 0..=68 => 2000i16.checked_add(y)?,
        y => y,
    };
    let mut clock = words.next()?.split(':').map(|n| n.parse::<i8>().ok());
    let (hour, minute) = (clock.next()??, clock.next()??);
    let second = clock.next().unwrap_or(Some(0))?;
    let civil = DateTime::new(
        year,
        i8::try_from(month).ok()?,
        day,
        hour,
        minute,
        second,
        0,
    )
    .ok()?;
    let offset = Offset::from_seconds(words.next().map_or(0, zone_seconds)).ok()?;
    let t = offset.to_timestamp(civil).ok()?;
    let ahead = add(now, Duration::from_secs(2 * 86_400));
    (year >= 1990 && t <= ahead).then_some(t)
}

/// `+0700`, `+07:00`, `+7`, `gmt+7`, `gmt`.
fn zone_seconds(zone: &str) -> i32 {
    let digits = zone.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let (sign, digits) = match (digits.strip_prefix('+'), digits.strip_prefix('-')) {
        (Some(d), _) => (1, d),
        (_, Some(d)) => (-1, d),
        _ => return 0,
    };
    let digits = digits.replace(':', "");
    let Ok(n) = digits.parse::<i32>() else {
        return 0;
    };
    let (h, m) = if digits.len() > 2 {
        (n.div_euclid(100), n.rem_euclid(100))
    } else {
        (n, 0)
    };
    h.saturating_mul(3600)
        .saturating_add(m.saturating_mul(60))
        .saturating_mul(sign)
}

/// Text for a template: control and invisible formatting characters out (tabs and
/// line breaks become a space), runs of spaces folded, trimmed, at most `max` characters. The
/// characters `<`, `>`, `&` and quotes stay as they came.
fn clean(s: &str, max: usize) -> String {
    let mut out = String::with_capacity(s.len().min(max.saturating_mul(4)));
    let mut gap = false;
    for c in s.chars() {
        let c = if c.is_control() && c.is_whitespace() {
            ' '
        } else {
            c
        };
        if c.is_control() || hidden(c) {
            continue;
        }
        if c.is_whitespace() {
            gap = !out.is_empty();
            continue;
        }
        if gap {
            out.push(' ');
            gap = false;
        }
        out.push(c);
    }
    if out.chars().count() > max {
        let cut: String = out.chars().take(max.saturating_sub(1)).collect();
        return format!("{}…", cut.trim_end());
    }
    out
}

/// Invisible formatting characters that can reorder or hide text: bidi
/// marks, embeddings, overrides and isolates, zero-width spaces, the BOM.
fn hidden(c: char) -> bool {
    matches!(c,
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'
        | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

/// An absolute `http` or `https` link that a browser opens on the host it
/// shows (R1-21 m2): within [`MAX_URL`]; no space, control character or
/// backslash (a browser reads `\` as `/` in an http URL, so
/// `https://evil.example\@vnexpress.net/` opens `evil.example`); parsed by
/// `http::Uri` as [`super::dudinh`]'s links are; no user info
/// (`https://vnexpress.net@evil.example/` opens `evil.example`); a host of
/// letters, digits, `.` and `-` (any case), or a bracketed IPv6 address.
/// `http://` stays accepted (RQ-03: publishers' own links).
pub fn web_url(u: &str) -> bool {
    if u.len() > MAX_URL
        || u.chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return false;
    }
    let Ok(uri) = u.parse::<http::Uri>() else {
        return false;
    };
    let web = uri
        .scheme_str()
        .is_some_and(|s| s.eq_ignore_ascii_case("http") || s.eq_ignore_ascii_case("https"));
    let Some(auth) = uri.authority() else {
        return false;
    };
    if !web || auth.as_str().contains('@') {
        return false;
    }
    let host = auth.host();
    match host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        Some(ip6) => {
            ip6.contains(':')
                && ip6
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.')
        }
        None => {
            host.bytes().any(|b| b.is_ascii_alphanumeric())
                && host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        }
    }
}
