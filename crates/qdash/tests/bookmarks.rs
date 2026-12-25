//! Bookmarks in the Shortcut zone (R1-16; layout v3, owner 18/12/2026):
//! the 60-link fixture (tests/fixtures/bookmarks.toml after
//! tests/fixtures/qdash.toml) loads clean; the view keeps category order,
//! names in both languages, logos before the shared icons and the initial
//! for a link without one; the `door` and `markets` categories become named
//! tiles; the page prints every other link logo-only (name as aria-label
//! and tooltip, no visible name), no status, and no image outside
//! `'self'`.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash::views::{self, Inputs};
use qdash_config::model::Section;
use qdash_config::{Config, Lang};
use qdash_data::clock::{SystemClock, Zone};
use qdash_data::health::{CheckerView, StatusView, SummaryView};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const FIXTURE: &str = include_str!("../../../tests/fixtures/qdash.toml");
const BOOKMARKS: &str = include_str!("../../../tests/fixtures/bookmarks.toml");

/// `url` draws `icons/<file>.svg`: the file itself in disk mode, its view
/// in the sprite when the assets are embedded (R2-01).
fn is_icon(url: &str, file: &str) -> bool {
    if qdash::assets::EMBEDDED {
        let stem = file.rsplit('/').next().unwrap();
        url.starts_with("/assets/icons/sprite.") && url.ends_with(&format!(".svg#{stem}"))
    } else {
        url == format!("/assets/icons/{file}.svg")
    }
}

fn config() -> Config {
    let source = format!("{FIXTURE}\n{BOOKMARKS}\n");
    let loaded = qdash_config::load_str(&source, "fixture+bookmarks.toml").unwrap_or_else(|p| {
        panic!(
            "fixture loads: {:?}",
            p.iter().map(|x| x.message().to_owned()).collect::<Vec<_>>()
        )
    });
    let warnings: Vec<&str> = loaded.warnings.iter().map(|w| w.message()).collect();
    assert!(
        !warnings.iter().any(|w| w.contains("bm-")),
        "bookmarks fixture warnings: {warnings:?}"
    );
    loaded.config
}

fn status() -> StatusView {
    StatusView {
        schema: 1,
        generated_at: String::new(),
        checker: CheckerView {
            state: "ok",
            interval_s: 60,
            stale_after_s: 150,
        },
        summary: SummaryView::default(),
        services: Vec::new(),
    }
}

#[test]
fn fixture_has_60_links_in_8_categories() {
    let cfg = config();
    let cats: Vec<_> = cfg
        .bookmarks
        .iter()
        .filter(|b| b.section == Section::Bookmarks && b.id.get_ref().starts_with("bm-"))
        .collect();
    assert_eq!(cats.len(), 8);
    assert_eq!(cats.iter().map(|c| c.links.len()).sum::<usize>(), 60);
    for cat in &cats {
        for link in &cat.links {
            assert!(
                link.href.get_ref().starts_with("https://"),
                "{}",
                link.href.get_ref()
            );
            if let Some(icon) = &link.icon {
                assert!(
                    !icon.get_ref().contains("://"),
                    "fixture icons are embedded names"
                );
            }
        }
    }
}

#[test]
fn view_keeps_order_names_logos_and_initials() {
    let config = config();
    let i18n = qdash::state::i18n().expect("locales");
    let assets = qdash::assets::load().expect("assets");
    let status = status();
    let inp = Inputs {
        config: &config,
        i18n: &i18n,
        assets: &assets,
        status: &status,
        sources: &Default::default(),
        now: 1_797_477_120,
    };
    for (lang, title, news) in [
        (Lang::Vi, "Lối tắt", "Tin tức"),
        (Lang::En, "Shortcuts", "News"),
    ] {
        let sc = views::shortcut::build(&inp, lang);
        assert_eq!(sc.title, title);
        // named tiles: the door's AI links, then the markets' brokers
        let named: Vec<&str> = sc
            .named
            .iter()
            .map(|g| g.anchor.as_deref().unwrap())
            .collect();
        assert_eq!(named, ["sc-ai", "sc-brokers"]);
        let ids: Vec<&str> = sc.icons.iter().map(|g| g.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "family",
                "bm-ai",
                "bm-brokers",
                "bm-news",
                "bm-tools",
                "bm-prices",
                "bm-weather",
                "bm-learn",
                "bm-media"
            ]
        );
        assert_eq!(sc.icons[3].title, news);
        let ai = &sc.icons[1];
        let perplexity = ai.items.iter().find(|l| l.name == "Perplexity").unwrap();
        let url = perplexity.icon.as_deref().expect("perplexity logo");
        assert!(is_icon(url, "bookmarks/perplexity"), "{url}");
        let chatgpt = ai.items.iter().find(|l| l.name == "ChatGPT").unwrap();
        let url = chatgpt.icon.as_deref().unwrap();
        assert!(is_icon(url, "openai"), "{url}");
        let deepseek = ai.items.iter().find(|l| l.name == "DeepSeek").unwrap();
        assert_eq!(deepseek.icon, None);
        assert_eq!(deepseek.initial, "D");
    }
    // the brokers (section = "markets") still come through the same rows
    let markets = views::bookmarks::link_groups(&inp, Lang::Vi, Section::Markets);
    assert_eq!(markets.len(), 1);
    assert_eq!(markets[0].id, "brokers");
}

