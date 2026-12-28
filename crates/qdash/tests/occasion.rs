//! R2-05: the occasion and the mascot on the page (R2-PLAN § 2.4), for fixed
//! instants in the example config's place (Ho Chi Minh City, UTC+07:00):
//! `<html data-occasion data-fx>`, the decoration inside `.scene`, the
//! outfit merged into the mascot's `#acc`, and the animal of the year, which
//! turns from the horse to the goat exactly at local midnight of Tết 2027.
//! R2-11: the effect's particle, its layer and its replay row only on a day
//! with an effect; the mascot's tooltip with the day's greeting and the
//! year's hello (owner, 20/12/2026: the mascot is a button in the Today
//! card).

use askama::Template;
use qdash::views::{self, Inputs, Moment};
use qdash_config::{Config, Lang};
use qdash_data::health::{CheckerView, StatusView, SummaryView};

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

/// The example with the mascot, which it ships without (owner, 28/12/2026).
fn config() -> Config {
    let mut config = shipped();
    config.mascot.show = true;
    config
}

fn shipped() -> Config {
    qdash_config::load_str(EXAMPLE, "config/example/qdash.toml")
        .expect("example config loads")
        .config
}

/// The example prints no mascot, on an occasion day neither; the day's
/// decoration stays.
#[test]
fn shipped_page_has_no_mascot() {
    for at in ["2026-12-17T03:00:00Z", "2027-02-06T03:00:00Z"] {
        let html = page_with(&shipped(), at, Lang::Vi);
        assert!(
            !html.contains("data-qd=\"mascot\"") && !html.contains("mhint"),
            "{at}"
        );
        assert!(html.contains("today--solo"), "{at}");
    }
    let tet = page_with(&shipped(), "2027-02-06T03:00:00Z", Lang::Vi);
    assert!(tet.contains("data-occasion="));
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

fn unix(at: &str) -> i64 {
    at.parse::<jiff::Timestamp>().expect("instant").as_second()
}

/// The home page at `at` (RFC 3339) in `lang`, rendered from `config`.
fn page_with(config: &Config, at: &str, lang: Lang) -> String {
    let i18n = qdash::state::i18n().expect("locales");
    let assets = qdash::assets::load().expect("assets");
    let status = status();
    let inp = Inputs {
        config,
        i18n: &i18n,
        assets: &assets,
        status: &status,
        sources: &Default::default(),
        now: unix(at),
    };
    views::index(&inp, lang).render().expect("renders")
}

fn page(at: &str) -> String {
    page_with(&config(), at, Lang::Vi)
}

/// The mascot's art, outfit and greeting at `at`.
fn mascot(
    config: &Config,
    at: &str,
    lang: Lang,
) -> (Option<&'static str>, Option<&'static str>, Option<String>) {
    let i18n = qdash::state::i18n().expect("locales");
    let assets = qdash::assets::load().expect("assets");
    let status = status();
    let now = unix(at);
    let inp = Inputs {
        config,
        i18n: &i18n,
        assets: &assets,
        status: &status,
        sources: &Default::default(),
        now,
    };
    let m = views::mascot::build(&inp, lang, &Moment::new(config, now));
    (m.art, m.outfit, m.greeting)
}

fn html_tag(body: &str) -> &str {
    let start = body.find("<html ").expect("<html>");
    &body[start..start + body[start..].find('>').unwrap() + 1]
}

/// The mascot's markup, from its `<button>` to the end of its `<svg>`.
fn mascot_html(body: &str) -> &str {
    let start = body.find("<button class=\"mascot\"").expect("mascot");
    &body[start..start + body[start..].find("</svg></button>").unwrap()]
}

#[test]
fn the_year_turns_at_tet_2027_local_midnight() {
    let cfg = config();
    // 23:59:59 on 5/2/2027 in Hồ Chí Minh City: the eve, still Bính Ngọ,
    // already in Tết's window (from 23 tháng Chạp), so the horse wears it.
    let eve = mascot(&cfg, "2027-02-05T16:59:59Z", Lang::Vi);
    assert_eq!((eve.0, eve.1), (Some("mascot-ngo"), Some("tet")));
    // One second later: mùng 1 Đinh Mùi, the goat.
    let tet = mascot(&cfg, "2027-02-05T17:00:00Z", Lang::Vi);
    assert_eq!((tet.0, tet.1), (Some("mascot-mui"), Some("tet")));
    assert_eq!(tet.2.as_deref(), Some("Chúc cả nhà năm mới an khang!"));
    let en = mascot(&cfg, "2027-02-05T17:00:00Z", Lang::En);
    assert_eq!(en.2.as_deref(), Some("Happy Lunar New Year!"));
    // On 1 January it is still the horse (the Gregorian year does not count).
    assert_eq!(
        mascot(&cfg, "2027-01-01T05:00:00Z", Lang::Vi).0,
        Some("mascot-ngo")
    );
    // The page draws the goat, the Tết accessory inside #acc, one <svg> root.
    let body = page("2027-02-05T17:00:00Z");
    let m = mascot_html(&body);
    assert!(m.starts_with("<button class=\"mascot\" type=\"button\" data-qd=\"mascot\" data-art=\"mascot-mui\" data-outfit=\"tet\" data-greeting=\"Chúc cả nhà năm mới an khang!\" aria-label=\"Linh vật: lời chào và mẹo\" aria-expanded=\"false\" aria-controls=\"mhint\"><svg viewBox=\"0 0 120 120\" aria-hidden=\"true\" focusable=\"false\">"), "{m}");
    let acc = m.find("<g id=\"acc\">").expect("#acc");
    assert!(
        m.find("<g id=\"eyes\">").unwrap() < acc,
        "the accessory is drawn over the eyes' group"
    );
    assert!(m[acc..].contains("<g id=\"acc-tet\""), "{m}");
    assert!(m.contains("var(--m-horn"), "the goat's horns");
    // the tooltip follows the mascot, hidden: the day's greeting, the
    // occasion's line, the goat's hello
    let after = &body[body.find(m).unwrap() + m.len()..];
    assert!(
        after.starts_with("</svg></button>\n<div class=\"mhint\" id=\"mhint\" role=\"status\" hidden><p class=\"mhint__t\"><b class=\"mhint__day\">Chào buổi tối</b><span class=\"mhint__greet\">Chúc cả nhà năm mới an khang!</span>"),
        "{}",
        &after[..200]
    );
    assert!(after.contains("<span class=\"mhint__hi\">Em là bé Mùi, linh vật của năm."));
    let eve = page("2027-02-05T16:59:59Z");
    assert!(eve.contains("<span class=\"mhint__hi\">Em là bé Ngọ, linh vật của năm."));
}

#[test]
fn an_ordinary_day_adds_no_decoration_byte() {
    // 10/12/2026 10:12 local: two days before the Christmas window.
    let body = page("2026-12-10T03:12:00Z");
    let tag = html_tag(&body);
    assert!(
        !tag.contains("data-occasion") && !tag.contains("data-fx"),
        "{tag}"
    );
    assert!(!body.contains("class=\"deco"), "no decoration");
    assert!(!body.contains("data-outfit") && !body.contains("data-greeting"));
    let m = mascot_html(&body);
    assert!(
        m.starts_with(
            "<button class=\"mascot\" type=\"button\" data-qd=\"mascot\" data-art=\"mascot-ngo\" aria-label="
        ),
        "{m}"
    );
    assert!(m.ends_with("<g id=\"acc\"></g>"), "empty #acc: {m}");
    // no effect: an empty particle template, no layer, no replay row
    assert!(body.contains("<template id=\"qd-fx\"></template>"));
    assert!(!body.contains("scene__fx") && !body.contains("data-qd=\"occasion\""));
}

#[test]
fn each_decoration_and_outfit_reaches_the_page() {
    // (instant, data-occasion, data-fx, decoration class, outfit group)
    let cases = [
        ("2027-02-06T03:00:00Z", "tet", "mai", Some("tet"), "acc-tet"),
        (
            "2027-01-01T03:00:00Z",
            "tet-duong-lich",
            "spark",
            None,
            "acc-tet-duong-lich",
        ),
        (
            "2027-04-16T03:00:00Z",
            "gio-to-hung-vuong",
            "spark",
            None,
            "acc-gio-to",
        ),
        (
            "2027-01-30T03:00:00Z",
            "ong-tao",
            "carp",
            Some("ong-tao"),
            "acc-ong-tao",
        ),
        (
            "2027-03-08T03:00:00Z",
            "quoc-te-phu-nu",
            "petal",
            Some("hoa"),
            "acc-hoa",
        ),
        (
            "2027-06-01T03:00:00Z",
            "thieu-nhi",
            "balloon",
            Some("thieu-nhi"),
            "acc-bong-bay",
        ),
        (
            "2027-10-29T03:00:00Z",
            "halloween",
            "bat",
            Some("halloween"),
            "acc-halloween",
        ),
        (
            "2027-04-30T03:00:00Z",
            "thong-nhat",
            "star",
            Some("co-do"),
            "acc-khan-do",
        ),
        (
            "2027-08-16T03:00:00Z",
            "vu-lan",
            "petal",
            None,
            "acc-vu-lan",
        ),
        (
            "2027-09-02T03:00:00Z",
            "quoc-khanh",
            "star",
            Some("co-do"),
            "acc-khan-do",
        ),
        (
            "2027-09-15T14:00:00Z",
            "trung-thu",
            "lantern",
            Some("trung-thu"),
            "acc-trung-thu",
        ),
        (
            "2027-10-20T03:00:00Z",
            "phu-nu-viet-nam",
            "petal",
            None,
            "acc-hoa",
        ),
        (
            "2027-11-20T03:00:00Z",
            "nha-giao",
            "petal",
            None,
            "acc-sach",
        ),
        (
            "2026-12-12T03:00:00Z",
            "noel",
            "snow",
            Some("noel"),
            "acc-noel",
        ),
    ];
    for (at, id, fx, deco, acc) in cases {
        let body = page(at);
        let tag = html_tag(&body);
        assert!(
            tag.contains(&format!(" data-occasion=\"{id}\" data-fx=\"{fx}\"")),
            "{at}: {tag}"
        );
        // only the Christmas snow falls on (effect_lasts)
        assert_eq!(tag.contains(" data-fx-lasts"), id == "noel", "{at}: {tag}");
        // the effect's one particle, then its layer at the end of <body>,
        // and the replay row of the control sheet
        let template = body.find("<template id=\"qd-fx\">").expect("qd-fx");
        assert!(
            body[template..].starts_with(&format!(
                "<template id=\"qd-fx\"><i class=\"fx fx--{fx}\"><svg "
            )),
            "{at}"
        );
        assert_eq!(body.matches("<i class=\"fx ").count(), 1, "{at}");
        let layer = body
            .find("<div class=\"scene__fx\" data-qd=\"occasion\" aria-hidden=\"true\"></div>")
            .unwrap_or_else(|| panic!("{at}: the effect's layer"));
        assert!(
            template < layer && layer < body.find("</body>").unwrap(),
            "{at}"
        );
        assert_eq!(body.matches("data-qd=\"occasion\"").count(), 2, "{at}");
        let m = mascot_html(&body);
        assert!(m.contains(&format!("<g id=\"{acc}\"")), "{at}: {m}");
        match deco {
            Some(d) => {
                let start = body
                    .find(&format!("<div class=\"deco deco--{d}\">"))
                    .unwrap_or_else(|| panic!("{at}: deco--{d}"));
                // inside .scene, after both drawings, before the actor layer
                assert!(body.find("scene__art--night").unwrap() < start, "{at}");
                assert!(
                    start < body.find("<div class=\"scene__life\">").unwrap(),
                    "{at}"
                );
                assert!(body.contains(&format!("<g id=\"deco-{d}-hang\"")), "{at}");
                assert!(
                    body.contains(&format!("<use href=\"#deco-{d}-corner\"/>")),
                    "{at}"
                );
            }
            None => assert!(!body.contains("class=\"deco"), "{at}"),
        }
    }
}

#[test]
fn hints_off_drops_the_greeting_and_no_drawing_no_outfit() {
    let mut cfg = config();
    cfg.mascot.hints = false;
    let (art, outfit, greeting) = mascot(&cfg, "2027-02-06T03:00:00Z", Lang::Vi);
    assert_eq!(
        (art, outfit, greeting),
        (Some("mascot-mui"), Some("tet"), None)
    );
    let body = page_with(&cfg, "2027-02-06T03:00:00Z", Lang::Vi);
    assert!(!body.contains("data-greeting"));
    // Tết 2028 starts Mậu Thân: no drawing yet, so no mascot and no outfit,
    // while the page keeps the occasion.
    let body = page("2028-01-26T03:00:00Z");
    assert!(!body.contains("class=\"mascot\""));
    assert!(html_tag(&body).contains(" data-occasion=\"tet\""));
    assert!(body.contains("<div class=\"deco deco--tet\">"));
}
