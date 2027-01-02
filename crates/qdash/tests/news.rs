//! The news group (R1-13; contract D1, D2): `/api/news?lang=` text (row
//! slots, "Cập nhật lúc HH:MM", publisher and time), both lists aged from
//! the feed's time, and the page: one live card per list, every slot
//! printed, the `</script>` headline as text, `lang="vi"` on `/en/`, the
//! "Mở …" links, the empty state. Seeded data, a fixed clock; nothing is
//! fetched.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_config::Config;
use qdash_data::clock::FakeClock;
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use serde_json::Value;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");
/// The seed's instant (`tests/fixtures/seed/fresh`); the feed is from
/// 03:01:07Z, 11 minutes before.
const NOW: &str = "2026-12-17T03:12:00Z";
const STALE: &str = "2026-12-17T05:12:00Z";
const EXPIRED: &str = "2026-12-18T04:12:00Z";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn app_with(at: &str, seed: Option<&str>) -> Router {
    app_from(EXAMPLE, at, seed)
}

fn app_from(toml: &str, at: &str, seed: Option<&str>) -> Router {
    let config: Config = qdash_config::load_str(toml, "config/example/qdash.toml")
        .expect("example config loads")
        .config;
    let config = Arc::new(config);
    let dir = match seed {
        Some(name) => repo().join("tests/fixtures/seed").join(name),
        None => repo().join("tests/fixtures/seed/none-such"),
    };
    let hub = Hub::new(
        FakeClock::new(at.parse().unwrap()),
        Http::new(HttpOptions::default()),
        Store::new(&dir),
        qdash_data::clock::Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

fn app(at: &str) -> Router {
    app_with(at, Some("fresh"))
}

async fn body(app: &Router, path: &str) -> (StatusCode, Vec<u8>) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    (
        status,
        to_bytes(response.into_body(), 1 << 22)
            .await
            .unwrap()
            .to_vec(),
    )
}

async fn json(app: &Router, path: &str) -> Value {
    let (status, bytes) = body(app, path).await;
    assert_eq!(status, StatusCode::OK, "{path}");
    serde_json::from_slice(&bytes).expect("json")
}

async fn html(app: &Router, path: &str) -> String {
    let (status, bytes) = body(app, path).await;
    assert_eq!(status, StatusCode::OK, "{path}");
    String::from_utf8(bytes).expect("utf-8")
}

/// The HTML of the card `news.<key>` on the news page.
fn card<'a>(page: &'a str, key: &str) -> &'a str {
    let at = page
        .find(&format!("data-k=\"{key}\" aria-labelledby=\"news-"))
        .unwrap_or_else(|| panic!("card {key}"));
    let start = page[..at].rfind("<article").expect("article");
    let end = at + page[at..].find("</article>").expect("end");
    &page[start..end]
}

/// The HTML of the overview's "Tin mới" card.
fn top(page: &str) -> &str {
    let start = page
        .find("<section class=\"card live tnews\"")
        .expect("the card");
    let end = start + page[start..].find("</section>").expect("end");
    &page[start..end]
}

