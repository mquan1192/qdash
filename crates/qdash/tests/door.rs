//! The apps card and the Shortcut zone (R1-14; layout v3, owner
//! 18/12/2026; C1–C9, B5, B6, A10, A16): the example config's apps under
//! the locale group names ("QHome", "Tiện ích" / "Utilities") with short
//! names, embedded logos, the hint (the old site's description) as the
//! tooltip and the subtitle in the about box; no dot and no "i" on a tile;
//! the five AI links (B5) and the three brokers (B6) as named Shortcut
//! tiles, the tool links logo-only; C7 and C9 checked at their health
//! URLs; a bookmark logo (Perplexity) on a Shortcut tile; the legend in
//! the apps card's about box.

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
fn tile_kind(app: &qdash_config::model::App) -> &'static str {
    match app.kind {
        qdash_config::model::AppKind::Own => "own",
        qdash_config::model::AppKind::Selfhost => "selfhost",
    }
}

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
fn example_apps_and_shortcut_have_short_names_logos_hints_and_links() {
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
        assert_eq!(apps.len(), config.apps.len(), "C1–C10");
        assert_eq!(door.groups.len(), 2, "the apps card holds the apps only");
        for (tile, app) in apps.iter().zip(&config.apps) {
            let sub = app.subtitle.get_ref().get(lang);
            // the short name on the tile; the hint in the tooltip, the
            // subtitle in the about box
            assert_eq!(tile.name, app.name.get_ref().get(lang));
            assert!(!tile.name.contains(':'), "{}: short name", tile.name);
            let hint = app.hint.as_ref().expect("example hint").get_ref().get(lang);
            assert_eq!(tile.hint.as_deref(), Some(hint));
            assert_eq!(tile.subtitle.as_deref(), Some(sub));
            // the full description of the large tooltip, in the page's
            // language, with the group's badge (owner, 21/12/2026)
            let tip = tile.tip.as_ref().expect("example tip");
            let want = app.tip.as_ref().unwrap();
            assert_eq!(tip.title, want.title.get_ref().get(lang));
            let badge = if tile_kind(app) == "own" {
                word(tag, "tip-badge-own")
            } else {
                word(tag, "tip-badge-selfhost")
            };
            assert_eq!(tip.badge, badge);
            assert_eq!(
                tip.lede.as_deref(),
                want.lede.as_ref().map(|t| t.get_ref().get(lang))
            );
            assert_eq!(tip.items.len(), want.items.len());
            for (line, item) in tip.items.iter().zip(&want.items) {
                assert_eq!(line.label, item.label.get_ref().get(lang));
                assert_eq!(line.text, item.text.get_ref().get(lang));
            }
            assert!(tile.status.is_some());
            // a real logo, served from /assets/
            let icon = tile.icon.as_deref().expect("logo");
            assert!(icon.starts_with("/assets/icons/"), "{icon}");
        }
        // Kế Hoạch: the dark icon, on the plate at the others' size (owner,
        // 19/12/2026), not filling the tile
        let plans = apps.iter().find(|t| t.id == "plans").expect("plans");
        assert!(plans.icon.as_deref().unwrap().contains("qtask-dark"));
        assert_eq!(plans.icon_class, "");
        // B5, B6: the Shortcut zone, AI links and brokers named, tools logo-only
        let sc = views::shortcut::build(&inp, lang);
        let ai = &sc.named[0];
        assert_eq!(ai.anchor.as_deref(), Some("sc-ai"));
        let hosts: Vec<&str> = ai
            .tiles
            .iter()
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
        assert!(ai.tiles.iter().all(|t| t.icon.is_some()), "every AI logo");
        assert!(
            ai.tiles.iter().all(|t| t.status.is_none()),
            "no status on a link"
        );
        let brokers = &sc.named[1];
        let names: Vec<&str> = brokers.tiles.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["VPBS", "VCBS", "VPS"]);
        // their own logos (vnlogos, owner 19/12/2026), drawn as wordmarks
        assert!(
            brokers
                .tiles
                .iter()
                .all(|t| t.icon.is_some() && t.icon_class.starts_with("wordmark")),
            "every broker logo"
        );
        let tools = &sc.icons[0];
        assert_eq!(tools.id, "tools");
        let github = tools
            .items
            .iter()
            .find(|l| l.id == "github")
            .expect("GitHub");
        assert_eq!(github.href, "https://github.com/mquan1192");
        assert!(
            tools.items.iter().all(|l| l.icon.is_some()),
            "every tool logo"
        );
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
        Some("https://qmystic.qhome.cloud/healthz")
    );
    assert_eq!(
        check("law").as_deref(),
        Some("https://qlaw.qhome.cloud/healthz")
    );
}