fn app(config: Config) -> axum::Router {
    let config = Arc::new(config);
    let hub = Hub::new(
        SystemClock::shared(),
        Http::new(HttpOptions::default()),
        Store::new(&std::env::temp_dir().join("qdash-bookmarks-test-no-dir/none")),
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

async fn page(app: &axum::Router, path: &str) -> String {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

/// The tools card (`<section id="tools">`, components/tools.html) of a page.
fn section(body: &str) -> &str {
    let start = body
        .find("<section class=\"sc sc--tools\" id=\"tools\"")
        .expect("tools card");
    let end = body[start..].find("</section>").expect("section end") + start;
    &body[start..end]
}

#[tokio::test]
async fn page_prints_every_link_logo_only_with_its_name_as_tooltip() {
    let app = app(config());
    for path in ["/", "/en/"] {
        let body = page(&app, path).await;
        let s = section(&body);
        assert_eq!(
            s.matches("class=\"sc__a press\"").count(),
            61,
            "{path}: links"
        );
        // logo-only: the name is the accessible name and the tooltip
        assert_eq!(
            s.matches("<span class=\"tip\" aria-hidden=\"true\"><span class=\"tip__t\">")
                .count(),
            61
        );
        assert_eq!(
            s.matches("<img class=\"").count() - s.matches("<li class=\"tile").count()
                + s.matches("<span class=\"sc__initial\" aria-hidden=\"true\">")
                    .count(),
            61
        );
        assert!(s.contains("aria-label=\"Perplexity\""));
        assert!(s.contains("<span class=\"sc__initial\" aria-hidden=\"true\">D</span>"));
        assert!(
            !s.contains("data-state") && !s.contains("class=\"about"),
            "no status and no about button in Shortcut"
        );
        assert!(s.contains("data-qd=\"tips\""));
        // every image from the page's own origin
        for src in s.split("src=\"").skip(1) {
            assert!(
                src.starts_with("/assets/icons/"),
                "{path}: {}",
                &src[..40.min(src.len())]
            );
        }
    }
}

#[tokio::test]
async fn the_fixture_alone_has_one_logo_row() {
    let config = qdash_config::load_str(FIXTURE, "tests/fixtures/qdash.toml")
        .expect("fixture loads")
        .config;
    let body = page(&app(config), "/").await;
    let s = section(&body);
    assert_eq!(s.matches("class=\"sc__a press\"").count(), 1);
    assert_eq!(s.matches("class=\"sc__icons\"").count(), 1);
}

// Owner, 25/12/2026: a press on any app or shortcut logo opens a new tab.
#[tokio::test]
async fn every_app_and_shortcut_link_opens_in_a_new_tab() {
    let app = app(config());
    for path in ["/", "/en/"] {
        let body = page(&app, path).await;
        let mut seen = 0;
        for tag in body.split("<a ").skip(1) {
            let tag = &tag[..tag.find('>').expect("a closed tag")];
            if tag.contains("class=\"tile__link press\"") || tag.contains("class=\"sc__a") {
                assert!(
                    tag.contains("target=\"_blank\" rel=\"noopener\""),
                    "{path}: {tag}"
                );
                seen += 1;
            }
        }
        assert!(seen > 61, "{path}: only {seen} links checked");
        // the "open" link of an app's about box
        for about in body.split("<div class=\"pop\" id=\"about-").skip(1) {
            let about = &about[..about.find("</div>").expect("a closed box")];
            if let Some(at) = about.find("<a class=\"lnk\" href=") {
                let tag = &about[at..at + about[at..].find('>').expect("a closed tag")];
                assert!(tag.contains("target=\"_blank\""), "{path}: {tag}");
            }
        }
    }
}
