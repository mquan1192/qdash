//! Header and controls (R1-15): the one Google search form (owner, 18/12/2026:
//! no engine picker, even when the config lists more engines) and the CSP
//! `form-action` that follows it; the jump bar's five targets; the Auto theme
//! label; the control sheet's actions; the mascot by lunar year through the
//! Today view.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use qdash::state::{AppState, Hooks};
use qdash::views::{self, Inputs, Moment};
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
const GOOGLE: &str =
    r#"{ id = "google", name = "Google", action = "https://www.google.com/search", param = "q" },"#;

/// The browser-test config, with a second engine after Google when `two`.
fn config(two: bool) -> Config {
    assert!(FIXTURE.contains(GOOGLE), "fixture lists Google");
    let source = if two {
        FIXTURE.replacen(
            GOOGLE,
            &format!(
                "{GOOGLE}\n    {{ id = \"ddg\", name = \"DuckDuckGo\", action = \"https://duckduckgo.com/\", param = \"q\" }},"
            ),
            1,
        )
    } else {
        FIXTURE.to_owned()
    };
    let mut config = qdash_config::load_str(&source, "tests/fixtures/qdash.toml")
        .expect("fixture loads")
        .config;
    config.mascot.show = true; // off by default since 1.8.0
    config
}

async fn get(cfg: Config, path: &str) -> (String, String) {
    let http = Http::new(HttpOptions::default());
    let store = Store::new(&std::env::temp_dir().join("qdash-chrome-test-no-dir/none"));
    let zone = Zone::from_minutes(cfg.utc_offset_minutes());
    let hub = Hub::new(SystemClock::shared(), http, store, zone);
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(Arc::new(cfg), assets, hub, Hooks::default(), false).expect("state");
    let app = qdash::routes::router(state, LoadTime::default(), CspReports::default());
    let res = app
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let csp = res
        .headers()
        .get("content-security-policy")
        .expect("CSP")
        .to_str()
        .unwrap()
        .to_owned();
    let body = to_bytes(res.into_body(), 1 << 22).await.unwrap();
    (String::from_utf8(body.to_vec()).unwrap(), csp)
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

#[tokio::test]
async fn one_google_form_and_form_action_follows_it() {
    for two in [false, true] {
        let cfg = config(two);
        assert_eq!(cfg.site.search.len(), if two { 2 } else { 1 });
        assert_eq!(cfg.form_origins(), ["https://www.google.com"]);
        for (path, title) in [("/", "Tìm trên Google"), ("/en/", "Search Google")] {
            let (html, csp) = get(cfg.clone(), path).await;
            assert!(
                csp.contains("form-action 'self' https://www.google.com;"),
                "{csp}"
            );
            assert!(!csp.contains("duckduckgo"), "{csp}");
            assert_eq!(html.matches("role=\"search\"").count(), 1, "{path}");
            assert!(html.contains(
                "<form class=\"srch__form\" action=\"https://www.google.com/search\" method=\"get\" target=\"_blank\" rel=\"noopener noreferrer\" role=\"search\">"
            ));
            assert!(html.contains("type=\"search\" name=\"q\""));
            assert!(html.contains(&format!("aria-label=\"{title}\"")), "{path}");
            assert!(!html.contains("duckduckgo"), "no picker, no second engine");
            // three openers (header chip, phone bar, control sheet) and one closer
            assert_eq!(html.matches("popovertarget=\"qd-search\"").count(), 4);
            assert_eq!(
                html.matches("popovertarget=\"qd-search\" popovertargetaction=\"hide\"")
                    .count(),
                1
            );
        }
    }
}

#[tokio::test]
async fn no_engine_no_search() {
    let source = FIXTURE.replacen(GOOGLE, "", 1);
    let cfg = qdash_config::load_str(&source, "no-search.toml")
        .expect("loads")
        .config;
    assert!(cfg.form_origins().is_empty());
    let (html, csp) = get(cfg, "/").await;
    assert!(csp.contains("form-action 'self';"), "{csp}");
    assert!(!html.contains("qd-search"));
}

#[tokio::test]
async fn header_jump_bar_theme_label_and_sheet() {
    let (html, _) = get(config(false), "/").await;
    // jump bar (layout v3, owner 18/12/2026): the four pages, in order
    // (owner 19/12/2026: the calendar before the markets)
    let nav = &html[html.find("data-qd=\"jump\"").unwrap()..];
    let nav = &nav[..nav.find("</nav>").unwrap()];
    let links: Vec<&str> = nav
        .split("<a href=\"")
        .skip(1)
        .map(|s| &s[..s.find('"').unwrap()])
        .collect();
    assert_eq!(links, ["/#overview", "/#calendar", "/#markets", "/#news"]);
    assert_eq!(html.matches("<section class=\"pg").count(), 4, "four pages");
    let mut last = 0;
    for id in ["overview", "calendar", "markets", "news"] {
        let at = html.find(&format!(" id=\"{id}\"")).expect(id);
        let open = html[..at].rfind('<').unwrap();
        assert!(
            html[open..at].starts_with("<section class=\"pg"),
            "page {id}"
        );
        assert!(at > last, "page {id} in page order");
        last = at;
    }
    for word in ["Tổng quan", "Lịch &#38; Thời tiết", "Thị trường", "Tin tức"] {
        assert!(nav.contains(&format!("<span>{word}</span>")), "{word}");
    }
    assert!(nav.contains("aria-label=\"Mở tìm kiếm\""));
    // Auto theme: "Tự động, theo mặt trời ở TP.HCM" as one accessible name
    assert!(html.contains("aria-label=\"Tự động, theo mặt trời ở TP.HCM\""));
    // control sheet: mascot switch, refresh as a form to the page, back to top
    assert!(html.contains("data-qd=\"mascot\""));
    assert!(
        html.contains(
            "<form class=\"sheet__form\" action=\"/\" method=\"get\" data-act=\"refresh\">"
        )
    );
    assert!(html.contains("Làm mới dữ liệu"));
    assert!(html.contains("<a class=\"row row--act\" href=\"#top\" data-act=\"top\">"));
    assert!(html.contains("Lên đầu trang"));

    let (en, _) = get(config(false), "/en/").await;
    assert!(en.contains("aria-label=\"Auto, by the sun in Ho Chi Minh City\""));
    for word in [
        "Overview",
        "Apps",
        "AI",
        "Markets",
        "News",
        "Refresh data",
        "Back to top",
        "Mascot",
    ] {
        assert!(en.contains(word), "{word}");
    }
}

/// A13: the Today card shows the horse until 5/2/2027 and the goat from Tết
/// Đinh Mùi, 6/2/2027 (UTC+07:00).
#[test]
fn mascot_changes_at_tet_not_on_new_year() {
    let cfg = config(false);
    let i18n = qdash::state::i18n().expect("locales");
    let assets = qdash::assets::load().expect("assets");
    let status = status();
    let at = |instant: &str| {
        let now = instant.parse::<jiff::Timestamp>().unwrap().as_second();
        let inp = Inputs {
            config: &cfg,
            i18n: &i18n,
            assets: &assets,
            status: &status,
            sources: &Default::default(),
            now,
        };
        let moment = Moment::new(&cfg, now);
        views::mascot::build(&inp, Lang::Vi, &moment)
            .art
            .expect("a mascot")
    };
    for (instant, animal) in [
        ("2027-01-01T03:00:00Z", "mascot-ngo"),
        ("2027-02-05T16:59:00Z", "mascot-ngo"),
        ("2027-02-05T17:00:00Z", "mascot-mui"),
        ("2027-02-06T03:00:00Z", "mascot-mui"),
    ] {
        let art = at(instant);
        assert!(art.contains(animal), "{instant}: {art}");
    }
}

/// R2-2 m17: while an app has no first check yet the header chip does not
/// give a count ("1/9" reads as eight apps down); once every app has been
/// checked it does.
#[test]
fn chip_says_checking_until_the_first_round_is_complete() {
    let cfg = config(false);
    let i18n = qdash::state::i18n().expect("locales");
    let assets = qdash::assets::load().expect("assets");
    let mut st = status();
    st.summary.total = 9;
    st.summary.up = 1;
    st.summary.unknown = 8;
    for (state, long, short) in [
        ("starting", "Dịch vụ: đang kiểm tra…", "–/–"),
        ("ok", "Dịch vụ: 1/9 đang chạy", "1/9"),
    ] {
        st.checker.state = state;
        let inp = Inputs {
            config: &cfg,
            i18n: &i18n,
            assets: &assets,
            status: &st,
            sources: &Default::default(),
            now: 0,
        };
        let chip = views::chrome::build(&inp, Lang::Vi).chip;
        assert_eq!(
            (chip.long.as_str(), chip.short.as_str()),
            (long, short),
            "{state}"
        );
    }
    st.checker.state = "starting";
    let inp = Inputs {
        config: &cfg,
        i18n: &i18n,
        assets: &assets,
        status: &st,
        sources: &Default::default(),
        now: 0,
    };
    let chip = views::chrome::build(&inp, Lang::En).chip;
    assert_eq!(chip.long, "Services: checking…");
}
