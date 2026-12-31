//! Footer, head assets and the 404 page (R1-17; contract rows A9, A17,
//! "C icons", "404"): the fixed-name icons and the manifest with their type
//! and cache time, the head lines, the footer's facts and links (the version
//! links to the README, owner 18/12/2026), the donate popover with both
//! images lazy, no image outside 'self' but the donate pictures, and the
//! designed 404 in both languages with a link to each group. Example config,
//! health and sources held; nothing is fetched.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_config::Config;
use qdash_data::clock::{SystemClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::assets::{FIXED_CACHE, NO_STORE};
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

fn config() -> Config {
    // with the example's commented reserved prefix switched on
    let text = EXAMPLE.replace("# reserved_prefixes", "reserved_prefixes");
    assert_ne!(text, EXAMPLE);
    qdash_config::load_str(&text, "config/example/qdash.toml")
        .expect("example config loads")
        .config
}

fn app() -> (Router, AppState) {
    let config = Arc::new(config());
    let http = Http::new(HttpOptions::default());
    let store = Store::new(&std::env::temp_dir().join("qdash-footer-test-no-dir/none"));
    let zone = Zone::from_minutes(config.utc_offset_minutes());
    let hub = Hub::new(SystemClock::shared(), http, store, zone);
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    let router = qdash::routes::router(state.clone(), LoadTime::default(), CspReports::default());
    (router, state)
}

struct Reply {
    status: StatusCode,
    content_type: String,
    cache: String,
    body: Vec<u8>,
}

impl Reply {
    fn text(&self) -> &str {
        std::str::from_utf8(&self.body).expect("utf-8 body")
    }
}

async fn call(app: &Router, method: Method, path: &str) -> Reply {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned()
    };
    let (status, content_type, cache) = (
        response.status(),
        header("content-type"),
        header("cache-control"),
    );
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    Reply {
        status,
        content_type,
        cache,
        body: body.to_vec(),
    }
}

/// `Cache-Control` of a fixed-name file in this build mode: a day when the
/// assets are embedded (as released), `no-store` in disk mode.
fn fixed_cache() -> &'static str {
    if qdash::assets::EMBEDDED {
        FIXED_CACHE
    } else {
        NO_STORE
    }
}

/// Width and height of a PNG from its IHDR chunk.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    assert_eq!(&bytes[12..16], b"IHDR");
    let be = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
    (be(16), be(20))
}

/// The image sizes an ICO file holds (0 in the directory means 256).
fn ico_sizes(bytes: &[u8]) -> Vec<u32> {
    assert_eq!(&bytes[..4], [0, 0, 1, 0], "ICO header");
    let count = usize::from(u16::from_le_bytes([bytes[4], bytes[5]]));
    let mut sizes: Vec<u32> = (0..count)
        .map(|i| {
            let w = bytes[6 + 16 * i];
            if w == 0 { 256 } else { u32::from(w) }
        })
        .collect();
    sizes.sort_unstable();
    sizes
}

#[tokio::test]
async fn fixed_name_icons_and_the_manifest_are_served_for_a_day() {
    let (app, _) = app();
    let ico = call(&app, Method::GET, "/favicon.ico").await;
    assert_eq!(ico.status, StatusCode::OK);
    assert_eq!(ico.content_type, "image/x-icon");
    assert_eq!(ico.cache, fixed_cache());
    assert_eq!(ico_sizes(&ico.body), [16, 32, 48]);

    let touch = call(&app, Method::GET, "/apple-touch-icon.png").await;
    assert_eq!(touch.status, StatusCode::OK);
    assert_eq!(touch.content_type, "image/png");
    assert_eq!(touch.cache, fixed_cache());
    assert_eq!(png_size(&touch.body), (180, 180));

    let manifest = call(&app, Method::GET, "/manifest.webmanifest").await;
    assert_eq!(manifest.status, StatusCode::OK);
    assert_eq!(manifest.content_type, "application/manifest+json");
    assert_eq!(manifest.cache, fixed_cache());

    // the server ignores the version in the query
    let versioned = call(&app, Method::GET, "/favicon.ico?v=0123abcd").await;
    assert_eq!(versioned.status, StatusCode::OK);
    assert_eq!(versioned.body, ico.body);

    // the SVG favicon: small, a tile with its own background so that it
    // reads on a light and a dark tab bar, served like the other fixed names
    let svg = call(&app, Method::GET, "/favicon.svg").await;
    assert_eq!(svg.status, StatusCode::OK);
    assert_eq!(svg.content_type, "image/svg+xml");
    assert_eq!(svg.cache, fixed_cache());
    assert!(
        svg.body.len() < 4096,
        "favicon.svg is {} bytes",
        svg.body.len()
    );
    let text = String::from_utf8(svg.body).expect("utf-8");
    assert!(!text.contains("<script") && !text.contains("href="));

    // HEAD answers like GET
    let head = call(&app, Method::HEAD, "/favicon.ico").await;
    assert_eq!(head.status, StatusCode::OK);
    assert_eq!(head.content_type, "image/x-icon");
}

