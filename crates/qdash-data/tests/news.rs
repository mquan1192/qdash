//! Headlines (contract D1, D2): the fourteen RSS files of
//! `tests/fixtures/upstream/news/` give the very lists the script before
//! 1.4.0 made (`tests/fixtures/golden/news.json`); then the rules one by one
//! without a network, and the adapter through the hub.
//!
//! `QDASH_NEWS_GOLDEN=<dir>` compares more sets: every folder in it holds
//! `news/<name>.xml` and `news.golden.json`.

mod common;

use std::path::Path;

use common::{NOW, Page, Rig, Upstream, fixture, golden, repo, ts};
use qdash_data::http::ErrorKind;
use qdash_data::source::State;
use qdash_data::sources::news::{
    self, FILES, Item, MAX_TITLE, News, Side, choose, decode, web_url,
};
use qdash_data::store::Store;
use serde_json::{Value, json};

fn lists(dir: &Path) -> News {
    let files = FILES
        .iter()
        .map(|f| {
            let body = std::fs::read(dir.join(format!("{}.xml", f.name))).unwrap();
            (*f, decode(&body, f.publisher, ts(NOW)).unwrap())
        })
        .collect();
    choose(files).unwrap()
}

/// The lists as the old script wrote them.
fn as_old(n: &News) -> Value {
    let row = |category: &'static str| {
        move |i: &Item| {
            json!({
                "title": i.title, "url": i.url, "source": i.source, "category": category,
                "publishedAt": i.published_at.map_or(String::new(), |t| t.strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string()),
            })
        }
    };
    let domestic = n.domestic.iter().map(row("Trong nước"));
    domestic
        .chain(n.world.iter().map(row("Thế giới")))
        .collect()
}

/// The old script's lists, each by time, newest first: since 1.8.2 the
/// shares choose the headlines and the time orders them.
fn by_time(old: Value) -> Value {
    let Value::Array(mut rows) = old else {
        panic!("a list")
    };
    let text = |v: &Value, key: &str| v[key].as_str().unwrap().to_owned();
    rows.sort_by_key(|r| {
        let time = std::cmp::Reverse(text(r, "publishedAt"));
        (text(r, "category") != "Trong nước", time)
    });
    Value::Array(rows)
}

#[test]
fn the_lists_are_those_of_the_old_script() {
    let ours = as_old(&lists(&repo().join("tests/fixtures/upstream/news")));
    let old = by_time(golden("news"));
    assert_eq!(old.as_array().unwrap().len(), 30);
    for (a, b) in ours.as_array().unwrap().iter().zip(old.as_array().unwrap()) {
        assert_eq!(a, b);
    }
    assert_eq!(ours, old);

    let Some(more) = std::env::var_os("QDASH_NEWS_GOLDEN") else {
        return;
    };
    let mut n = 0;
    for dir in std::fs::read_dir(more).unwrap() {
        let dir = dir.unwrap().path();
        let old: Value =
            serde_json::from_slice(&std::fs::read(dir.join("news.golden.json")).unwrap()).unwrap();
        assert_eq!(
            as_old(&lists(&dir.join("news"))),
            by_time(old),
            "{}",
            dir.display()
        );
        n += 1;
    }
    println!("{n} more sets are equal");
}

fn rss(items: &str) -> String {
    format!("<rss version=\"2.0\"><channel><title>Mẫu</title>{items}</channel></rss>")
}

fn item(title: &str, link: &str, date: &str) -> String {
    format!("<item><title>{title}</title><link>{link}</link><pubDate>{date}</pubDate></item>")
}

fn read(items: &str) -> Vec<Item> {
    decode(rss(items).as_bytes(), "Mẫu", ts(NOW)).unwrap()
}

const LINK: &str = "https://a.example/1";

