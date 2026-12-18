//! The front door v2 (R1-14; C1–C9, B5, A10, A16): the example config's
//! apps under the locale group names ("QHome", "Tiện ích" / "Utilities")
//! with short names, embedded logos, the subtitle in the tooltip and the
//! about box; the five AI links (B5); C7 and C9 checked at their health
//! URLs; a bookmark logo (Perplexity) on a door tile; the island's tooltip
//! pattern; the page's one-line legend and its popover.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash::views::{self, Inputs};
use qdash_config::{Config, Lang};
use qdash_data::clock::{SystemClock, Zone};
use qdash_data::health::{CheckerView, StatusView, SummaryView};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");
const FIXTURE: &str = include_str!("../../../tests/fixtures/qdash.toml");

fn load(source: &str) -> Config {
    qdash_config::load_str(source, "door-test.toml")
        .unwrap_or_else(|p| {
            panic!(
                "config loads: {:?}",
                p.iter().map(|x| x.message().to_owned()).collect::<Vec<_>>()
            )
        })
        .config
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

/// `key = value` of locales/<lang>/door.ftl.
fn word(lang: &str, key: &str) -> String {
    let path = format!(
        "{}/../../locales/{lang}/door.ftl",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("door.ftl");
    text.lines()
        .find_map(|l| l.strip_prefix(&format!("{key} = ")))
        .unwrap_or_else(|| panic!("{key} in {lang}"))
        .trim()
        .to_owned()
}

#[test]
fn example_door_has_short_names_logos_locale_groups_and_five_ai_links() {
    let config = load(EXAMPLE);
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
    for (lang, tag) in [(Lang::Vi, "vi"), (Lang::En, "en")] {
        let door = views::door::build(&inp, lang);
        let own = &door.groups[0];
        let selfhost = &door.groups[1];
        assert_eq!(
            (own.kind, own.title.as_str()),
            ("own", word(tag, "group-own").as_str())
        );
        assert_eq!(
            (selfhost.kind, selfhost.title.as_str()),
            ("selfhost", word(tag, "group-selfhost").as_str())
        );
        let apps: Vec<_> = own.tiles.iter().chain(&selfhost.tiles).collect();
        assert_eq!(apps.len(), config.apps.len(), "C1–C9");
        for (tile, app) in apps.iter().zip(&config.apps) {
            let sub = app.subtitle.get_ref().get(lang);
            // the short name on the tile; the subtitle in the tooltip and the about box
            assert_eq!(tile.name, app.name.get_ref().get(lang));
            assert!(!tile.name.contains(':'), "{}: short name", tile.name);
            assert!(tile.tooltip.starts_with(sub), "{}", tile.tooltip);
            assert!(tile.tooltip.contains(&tile.status.as_ref().unwrap().label));
            assert_eq!(tile.subtitle.as_deref(), Some(sub));
            // a real logo, served from /assets/
            let icon = tile.icon.as_deref().expect("logo");
            assert!(icon.starts_with("/assets/icons/"), "{icon}");
            assert!(!tile.about_label.is_empty());
        }
        // B5: the five AI links with their logos, then Đu đỉnh
        let links = &door.groups[2];
        assert_eq!(links.anchor.as_deref(), Some("door-ai"));
        let hosts: Vec<&str> = links
            .tiles
            .iter()
            .filter(|t| t.kind == "ai")
            .map(|t| t.href.trim_start_matches("https://").trim_end_matches('/'))
            .collect();
        assert_eq!(
            hosts,
            [
                "chatgpt.com",
                "gemini.google.com",
                "copilot.microsoft.com",
                "claude.ai",
                "grok.com"
            ]
        );
        assert!(
            links.tiles.iter().all(|t| t.icon.is_some()),
            "every AI logo"
        );
        assert_eq!(links.tiles.last().map(|t| t.kind), Some("dd"));
        // the legend: four states and a title
        assert_eq!(door.legend.len(), 4);
        assert_eq!(door.legend_title, word(tag, "legend-title"));
        // the about box links to the source code (R1-1 m5)
        let source = door.source.as_ref().expect("source link");
        assert_eq!(source.href, "https://github.com/mquan1192/qdash");
        let label = if tag == "vi" {
            "Mã nguồn qdash"
        } else {
            "qdash source code"
        };
        assert_eq!(source.label, label);
    }
}

#[test]
fn c7_and_c9_are_checked_at_their_health_urls() {
    let config = load(EXAMPLE);
    let check = |id: &str| {
        let app = config.apps.iter().find(|a| a.id.get_ref() == id).unwrap();
        app.check
            .as_ref()
            .and_then(|c| c.url.as_ref())
            .map(|u| u.get_ref().clone())
    };
    assert_eq!(
        check("astrology").as_deref(),
        Some("https://qhome.cloud/khk/api/health")
    );
    assert_eq!(
        check("law").as_deref(),
        Some("https://qhome.cloud/luat/healthz")
    );
}

#[test]
fn a_bookmark_logo_shows_on_a_door_tile_and_the_island_has_the_tooltip() {
    let source = format!(
        "{FIXTURE}\n[[bookmarks]]\nid = \"more-ai\"\ntitle = \"AI+\"\nsection = \"door\"\n\n\
         [[bookmarks.links]]\nid = \"perplexity\"\nname = \"Perplexity\"\n\
         href = \"https://www.perplexity.ai/\"\nicon = \"perplexity\"\n"
    );
    let config = load(&source);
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
    let door = views::door::build(&inp, Lang::Vi);
    let tile = door
        .groups
        .iter()
        .flat_map(|g| &g.tiles)
        .find(|t| t.id == "perplexity")
        .expect("Perplexity tile");
    let icon = tile.icon.as_deref().expect("Perplexity logo");
    // the logo itself in disk mode, its view in the sprite when embedded
    let in_sprite = icon.starts_with("/assets/icons/sprite.") && icon.ends_with(".svg#perplexity");
    assert!(
        in_sprite || icon == "/assets/icons/bookmarks/perplexity.svg",
        "{icon}"
    );
    let island = views::door::island(&inp, Lang::Vi);
    assert_eq!(island["tip"], "{sub} · {state}");
    for app in &config.apps {
        assert_eq!(
            island["subs"][app.id.get_ref()],
            app.subtitle.get_ref().get(Lang::Vi)
        );
    }
}

#[tokio::test]
async fn page_prints_the_legend_line_and_its_popover() {
    let config = Arc::new(load(EXAMPLE));
    let hub = Hub::new(
        SystemClock::shared(),
        Http::new(HttpOptions::default()),
        Store::new(&std::env::temp_dir().join("qdash-door-test-no-dir/none")),
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config.clone(), assets, hub, Hooks::default(), false).expect("state");
    let app = qdash::routes::router(state, LoadTime::default(), CspReports::default());
    for (path, lang, tag) in [("/", Lang::Vi, "vi"), ("/en/", Lang::En, "en")] {
        let response = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        let start = body.find("<section class=\"door\"").expect("door");
        let end = body[start..].find("</section>").unwrap() + start;
        let door = &body[start..end];
        assert!(door.contains(
            "<button class=\"svc-legend\" type=\"button\" popovertarget=\"door-legend\" popovertargetaction=\"show\">"
        ));
        assert!(door.contains(&format!(
            "<h3 id=\"door-legend-h\">{}</h3>",
            word(tag, "legend-title")
        )));
        assert_eq!(door.matches("class=\"svc-legend__i\"").count(), 4);
        // every tile has an about button and its popover
        let tiles = door.matches("<li class=\"tile tile--").count();
        assert_eq!(tiles, 9 + 5 + 1);
        assert_eq!(door.matches("class=\"tile__about about\"").count(), tiles);
        // the subtitle is in the tooltip, never in the tile's visible text
        for a in &config.apps {
            // the part before any character the template escapes
            let sub = a.subtitle.get_ref().get(lang).split('&').next().unwrap();
            let name = a.name.get_ref().get(lang);
            assert!(door.contains(&format!("title=\"{sub}")), "{path}: {sub}");
            assert!(door.contains(&format!("<span class=\"tile__name\">{name}</span>")));
        }
    }
}