#[tokio::test]
async fn the_manifest_is_valid_and_names_only_served_icons() {
    let (app, _) = app();
    let reply = call(&app, Method::GET, "/manifest.webmanifest").await;
    let m: serde_json::Value = serde_json::from_slice(&reply.body).expect("manifest JSON");
    for key in [
        "name",
        "short_name",
        "start_url",
        "scope",
        "display",
        "lang",
    ] {
        assert!(
            m[key].as_str().is_some_and(|v| !v.is_empty()),
            "manifest: {key}"
        );
    }
    assert_eq!(m["start_url"], "/");
    assert_eq!(m["scope"], "/");
    assert!(
        ["fullscreen", "standalone", "minimal-ui", "browser"]
            .contains(&m["display"].as_str().unwrap())
    );
    for key in ["background_color", "theme_color"] {
        let c = m[key].as_str().unwrap_or_default();
        assert!(
            c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()),
            "manifest: {key} = {c:?}"
        );
    }
    let icons = m["icons"].as_array().expect("icons");
    assert!(!icons.is_empty());
    for icon in icons {
        let src = icon["src"].as_str().expect("icon src");
        assert!(src.starts_with('/') && !src.starts_with("//"), "{src}");
        let served = call(&app, Method::GET, src).await;
        assert_eq!(served.status, StatusCode::OK, "{src}");
        assert_eq!(served.content_type, icon["type"], "{src}");
        let sizes = icon["sizes"].as_str().expect("icon sizes");
        if served.content_type == "image/png" {
            let (w, h) = png_size(&served.body);
            assert_eq!(sizes, format!("{w}x{h}"), "{src}");
        } else {
            let mut listed: Vec<u32> = sizes
                .split(' ')
                .map(|s| s.split_once('x').unwrap().0.parse().unwrap())
                .collect();
            listed.sort_unstable();
            assert_eq!(listed, ico_sizes(&served.body), "{src}");
        }
    }
}