#[tokio::test]
async fn schema_and_text_in_both_languages() {
    let app = app(NOW);
    let v = json(&app, "/api/news?lang=vi").await;
    assert_eq!(v["schema"], 1);
    for list in ["domestic", "world"] {
        let env = &v[list];
        assert_eq!(env["state"], "fresh", "{list}");
        assert_eq!(env["stale_after_s"], 90 * 60, "{list}");
        assert_eq!(env["expire_after_s"], 24 * 3600, "{list}");
        let items = env["value"]["items"].as_array().expect("items");
        assert_eq!(items.len(), 15, "{list}");
        for it in items {
            let keys: Vec<&str> = it.as_object().unwrap().keys().map(String::as_str).collect();
            for k in &keys {
                assert!(
                    ["title", "url", "source", "published_at"].contains(k),
                    "{list}: {k}"
                );
            }
            assert!(it["url"].as_str().unwrap().starts_with("https://"));
        }
        let text = env["text"].as_object().expect("text");
        // 15 slots × (title, link, publisher, time) + "at"
        assert_eq!(text.len(), 15 * 4 + 1, "{list}");
        assert_eq!(text["at"], "Cập nhật lúc 10:01", "{list}");
        assert_eq!(text["t0"], items[0]["title"], "{list}");
        assert_eq!(text["u0"], items[0]["url"], "{list}");
        assert_eq!(text["s0"], items[0]["source"], "{list}");
        assert_eq!(text["h0"], "09:59", "{list}");
    }
    assert_eq!(v["domestic"]["source"]["name"], "VnExpress");
    assert_eq!(v["world"]["source"]["url"], "https://news.google.com/");
    // a headline without a time has an empty time slot
    let d = &v["domestic"];
    let i = d["value"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .position(|it| it["published_at"].is_null())
        .expect("an item without a time in the seed");
    assert_eq!(d["text"][format!("h{i}")], "");
    let en = json(&app, "/api/news?lang=en").await;
    assert_eq!(en["domestic"]["text"]["at"], "Updated at 10:01");
    // headlines stay Vietnamese in English
    assert_eq!(en["domestic"]["text"]["t0"], v["domestic"]["text"]["t0"]);
    // without ?lang= no text
    let plain = json(&app, "/api/news").await;
    assert!(plain["domestic"].get("text").is_none());
}

#[tokio::test]
async fn lists_age_with_the_feed() {
    let v = json(&app(STALE), "/api/news?lang=vi").await;
    for list in ["domestic", "world"] {
        assert_eq!(v[list]["state"], "stale", "{list}");
        assert!(v[list]["value"]["items"].is_array(), "{list}");
        assert_eq!(v[list]["text"]["at"], "Cập nhật lúc 10:01");
    }
    let v = json(&app(EXPIRED), "/api/news?lang=vi").await;
    for list in ["domestic", "world"] {
        assert_eq!(v[list]["state"], "expired", "{list}");
        assert!(v[list]["value"].is_null(), "{list}");
        assert_eq!(v[list]["text"], serde_json::json!({}), "{list}");
    }
    // the next day, the update time carries its date
    let v = json(&app("2026-12-17T17:30:00Z"), "/api/news?lang=vi").await;
    assert_eq!(v["domestic"]["text"]["at"], "Cập nhật lúc 10:01, 17/12");
    assert_eq!(v["domestic"]["text"]["h0"], "17/12");
}

#[tokio::test]
async fn page_prints_two_live_cards_with_every_slot() {
    let page = html(&app(NOW), "/").await;
    assert!(!page.contains("Tin trong nước và thế giới sẽ hiện ở đây."));
    for (key, title, open) in [
        ("domestic", "Trong nước", "Mở VnExpress"),
        ("world", "Thế giới", "Mở Google News"),
    ] {
        let c = card(&page, key);
        assert!(c.contains("data-qd=\"news\""), "{key}");
        assert!(c.contains("data-state=\"fresh\""), "{key}");
        assert!(c.contains(&format!(">{title}</h3>")), "{key}");
        assert_eq!(c.matches("<li").count(), 15, "{key}: every slot");
        assert_eq!(c.matches("<li hidden").count(), 0, "{key}");
        assert!(c.contains("lang=\"vi\""), "{key}");
        assert!(c.contains(open), "{key}");
        assert!(c.contains("Cập nhật lúc 10:01"), "{key}");
        assert!(c.contains("Thử lại"), "{key}");
        // five placeholder bars
        let skel = &c[c.find("news__skel").unwrap()..];
        assert_eq!(
            skel[..skel.find("</div>").unwrap()]
                .matches("<i></i>")
                .count(),
            5
        );
        // the fold button (15 > 5) and the about box
        assert!(c.contains("aria-controls=\"news-"), "{key}");
        assert!(!c.contains("aria-controls=\"news-domestic-l\" hidden"));
        assert!(c.contains(&format!("popovertarget=\"about-news-{key}\"")));
        // links: http(s) only
        for href in c.split("href=\"").skip(1) {
            let href = &href[..href.find('"').unwrap()];
            assert!(
                href.starts_with("https://")
                    || href.starts_with("http://")
                    || href.starts_with('#'),
                "{key}: {href}"
            );
        }
    }
}

/// The overview's card (plan of the 1.10.0 audit, C7): the three latest
/// domestic headlines with the same `text` keys as the news page's card, a
/// link to that page, the state and the age of the same source.
#[tokio::test]
async fn the_overview_has_the_three_latest_headlines() {
    let page = html(&app(NOW), "/").await;
    let c = top(&page);
    assert!(c.contains(">Tin mới</h2>"));
    assert!(c.contains("<a class=\"lnk\" href=\"#news\">Xem tất cả</a>"));
    assert!(c.contains("data-qd=\"news\" data-qd-src=\"news.domestic\" data-state=\"fresh\""));
    assert_eq!(c.matches("<li").count(), 3);
    assert_eq!(c.matches("<li hidden").count(), 0);
    let full = card(&page, "domestic");
    for i in 0..3 {
        for k in ["t", "u", "s", "h"] {
            let key = format!("data-qd-text=\"{k}{i}\">");
            let val = |html: &str| {
                let at = html.find(&key).expect("key") + key.len();
                html[at..at + html[at..].find('<').unwrap()].to_owned()
            };
            assert_eq!(val(c), val(full), "{key}");
        }
    }
    let en = html(&app(NOW), "/en/").await;
    let c = top(&en);
    assert!(c.contains(">Latest news</h2>") && c.contains(">See all</a>"));
    assert!(c.contains("<ol class=\"news__list\" lang=\"vi\""));
    // no data: three hidden rows, the state of the source
    let empty = html(&app_with(NOW, None), "/").await;
    let c = top(&empty);
    assert!(c.contains("data-state=\"pending\""));
    assert_eq!(c.matches("<li hidden").count(), 3);
}

#[tokio::test]
async fn the_script_headline_is_text() {
    let page = html(&app(NOW), "/").await;
    let c = card(&page, "domestic");
    // Askama writes numeric references: &#60; for <, &#62; for >
    assert!(
        c.contains(
            "Tiêu đề mẫu có &#60;/script&#62;&#60;b&#62;thẻ&#60;/b&#62; &#38; &#34;ngoặc kép&#34;"
        ),
        "escaped"
    );
    assert!(!c.contains("</script>"));
    assert!(!c.contains("<b>"));
    // the whole page has exactly its own script elements
    let opened = page.matches("<script").count();
    assert_eq!(page.matches("</script>").count(), opened);
}

#[tokio::test]
async fn english_page_keeps_vietnamese_headlines() {
    let page = html(&app(NOW), "/en/").await;
    let c = card(&page, "domestic");
    assert!(c.contains(">Domestic</h3>"));
    assert!(c.contains("<ol class=\"news__list\" id=\"news-domestic-l\" lang=\"vi\""));
    assert!(c.contains("Tiêu đề mẫu trong-nuoc số 1"));
    assert!(c.contains("Updated at 10:01"));
    assert!(c.contains("Open VnExpress"));
    assert!(card(&page, "world").contains(">World</h3>"));
}

#[tokio::test]
async fn states_at_render() {
    let stale = html(&app(STALE), "/").await;
    assert!(card(&stale, "domestic").contains("data-state=\"stale\""));
    let expired = html(&app(EXPIRED), "/").await;
    let c = card(&expired, "domestic");
    assert!(c.contains("data-state=\"expired\""));
    assert_eq!(c.matches("<li hidden").count(), 15, "no headline shows");
    assert!(c.contains("Chưa có tin."));
    assert!(c.contains("href=\"https://vnexpress.net/\""));
    let empty = html(&app_with(NOW, None), "/").await;
    let c = card(&empty, "world");
    assert!(c.contains("data-state=\"pending\""));
    assert!(c.contains("aria-busy=\"true\""));
    assert_eq!(c.matches("<li hidden").count(), 15);
}

#[tokio::test]
async fn island_names_the_endpoint() {
    let page = html(&app(NOW), "/en/").await;
    assert!(page.contains("\"news\":{\"every_s\":300,\"less\":\"Show less\",\"more\":\"Show more\",\"url\":\"/api/news?lang=en\"}"));
}

/// Without a `news` source the page has no news group (not a bare heading)
/// and the header has no "Tin" link to it.
#[tokio::test]
async fn no_news_source_no_group() {
    let start = EXAMPLE.find("[sources.news]").expect("news source");
    let end = start + EXAMPLE[start..].find("\n\n").expect("block end");
    let toml = format!("{}{}", &EXAMPLE[..start], &EXAMPLE[end..]);
    for path in ["/", "/en/"] {
        let page = html(&app_from(&toml, NOW, Some("fresh")), path).await;
        assert!(!page.contains("id=\"news\""), "{path}: no news group");
        assert!(!page.contains("#news\""), "{path}: no link to it");
        assert!(!page.contains("tnews"), "{path}: no card on the overview");
        let with = html(&app(NOW), path).await;
        assert!(
            with.contains("id=\"news\""),
            "{path}: the group with the source"
        );
        assert!(with.contains("#news\""), "{path}: the link with the source");
    }
}