#[test]
fn an_item_without_a_title_or_a_safe_link_is_left_out() {
    let ok = read(&item(" Một &amp;amp; hai ", LINK, ""));
    assert_eq!(ok[0].title, "Một & hai");
    assert_eq!((ok[0].source.as_str(), ok[0].published_at), ("Mẫu", None));
    for (title, link) in [
        ("", LINK),
        ("\u{200b} ", LINK),
        ("Tin", ""),
        ("Tin", "javascript:alert(1)"),
        ("Tin", "//a.example/1"),
        ("Tin", "https://a.example@b.example/"),
        ("Tin", "https://b.example\\@a.example/"),
        // A company notice and a stock code.
        ("HPG: Báo cáo", LINK),
        ("CTG1234567890: Tin", LINK),
    ] {
        assert!(
            read(&item(title, link, "")).is_empty(),
            "{title:?} {link:?}"
        );
    }
    assert_eq!(read(&item("HPG:Tin", LINK, "")).len(), 1);
    assert_eq!(read(&item("Hà Nội: Tin", LINK, "")).len(), 1);
    // Markup in a title stays text; a long one is cut.
    let t = &read(&item("<![CDATA[<b>x</b>]]>", LINK, ""))[0].title;
    assert_eq!(t, "<b>x</b>");
    let t = &read(&item(&"ệ".repeat(400), LINK, ""))[0].title;
    assert_eq!(t.chars().count(), MAX_TITLE);
    assert!(t.ends_with('…'));
}

#[test]
fn a_named_source_wins_and_leaves_the_title() {
    let one = |title: &str| {
        let xml = format!(
            "<item><title>{title}</title><link>{LINK}</link><source url=\"x\">CafeF</source></item>"
        );
        read(&xml).pop()
    };
    let i = one("Giá gạo tăng - cafef").unwrap();
    assert_eq!(
        (i.title.as_str(), i.source.as_str()),
        ("Giá gạo tăng", "CafeF")
    );
    assert!(one("Ngân hàng Mẫu: Thay đổi nhân sự - CafeF").is_none());
}

#[test]
fn not_rss_is_an_error() {
    let e = |body: &str| decode(body.as_bytes(), "Mẫu", ts(NOW)).unwrap_err().kind();
    assert_eq!(e("<html><p></html>"), ErrorKind::Parse);
    assert_eq!(e("<!DOCTYPE rss><rss/>"), ErrorKind::Parse);
    assert_eq!(e("<rss/>"), ErrorKind::Invalid);
}

#[test]
fn times_as_the_papers_write_them() {
    let t = |s: &str| news::time(s, ts(NOW)).map(|t| t.to_string());
    let want = Some("2026-12-17T02:30:00Z".to_owned());
    for s in [
        "Thu, 17 Dec 2026 09:30:00 +0700",
        "Thu, 17 Dec 26 09:30:00 +0700",
        "17 Dec 2026 09:30 +07:00",
        // The old script took this zone for UTC, seven hours off.
        "Thu, 17 Dec 2026 09:30:00 GMT+7",
        "Thu, 17 Dec 2026 02:30:00 GMT",
        "Thu, 17 Dec 2026 02:30:00",
        "Wed, 16 December 2026 21:30:00 -0500",
    ] {
        assert_eq!(t(s), want, "{s}");
    }
    for s in [
        "",
        "hôm nay",
        "Thu, 31 Feb 2026 09:30:00 +0700",
        "Thu, 17 Dec 1989 09:30:00 GMT",
        "Thu, 17 Dec 2026 25:30:00 GMT",
        "Sat, 19 Dec 2026 03:13:00 GMT",
        "Thu, 17 Déc 2026 09:30:00 GMT",
    ] {
        assert_eq!(t(s), None, "{s}");
    }
}

#[test]
fn only_absolute_web_links() {
    let long = format!("https://a.example/{}", "x".repeat(2048));
    for (u, ok) in [
        ("https://vnexpress.net/a.html", true),
        ("http://A.example:8080/a?b=1", true),
        ("https://[2001:db8::1]/", true),
        ("ftp://a.example/", false),
        ("https:///a", false),
        ("https://a b.example/", false),
        ("https://b.example\\@a.example/", false),
        (long.as_str(), false),
    ] {
        assert_eq!(web_url(u), ok, "{u}");
    }
}