#[tokio::test]
async fn the_head_has_icons_manifest_description_and_robots() {
    let (app, state) = app();
    for (path, lang) in [
        ("/", "vi"),
        ("/en/", "en"),
        ("/nope", "vi"),
        ("/en/nope", "en"),
    ] {
        let reply = call(&app, Method::GET, path).await;
        let body = reply.text();
        let head = &body[..body.find("</head>").expect("head")];
        // the icons carry their content hash (no query in disk mode)
        let icon = |name: &str| state.assets.versioned(name);
        for line in [
            &format!(
                r#"<link rel="icon" href="{}" sizes="32x32">"#,
                icon("favicon.ico")
            ),
            &format!(
                r#"<link rel="apple-touch-icon" href="{}">"#,
                icon("apple-touch-icon.png")
            ),
            r#"<link rel="manifest" href="/manifest.webmanifest">"#,
            r#"<meta name="robots" content="noindex, nofollow">"#,
            &format!(
                r#"<link rel="icon" type="image/svg+xml" href="{}">"#,
                icon("favicon.svg")
            ),
            // Dark Reader and similar extensions leave the page alone (1.1.0
            // item 1); the colour-scheme meta stays so Chrome's auto dark
            // mode stays off
            r#"<meta name="darkreader-lock">"#,
            r#"<meta name="color-scheme" content="light dark">"#,
        ] {
            assert!(head.contains(line), "{path}: {line}");
        }
        // as printed: HTML-escaped
        let description = state
            .i18n
            .t(lang, "site-description")
            .replace('&', "&#38;")
            .replace('\'', "&#39;")
            .replace('"', "&#34;");
        assert!(!description.is_empty());
        assert!(
            head.contains(&format!(
                r#"<meta name="description" content="{description}">"#
            )),
            "{path}: description"
        );
        // Open Graph (R2-25f): one absolute image on the configured origin,
        // the page's locale, a large Twitter card.
        let config = state.config();
        let origin = config.public_origin.get_ref().trim_end_matches('/');
        let (locale, other) = if lang == "en" {
            ("en_US", "vi_VN")
        } else {
            ("vi_VN", "en_US")
        };
        for line in [
            format!(
                r#"<meta property="og:image" content="{origin}{}">"#,
                state.assets.versioned("og.png")
            ),
            format!(r#"<meta property="og:locale" content="{locale}">"#),
            format!(r#"<meta property="og:locale:alternate" content="{other}">"#),
            r#"<meta property="og:image:width" content="1200">"#.to_owned(),
            r#"<meta property="og:image:height" content="630">"#.to_owned(),
            r#"<meta name="twitter:card" content="summary_large_image">"#.to_owned(),
        ] {
            assert!(head.contains(&line), "{path}: {line}");
        }
        assert!(
            head.contains(r#"<meta property="og:title" content=""#),
            "{path}"
        );
        assert!(
            head.contains(r#"<meta property="og:description" content=""#),
            "{path}"
        );
    }
}

#[tokio::test]
async fn the_open_graph_image_is_served_as_a_fixed_png() {
    let (app, _) = app();
    let reply = call(&app, Method::GET, "/og.png").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.content_type, "image/png");
    assert_eq!(png_size(&reply.body), (1200, 630));
}

#[tokio::test]
async fn the_footer_links_source_readme_and_donate_and_names_no_build() {
    let (app, state) = app();
    let cfg = state.config();
    let repo = cfg.site.repo.as_ref().unwrap().get_ref().as_str();
    let donate = cfg.site.donate.as_ref().expect("example has donate images");
    let qr = donate.qr.get_ref().as_str();
    let version = env!("CARGO_PKG_VERSION");
    // no maintainer line (owner change 18/12/2026), no build line (22/12/2026)
    for (path, lang, by, build) in [
        ("/", "vi", "Người duy trì", "Bản dựng "),
        ("/en/", "en", "Maintained by", "Build "),
    ] {
        let reply = call(&app, Method::GET, path).await;
        let body = reply.text();
        let start = body.find("<footer class=\"foot\">").expect("footer");
        let foot = &body[start..body[start..].find("</footer>").unwrap() + start];
        assert!(foot.contains("QHome Dashboard"), "{path}");
        assert!(!foot.contains(by), "{path}");
        assert!(!foot.contains(build), "{path}");
        assert!(
            foot.contains(&format!(
                r#"<a class="lnk lnk--gh" href="{repo}" target="_blank" rel="noopener" aria-label="{}""#,
                state.i18n.t(lang, "footer-source")
            )) && foot.contains("#g-github"),
            "{path}: source link, the GitHub mark with its name"
        );
        assert!(
            foot.contains(&format!(r#"href="{repo}#readme""#))
                && foot.contains(&format!("v{version}</span></a>")),
            "{path}: version links to the README"
        );
        assert!(!foot.contains("/releases"), "{path}: not the release notes");
        // donate: a button opens the popover; both pictures are boxed and lazy
        assert!(foot.contains(r#"popovertarget="qd-donate""#), "{path}");
        assert!(
            foot.contains(&state.i18n.t(lang, "footer-donate")),
            "{path}"
        );
        let pop = &foot[foot.find(r#"id="qd-donate" popover"#).expect("popover")..];
        // the dialog is named by an aria-label; no visible title, text or beer
        assert!(
            pop.contains(&format!(
                r#"aria-label="{}""#,
                state.i18n.t(lang, "donate-title")
            )),
            "{path}"
        );
        assert!(
            !pop.contains("<h3") && !pop.contains("dn__beer") && pop.matches("<img").count() == 1,
            "{path}"
        );
        {
            let at = pop.find(&format!(r#"src="{qr}""#)).expect("donate image");
            let tag = &pop[at..at + pop[at..].find('>').unwrap()];
            assert!(tag.contains(r#"loading="lazy""#), "{path}: {qr} lazy");
            assert!(
                tag.contains("width=") && tag.contains("height="),
                "{path}: {qr} sized"
            );
        }
    }
}

#[tokio::test]
async fn no_icon_leaves_the_origin_but_the_donate_pictures() {
    let cfg = config();
    // every icon of the example config is a self-hosted name, never a URL
    let icons = cfg
        .apps
        .iter()
        .map(|a| a.icon.get_ref().as_str())
        .chain(
            cfg.bookmarks
                .iter()
                .flat_map(|b| &b.links)
                .filter_map(|l| l.icon.as_ref().map(|i| i.get_ref().as_str())),
        )
        .chain(
            cfg.dudinh
                .iter()
                .filter_map(|d| d.icon.as_ref().map(|i| i.get_ref().as_str())),
        );
    for icon in icons {
        assert!(!icon.contains(':') && !icon.contains('/'), "icon {icon:?}");
    }
    assert_eq!(cfg.image_origins(), ["https://r2.qhome.cloud"]);

    // on the page, every <img> is 'self' except the two lazy donate pictures
    let (app, state) = app();
    let config = state.config();
    let donate = config.site.donate.as_ref().unwrap();
    let allowed = [donate.qr.get_ref().as_str()];
    for path in ["/", "/en/", "/nope"] {
        let reply = call(&app, Method::GET, path).await;
        let body = reply.text();
        let mut seen = 0;
        for (at, _) in body.match_indices("<img ") {
            let tag = &body[at..at + body[at..].find('>').unwrap()];
            let src = tag
                .split("src=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .expect("img src");
            if src.starts_with('/') && !src.starts_with("//") {
                continue;
            }
            assert!(
                allowed.contains(&src),
                "{path}: image outside 'self': {src}"
            );
            assert!(tag.contains(r#"loading="lazy""#), "{path}: {src}");
            seen += 1;
        }
        assert_eq!(seen, 1, "{path}: the donate QR picture");
    }
}

#[tokio::test]
async fn unknown_paths_get_the_designed_404_with_a_link_to_each_page() {
    let (app, state) = app();
    // /khk: an address of the old home page, gone since 1.4.0
    for (path, lang, home) in [
        ("/khong-co", "vi", "/"),
        ("/khk/anything", "vi", "/"),
        ("/en/missing", "en", "/en/"),
    ] {
        let reply = call(&app, Method::GET, path).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(reply.cache, NO_STORE, "{path}");
        assert!(reply.content_type.starts_with("text/html"), "{path}");
        let body = reply.text();
        assert!(body.contains(&format!("<html lang=\"{lang}\"")), "{path}");
        assert!(
            body.contains(&state.i18n.t(lang, "not-found-title")),
            "{path}"
        );
        assert!(
            body.contains(&format!(r#"<a class="btn" href="{home}">"#)),
            "{path}: home"
        );
        let nav = &body[body.find(r#"class="nf__nav""#).expect("section links")..];
        let nav = &nav[..nav.find("</nav>").unwrap()];
        // the four pages (layout v3, owner 18/12/2026)
        for (id, label) in [
            ("overview", state.i18n.t(lang, "nav-overview")),
            ("markets", state.i18n.t(lang, "nav-markets")),
            ("calendar", state.i18n.t(lang, "nav-calendar")),
            ("news", state.i18n.t(lang, "nav-news")),
        ] {
            let label = label.replace('&', "&#38;");
            assert!(
                nav.contains(&format!(r#"href="{home}#{id}""#)) && nav.contains(&label),
                "{path}: link to #{id}"
            );
        }
        // every page the links name exists on the home page
        let home_page = call(&app, Method::GET, home).await;
        for id in ["overview", "markets", "calendar", "news"] {
            assert!(
                home_page.text().contains(&format!(r#"id="{id}""#)),
                "{home}: #{id}"
            );
        }
    }
    // a reserved prefix and the API get a plain 404, never the page
    for path in ["/other/anything", "/other", "/api/nope", "/assets/nope.css"] {
        let reply = call(&app, Method::GET, path).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(reply.cache, NO_STORE, "{path}");
        assert!(reply.content_type.starts_with("text/plain"), "{path}");
        assert!(!reply.text().contains("<html"), "{path}");
    }
}