#[test]
fn a_bookmark_logo_shows_on_a_shortcut_tile_and_the_island_keeps_the_words() {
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
    let sc = views::shortcut::build(&inp, Lang::Vi);
    let tile = sc
        .named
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
    // the island keeps the status words, no tooltip pattern (the tooltip
    // is the hint, printed by the server)
    let island = views::door::island(&inp, Lang::Vi);
    assert!(island.get("tip").is_none());
    assert_eq!(island["state"]["up"], word("vi", "status-up"));
    // a fixture app without a hint falls back to its subtitle
    let door = views::door::build(&inp, Lang::Vi);
    for (tile, app) in door.groups.iter().flat_map(|g| &g.tiles).zip(&config.apps) {
        let want = app
            .hint
            .as_ref()
            .unwrap_or(&app.subtitle)
            .get_ref()
            .get(Lang::Vi);
        assert_eq!(tile.hint.as_deref(), Some(want));
    }
}

#[tokio::test]
async fn page_prints_tiles_with_tooltips_and_the_legend_in_the_about_box() {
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
        let start = body.find("<section class=\"door\"").expect("apps card");
        let end = body[start..].find("<section class=\"sc\"").unwrap() + start;
        let door = &body[start..end];
        // no summary line, no legend line: the legend is in the about box
        assert!(!door.contains("svc-sum"));
        assert!(!door.contains("svc-legend"));
        assert!(door.contains("popovertarget=\"about-door\""));
        assert!(door.contains(&format!(
            "<h4 class=\"pop__h\">{}</h4>",
            word(tag, "legend-title")
        )));
        assert_eq!(
            door.matches("<li data-state=").count(),
            4,
            "four legend rows"
        );
        // ten app tiles, no dot and no "i" on a tile, a badge on the icon
        let tiles = door.matches("<li class=\"tile tile--app\"").count();
        assert_eq!(tiles, 10);
        assert_eq!(door.matches("class=\"tile__badge mark\"").count(), tiles);
        assert!(!door.contains("tile__about"));
        // the full description (every app of the example has one) is the
        // tooltip and the link's description: the title line with the
        // group's badge, then the lede, the list with bold labels, the note
        for a in &config.apps {
            let id = a.id.get_ref();
            let tip = a.tip.as_ref().expect("example tip");
            let title = tip.title.get_ref().get(lang);
            let name = a.name.get_ref().get(lang);
            let badge = word(tag, &format!("tip-badge-{}", tile_kind(a)));
            assert!(
                door.contains(&format!("aria-describedby=\"tip-{id}\"")),
                "{path}: {id}"
            );
            assert!(
                door.contains(&format!("<div class=\"tip tip--rich\" id=\"tip-{id}\" role=\"tooltip\"><div class=\"tip__rich\"><p class=\"tip__h\"><b class=\"tip__title\">{title}</b><span class=\"tip__badge\" aria-hidden=\"true\">{badge}</span></p>")),
                "{path}: {title}"
            );
            for item in &tip.items {
                let label = item.label.get_ref().get(lang);
                assert!(
                    door.contains(&format!("<li><b>{label}:</b> ")),
                    "{path}: {label}"
                );
            }
            if let Some(note) = &tip.note {
                let note = note.get_ref().get(lang);
                assert!(
                    door.contains(&format!("<p class=\"tip__note\">{note}</p>")),
                    "{path}: {note}"
                );
            }
            assert!(door.contains(&format!("<span class=\"tile__name\">{name}</span>")));
        }
        // the Shortcut zone: the named tiles
        let sc_start = end;
        let sc_end = body[sc_start..].find("</section>").unwrap() + sc_start;
        let named = &body[sc_start..sc_end];
        assert_eq!(
            named.matches("<li class=\"tile tile--link\"").count(),
            5 + 3
        );
        assert!(!named.contains("class=\"about"));
        // the logo-only tools, a card of their own (components/tools.html)
        let at = body
            .find("<section class=\"sc sc--tools\"")
            .expect("tools card");
        let sc = &body[at..body[at..].find("</section>").unwrap() + at];
        assert_eq!(sc.matches("<li class=\"sc__i\">").count(), 9);
        // QKit is the one long card: the name beside its logo
        assert_eq!(sc.matches("sc__a--wide").count(), 1);
        assert!(sc.contains("<span class=\"tip tip--about\" id=\"tip-qkit\" role=\"tooltip\">"));
        assert!(sc.contains("<span class=\"sc__n\" aria-hidden=\"true\">QKit</span>"));
        assert!(sc.contains("href=\"https://github.com/mquan1192\""));
        assert!(!sc.contains("class=\"about"));
    }
}