/// `n` items of one publisher, all different, newest first.
fn many(publisher: &str, n: usize, words: &str) -> Vec<Item> {
    (0..n)
        .map(|i| Item {
            title: format!("{words} t{i}a t{i}b t{i}c t{i}d t{i}e"),
            url: format!("https://a.example/{publisher}/{words}/{i}").replace(' ', "-"),
            source: publisher.into(),
            published_at: Some(ts(NOW) - jiff::SignedDuration::from_mins(i as i64)),
        })
        .collect()
}

/// Files with the given items; the others are empty.
fn files(items: &[(&str, Vec<Item>)]) -> Vec<(news::File, Vec<Item>)> {
    FILES
        .iter()
        .map(|f| {
            let i = items.iter().find(|(n, _)| *n == f.name);
            (*f, i.map(|(_, i)| i.clone()).unwrap_or_default())
        })
        .collect()
}

#[test]
fn each_publisher_has_its_share() {
    let n = choose(files(&[
        ("cafef", many("CafeF", 20, "Hà Nội")),
        ("vnexpress-thoi-su", many("VnExpress", 20, "tin")),
        ("tuoitre-thoi-su", many("Tuổi Trẻ", 20, "báo")),
        ("vnexpress-the-gioi", many("VnExpress", 3, "xa")),
    ]))
    .unwrap();
    let count = |s: &str| n.domestic.iter().filter(|i| i.source == s).count();
    assert_eq!(n.domestic.len(), 15);
    // Five and four and two, then VnExpress and Tuổi Trẻ fill up by time.
    assert_eq!(count("CafeF"), 5);
    assert_eq!(count("VnExpress") + count("Tuổi Trẻ"), 10);
    assert_eq!(n.world.len(), 3);
    // The newest first, whoever wrote it.
    let times: Vec<_> = n.domestic.iter().map(|i| i.published_at).collect();
    assert!(times.is_sorted_by(|a, b| a >= b), "{times:?}");
    // Too few in one list: no update.
    let e = choose(files(&[("vnexpress-the-gioi", many("VnExpress", 9, "xa"))]));
    assert_eq!(e.unwrap_err().kind(), ErrorKind::Invalid);
}

#[test]
fn foreign_news_and_repeated_stories_are_passed_over() {
    let one = |title: &str, i: usize| Item {
        title: title.into(),
        url: format!("https://a.example/{i}"),
        source: "VnExpress".into(),
        published_at: None,
    };
    let titles = [
        "Mỹ họp bàn chuyện riêng",
        "Hàng Việt vào Mỹ tăng mạnh",
        "Ngành thép xoay xở đủ đường",
        "Khánh thành cầu Mẫu bắc qua sông Mẫu",
        "Cầu Mẫu bắc qua sông khánh thành",
        "Nga mở đường bay mới",
        "Xe buýt điện chạy thử",
    ];
    let items = titles.iter().enumerate().map(|(i, t)| one(t, i)).collect();
    let world = [
        "Mỹ ký thỏa thuận đầu tiên",
        "Trump phát biểu buổi sáng",
        "Hoa Kỳ hoãn chuyến thăm biển",
        "Singapore mở cảng xanh",
        "Úc trồng rừng ven sa mạc",
    ];
    let world = world
        .iter()
        .enumerate()
        .map(|(i, t)| one(t, 100 + i))
        .collect();
    let n = choose(files(&[
        ("vnexpress-thoi-su", items),
        ("vnexpress-the-gioi", world),
    ]))
    .unwrap();
    let got = |l: &[Item]| l.iter().map(|i| i.title.clone()).collect::<Vec<_>>();
    assert_eq!(
        got(&n.domestic),
        [titles[1], titles[2], titles[3], titles[6]]
    );
    assert_eq!(got(&n.world).len(), 4, "two about one country at most");
    assert!(!got(&n.world).contains(&"Hoa Kỳ hoãn chuyến thăm biển".to_owned()));
}

fn upstream() -> Upstream {
    let up = Upstream::default();
    for f in FILES {
        let body = fixture(&format!("upstream/news/{}.xml", f.name));
        up.set(f.name, Page::ok(body));
    }
    up
}

async fn rig(up: &Upstream, store: Store) -> Rig<News> {
    let base = up.start().await;
    Rig::start(("news", ""), base, store, NOW, |s| s.news).await
}

fn value(r: &Rig<News>) -> News {
    r.slot.snapshot().value.unwrap().value.clone()
}

#[tokio::test]
async fn the_adapter_reads_all_files_and_revalidates() {
    let up = upstream();
    let page = Page {
        etag: Some("\"v1\""),
        ..Page::ok(fixture("upstream/news/vnexpress-the-gioi.xml"))
    };
    up.set("vnexpress-the-gioi", page);
    let r = rig(&up, Store::in_memory()).await;
    let first = value(&r);
    assert_eq!(as_old(&first), by_time(golden("news")));
    assert_eq!(up.seen().len(), FILES.len());
    r.pass(15).await;
    let seen = up.seen();
    assert!(
        seen.contains(&"/vnexpress-the-gioi 304".to_owned()),
        "{seen:?}"
    );
    assert_eq!(value(&r), first, "a 304 keeps the headlines");
    assert_eq!(r.slot.snapshot().as_of, Some(r.now()));
}

#[tokio::test]
async fn a_publisher_that_fails_keeps_its_headlines() {
    let up = upstream();
    let r = rig(&up, Store::in_memory()).await;
    let first = value(&r);
    for f in FILES.iter().filter(|f| f.publisher == "VnExpress") {
        up.set(f.name, Page::status(503));
    }
    r.pass(15).await;
    assert_eq!(value(&r), first);
    assert_eq!(r.slot.snapshot().error, None, "eleven files still answer");
    let all = r.hub.status();
    let news = all.iter().find(|s| s.id == "news").unwrap();
    assert_eq!(news.parts.values().filter(|p| p.error.is_some()).count(), 3);
    // A day later they are gone, and the list fills with the others.
    for _ in 0..97 {
        r.pass(15).await;
    }
    let later = value(&r);
    assert!(later.domestic.iter().all(|i| i.source != "VnExpress"));
    assert!(later.world.len() >= 3);

    // Every file fails: the read fails, the lists stay and age.
    for f in FILES {
        up.set(f.name, Page::status(503));
    }
    r.pass(15).await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, Some(ErrorKind::Http)));
}

#[tokio::test]
async fn after_a_restart_a_failing_publisher_is_taken_from_the_held_lists() {
    let dir = std::env::temp_dir().join(format!("qdash-news-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let up = upstream();
    let r = rig(&up, Store::new(&dir)).await;
    let of = |n: &News, side: Side| {
        let l = match side {
            Side::Domestic => &n.domestic,
            Side::World => &n.world,
        };
        l.iter().filter(|i| i.source == "Dân trí").count()
    };
    let before = value(&r);
    assert!(of(&before, Side::World) > 0);
    drop(r);
    let up = upstream();
    for f in FILES.iter().filter(|f| f.publisher == "Dân trí") {
        up.set(f.name, Page::status(503));
    }
    let r = rig(&up, Store::new(&dir)).await;
    let after = value(&r);
    for side in [Side::Domestic, Side::World] {
        assert_eq!(of(&after, side), of(&before, side));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn never_a_good_read_is_empty() {
    let up = Upstream::default();
    let r = rig(&up, Store::in_memory()).await;
    assert_eq!(r.slot.snapshot().state, State::Empty);
}
