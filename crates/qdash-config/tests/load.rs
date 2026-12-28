//! Loading: the example, RQ-02's five-problem file, RQ-02's seven traps and
//! the other pass-2 rules.

use std::path::{Path, PathBuf};

use qdash_config::model::{
    AppKind, Calendar, Decoration, Effect, Landmark, Mode, MonthDay, Outfit, Section,
};
use qdash_config::{Lang, Problem, Severity, load, load_str};

fn workspace_file(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

const HEAD: &str = r#"public_origin = "https://qhome.cloud"
place = { name = { vi = "TP.HCM", en = "Ho Chi Minh City" }, lat = 10.7769, lon = 106.7009 }
"#;

/// Loads `HEAD` + `body` and returns every problem (errors and warnings).
fn problems(body: &str) -> Vec<Problem> {
    match load_str(&format!("{HEAD}{body}"), "t.toml") {
        Ok(loaded) => loaded.warnings,
        Err(problems) => problems,
    }
}

/// The only problem of `body`, which must be an error.
fn one_error(body: &str) -> Problem {
    let p = problems(body);
    assert_eq!(p.len(), 1, "expected one problem, got:\n{}", render(&p));
    assert!(p[0].is_error(), "{}", p[0]);
    p.into_iter().next().unwrap()
}

fn render(p: &[Problem]) -> String {
    p.iter().map(|p| format!("{p}\n")).collect()
}

fn line(p: &Problem) -> usize {
    p.location().expect("problem has a position").line
}

const APP: &str = r#"
[[apps]]
id = "passwords"
kind = "selfhost"
name = { vi = "Mật khẩu", en = "Passwords" }
subtitle = { vi = "Vaultwarden: két mật khẩu", en = "Vaultwarden: password vault" }
href = "https://luupass.qhome.cloud"
icon = "vaultwarden"
"#;

// --- the example -----------------------------------------------------------

#[test]
fn example_loads_without_any_warning() {
    let path = workspace_file("config/example/qdash.toml");
    let loaded = load(&path).unwrap_or_else(|p| panic!("example is invalid:\n{}", render(&p)));
    assert!(
        loaded.warnings.is_empty(),
        "the example must have no warning:\n{}",
        render(&loaded.warnings)
    );
    let cfg = loaded.config;

    // C1–C9, four own and five self-hosted, in launcher order.
    let ids: Vec<&str> = cfg.apps.iter().map(|a| a.id.get_ref().as_str()).collect();
    assert_eq!(
        ids,
        [
            "astrology",
            "law",
            "plans",
            "stocks",
            "health",
            "passwords",
            "files",
            "photos",
            "music",
            "films"
        ]
    );
    let own = cfg.apps.iter().filter(|a| a.kind == AppKind::Own).count();
    assert_eq!(own, 5);
    let names: Vec<&str> = cfg.apps[..5]
        .iter()
        .map(|a| a.name.get_ref().get(Lang::Vi))
        .collect();
    assert_eq!(
        names,
        ["Tử Vi", "Tra Luật", "Kế Hoạch", "Chứng Khoán", "Sức Khỏe"]
    );

    // AI on the front door, brokers in markets.
    let ai = &cfg.bookmarks[0];
    assert_eq!(
        (ai.id.get_ref().as_str(), ai.section),
        ("ai", Section::Door)
    );
    assert_eq!(ai.links.len(), 5);
    let brokers = &cfg.bookmarks[1];
    assert_eq!(brokers.section, Section::Markets);
    assert_eq!(brokers.links.len(), 3);
    assert!(cfg.dudinh.is_some());

    // Every source of ARCHITECTURE-D0 § 4.2 is configured.
    let sources: Vec<&str> = cfg.sources.iter().map(|(id, _)| id).collect();
    assert_eq!(
        sources,
        [
            "almanac", "holidays", "weather", "markets", "dudinh", "news"
        ]
    );
    assert_eq!(
        *cfg.sources.almanac.as_ref().unwrap().mode.get_ref(),
        Mode::Native
    );
    // Đu đỉnh reads the public channel feed (R1-PAYLOADS § 6, § 9).
    assert_eq!(
        *cfg.sources.dudinh.as_ref().unwrap().mode.get_ref(),
        Mode::Native
    );
    // Credits come from config, per part where a source has parts.
    let markets = cfg.sources.markets.as_ref().unwrap();
    let credit = |part| markets.credit(Some(part)).unwrap().name.get_ref().vi();
    assert_eq!(
        [credit("usd"), credit("gold"), credit("fuel")],
        ["Vietcombank", "PNJ", "Petrolimex (giaxanghomnay.com)"]
    );
    let weather = cfg.sources.weather.as_ref().unwrap();
    assert_eq!(
        weather.credit(Some("air")).unwrap().href.get_ref(),
        "https://open-meteo.com/",
        "a part without its own credit falls back to the source's"
    );

    // Occasions of 04 § Owner choice 6.
    assert_eq!(cfg.occasions.len(), 14);
    let tet = &cfg.occasions[0];
    assert_eq!(
        tet.day(),
        Some((Calendar::Lunar, MonthDay { month: 1, day: 1 }))
    );
    assert_eq!(
        tet.window(),
        Some((
            MonthDay { month: 12, day: 23 },
            MonthDay { month: 1, day: 7 }
        ))
    );

    // R2-PLAN § 2.4: effect, outfit and decoration of each built-in occasion.
    type Look<'a> = (&'a str, Option<Effect>, Option<Outfit>, Option<Decoration>);
    let looks: Vec<Look<'_>> = cfg
        .occasions
        .iter()
        .map(|o| (o.id.get_ref().as_str(), o.effect, o.outfit, o.decoration))
        .collect();
    assert_eq!(
        looks,
        [
            (
                "tet",
                Some(Effect::Mai),
                Some(Outfit::Tet),
                Some(Decoration::Tet)
            ),
            (
                "ong-tao",
                Some(Effect::Carp),
                Some(Outfit::OngTao),
                Some(Decoration::OngTao)
            ),
            (
                "tet-duong-lich",
                Some(Effect::Spark),
                Some(Outfit::TetDuongLich),
                None
            ),
            (
                "quoc-te-phu-nu",
                Some(Effect::Petal),
                Some(Outfit::Hoa),
                Some(Decoration::Hoa)
            ),
            (
                "gio-to-hung-vuong",
                Some(Effect::Spark),
                Some(Outfit::GioTo),
                None
            ),
            (
                "thong-nhat",
                Some(Effect::Star),
                Some(Outfit::KhanDo),
                Some(Decoration::CoDo)
            ),
            (
                "thieu-nhi",
                Some(Effect::Balloon),
                Some(Outfit::BongBay),
                Some(Decoration::ThieuNhi)
            ),
            ("vu-lan", Some(Effect::Petal), Some(Outfit::VuLan), None),
            (
                "quoc-khanh",
                Some(Effect::Star),
                Some(Outfit::KhanDo),
                Some(Decoration::CoDo)
            ),
            (
                "trung-thu",
                Some(Effect::Lantern),
                Some(Outfit::TrungThu),
                Some(Decoration::TrungThu)
            ),
            (
                "phu-nu-viet-nam",
                Some(Effect::Petal),
                Some(Outfit::Hoa),
                None
            ),
            (
                "halloween",
                Some(Effect::Bat),
                Some(Outfit::Halloween),
                Some(Decoration::Halloween)
            ),
            ("nha-giao", Some(Effect::Petal), Some(Outfit::Sach), None),
            (
                "noel",
                Some(Effect::Snow),
                Some(Outfit::Noel),
                Some(Decoration::Noel)
            ),
        ]
    );
    let lasting: Vec<&str> = cfg
        .occasions
        .iter()
        .filter(|o| o.effect_lasts)
        .map(|o| o.id.get_ref().as_str())
        .collect();
    assert_eq!(lasting, ["noel"], "only the Christmas snow falls on");
    let greeting = tet.greeting.as_ref().expect("Tết has a greeting");
    assert_eq!(greeting.get_ref().get(Lang::En), "Happy Lunar New Year!");
    // The R2 tables spell out their defaults.
    let landmarks: Vec<Landmark> = cfg.scene.landmarks.iter().map(|l| *l.get_ref()).collect();
    assert_eq!(landmarks, Landmark::ALL);
    assert!(cfg.scene.life && cfg.scene.rain);
    assert_eq!(*cfg.scene.life_gap_s.get_ref(), [60, 180]);
    assert!(!cfg.mascot.show && cfg.mascot.hints && cfg.pwa.enabled);
    assert_eq!(*cfg.idle.after_min.get_ref(), 5);

    // Derived values (CSP inputs, ARCHITECTURE-D0 § 8).
    assert_eq!(cfg.listen_addr().port(), 8080);
    assert_eq!(cfg.utc_offset_minutes(), 420);
    assert_eq!(
        cfg.frame_origins(),
        [
            "https://embed.windy.com",
            "https://www.tradingview-widget.com"
        ]
    );
    let ticker = cfg.embeds.iter().find(|e| e.id.get_ref() == "ticker");
    let frames: Vec<_> = ticker.unwrap().frames().map(|s| s.get_ref()).collect();
    assert_eq!(frames.len(), 1, "TradingView's chart over the four symbols");
    assert!(
        frames
            .iter()
            .all(|f| qdash_config::tradingview::settings(f).is_ok())
    );
    assert_eq!(cfg.image_origins(), ["https://r2.qhome.cloud"]);
    assert_eq!(cfg.form_origins(), ["https://www.google.com"]);
}

#[test]
fn smallest_file_gets_the_defaults() {
    let cfg = load(&fixture("minimal.toml")).unwrap().config;
    assert_eq!(cfg.listen.get_ref(), "127.0.0.1:8080");
    assert_eq!(cfg.default_lang, Lang::Vi);
    assert_eq!(cfg.utc_offset_minutes(), 420);
    assert_eq!(*cfg.health.interval_s.get_ref(), 60);
    assert_eq!(*cfg.health.timeout_ms.get_ref(), 5000);
    assert_eq!(*cfg.health.slow_ms.get_ref(), 1000);
    assert!(cfg.apps.is_empty() && cfg.sources.iter().next().is_none());
}

/// A file written before R2 (no `[scene]`, `[mascot]`, `[idle]`, `[pwa]`,
/// no outfit, decoration or greeting) loads unchanged and gets the defaults.
#[test]
fn files_without_the_r2_keys_get_the_defaults() {
    for path in [
        fixture("minimal.toml"),
        workspace_file("tests/fixtures/qdash.toml"),
    ] {
        let loaded = load(&path).unwrap_or_else(|p| panic!("{}:\n{}", path.display(), render(&p)));
        let cfg = loaded.config;
        let landmarks: Vec<&str> = cfg
            .scene
            .landmarks
            .iter()
            .map(|l| l.get_ref().id())
            .collect();
        assert_eq!(
            landmarks,
            [
                "golden-gate",
                "big-ben",
                "eiffel",
                "landmark-81",
                "cau-rong",
                "tokyo-tower",
                "sydney-opera"
            ]
        );
        assert!(cfg.scene.life && cfg.scene.rain, "{}", path.display());
        assert_eq!(*cfg.scene.life_gap_s.get_ref(), [60, 180]);
        assert!(!cfg.mascot.show && cfg.mascot.hints);
        assert_eq!(*cfg.idle.after_min.get_ref(), 5);
        assert!(cfg.pwa.enabled);
        assert!(
            cfg.occasions
                .iter()
                .all(|o| o.outfit.is_none() && o.decoration.is_none() && o.greeting.is_none())
        );
    }
}

// --- RQ-02: the five-problem file ------------------------------------------

#[test]
fn five_problem_file_reports_all_five_in_one_run() {
    let path = fixture("five-problems.toml");
    let problems = load(&path).unwrap_err();
    let summary: Vec<(Severity, usize, &str)> = problems
        .iter()
        .map(|p| (p.severity(), line(p), p.message()))
        .collect();
    let expected = [
        (
            Severity::Warning,
            8,
            "app `passwords`: `name`: no `en` text",
        ),
        (
            Severity::Error,
            10,
            "app `passwords`: `href` must use https://",
        ),
        (
            Severity::Error,
            12,
            "health timeout (3000 ms) must be shorter than the interval (2 s)",
        ),
        (Severity::Error, 15, "duplicate id `passwords`"),
        (Severity::Error, 17, "the `vi` text is empty"),
    ];
    assert_eq!(problems.len(), expected.len(), "{}", render(&problems));
    for ((sev, ln, msg), (want_sev, want_ln, want_msg)) in summary.iter().zip(expected) {
        assert_eq!((*sev, *ln), (want_sev, want_ln), "{msg}");
        assert!(
            msg.contains(want_msg),
            "{msg:?} should contain {want_msg:?}"
        );
    }
    // Every problem points into the file, rustc style.
    let text = problems[3].to_string();
    let file = path.display().to_string();
    assert!(
        text.starts_with("error: duplicate id `passwords`"),
        "{text}"
    );
    assert!(text.contains(&format!("--> {file}:15:6")), "{text}");
    assert!(text.contains("15 | id = \"passwords\""), "{text}");
    assert!(text.contains("   |      ^^^^^^^^^^^"), "{text}");
    assert!(text.contains("= help: first used on line 6"), "{text}");
}

// --- RQ-02: the seven traps --------------------------------------------------

/// Trap 1 (YAML: an unquoted ": " breaks a subtitle). TOML quotes every
/// string, so subtitles full of colons load as written.
#[test]
fn trap1_colons_in_text_are_plain_text() {
    let cfg = load_str(&format!("{HEAD}{APP}"), "t.toml").unwrap().config;
    assert_eq!(
        cfg.apps[0].subtitle.get_ref().get(Lang::Vi),
        "Vaultwarden: két mật khẩu"
    );
}

/// Trap 2 (YAML: indentation moves a key to another table). Indentation means
/// nothing in TOML; a key under the wrong header is reported where it is.
#[test]
fn trap2_indentation_does_not_matter_and_misplaced_keys_point_at_themselves() {
    let indented = APP.replace("href =", "        href =");
    let cfg = load_str(&format!("{HEAD}{indented}"), "t.toml")
        .unwrap()
        .config;
    assert_eq!(cfg.apps[0].href.get_ref(), "https://luupass.qhome.cloud");

    // A required key written under the next header: reported missing at the
    // header of the table that lacks it, with a help line.
    let body = APP.replace("href = \"https://luupass.qhome.cloud\"\n", "")
        + "\n[site]\nhref = \"https://luupass.qhome.cloud\"\n";
    let p = one_error(&body);
    assert!(p.message().contains("missing field `href`"), "{p}");
    assert_eq!(line(&p), 4, "{p}");
    assert!(p.help().unwrap().contains("belongs to that table"), "{p}");

    // An optional key written there: reported on its own line.
    let body = format!("{APP}\n[site]\nabout = \"Két mật khẩu\"\n");
    let p = one_error(&body);
    assert!(p.message().contains("unknown field `about`"), "{p}");
    assert_eq!(line(&p), 13, "{p}");
}

/// Trap 3 (YAML: `null` read as the text "null"). TOML has no null; an empty
/// text is caught by pass 2.
#[test]
fn trap3_no_null_and_empty_text_is_an_error() {
    let p = one_error(&APP.replace("vi = \"Mật khẩu\"", "vi = null"));
    assert_eq!(line(&p), 7);
    assert!(p.help().unwrap().contains("TOML has no null"), "{p}");

    let p = one_error(&APP.replace("vi = \"Mật khẩu\"", "vi = \"  \""));
    assert!(p.message().contains("the `vi` text is empty"), "{p}");
}

/// Trap 4 (YAML: implicit typing of `no`, `1.10`). Quoted TOML strings stay
/// text; an unquoted value of the wrong type is a type error.
#[test]
fn trap4_values_keep_their_written_type() {
    let body = APP
        .replace(
            "name = { vi = \"Mật khẩu\", en = \"Passwords\" }",
            "name = \"no\"",
        )
        .replace("Vaultwarden: két mật khẩu", "1.10");
    let cfg = load_str(&format!("{HEAD}{body}"), "t.toml").unwrap().config;
    assert_eq!(cfg.apps[0].name.get_ref().get(Lang::En), "no");
    assert_eq!(cfg.apps[0].subtitle.get_ref().vi(), "1.10");

    let p = one_error("health = { interval_s = \"fast\" }\n");
    assert!(
        p.message()
            .contains("invalid type: string \"fast\", expected u32"),
        "{p}"
    );
    assert_eq!(line(&p), 3);
}

/// Trap 5 (TOML: a `[[parent.child]]` table before its first `[[parent]]`
/// says "duplicate key" at the later header). The position is right; a
/// `help:` line explains it.
#[test]
fn trap5_child_table_before_its_parent_gets_a_help_line() {
    let body = r#"
[[bookmarks.links]]
id = "chatgpt"
name = "ChatGPT"
href = "https://chatgpt.com/"

[[bookmarks]]
id = "ai"
title = "AI"
"#;
    let p = one_error(body);
    assert!(p.message().contains("duplicate key"), "{p}");
    assert_eq!(line(&p), 9, "{p}");
    assert!(
        p.help()
            .unwrap()
            .contains("must come after its `[[parent]]` header"),
        "{p}"
    );
}

/// Trap 6 (TOML: a bare word). Clear message, with a help line.
#[test]
fn trap6_bare_word_must_be_quoted() {
    let p = one_error(&APP.replace("icon = \"vaultwarden\"", "icon = vaultwarden"));
    assert!(p.message().contains("string values must be quoted"), "{p}");
    assert_eq!(line(&p), 10);
    assert!(p.help().unwrap().contains("double quotes"), "{p}");
}

/// Trap 7 (any format: an untagged text type swallows typos). The hand-written
/// visitor names the bad key, the missing key and the accepted shapes.
#[test]
fn trap7_text_typos_are_reported_not_dropped() {
    let p = one_error(&APP.replace("en = \"Passwords\"", "eng = \"Passwords\""));
    assert!(
        p.message()
            .contains("unknown field `eng`, expected `vi` or `en`"),
        "{p}"
    );
    assert_eq!(line(&p), 7);

    let p = one_error(&APP.replace("vi = \"Mật khẩu\", ", ""));
    assert!(p.message().contains("missing field `vi`"), "{p}");

    let p = one_error(&APP.replace(
        "name = { vi = \"Mật khẩu\", en = \"Passwords\" }",
        "name = 7",
    ));
    assert!(
        p.message()
            .contains("expected a string, or a table { vi = \"...\", en = \"...\" }"),
        "{p}"
    );
}

// --- other rules -------------------------------------------------------------

#[test]
fn unknown_and_missing_keys_are_errors() {
    let p = one_error(&APP.replace("subtitle =", "subtitel ="));
    assert!(p.message().contains("unknown field `subtitel`"), "{p}");
    let p = one_error(&APP.replace("href = \"https://luupass.qhome.cloud\"\n", ""));
    assert!(p.message().contains("missing field `href`"), "{p}");
    let p = one_error("default_lang = \"fr\"\n");
    assert!(
        p.message()
            .contains("unknown variant `fr`, expected `vi` or `en`"),
        "{p}"
    );
    let p = one_error("[sources]\nprices = { mode = \"native\" }\n");
    assert!(p.message().contains("unknown field `prices`"), "{p}");
}

#[test]
fn missing_file_is_one_error() {
    let p = load(Path::new("/nonexistent/qdash.toml")).unwrap_err();
    assert_eq!(p.len(), 1);
    assert!(p[0].message().contains("cannot read the file"), "{}", p[0]);
}

#[test]
fn top_level_values_are_checked() {
    let p = problems(
        "listen = \"localhost\"\nutc_offset = \"+7\"\ntrusted_proxies = [\"proxy\"]\n\
         reserved_prefixes = [\"/api\", \"khk\", \"/luat\", \"/luat\"]\n",
    );
    let msgs: Vec<&str> = p.iter().map(Problem::message).collect();
    assert_eq!(p.len(), 6, "{}", render(&p));
    assert!(msgs[0].contains("`listen` is not an address"));
    assert!(msgs[1].contains("`utc_offset` is not a UTC offset"));
    assert!(msgs[2].contains("is not an IP address"));
    assert!(msgs[3].contains("covers qdash's own route `/api`"));
    assert!(msgs[4].contains("\"khk\" is not a path prefix"));
    assert!(msgs[5].contains("listed twice"));

    let src = "public_origin = \"https://qhome.cloud/\"\n\
               place = { name = \"X\", lat = 91.0, lon = 106.7 }\n";
    let p = load_str(src, "t.toml").unwrap_err();
    assert_eq!(p.len(), 2, "{}", render(&p));
    assert!(p[0].message().contains("without a path"));
    assert!(p[1].message().contains("outside -90..90"));
}

#[test]
fn the_ended_feed_mode_says_what_to_write() {
    let p = one_error(
        "[sources]\nweather = { mode = \"feed\", url = \"https://feeds.example/w.js\" }\n",
    );
    assert!(p.message().contains("ended with qdash 1.4.0"), "{p}");
    assert!(p.help().unwrap().contains("mode = \"native\""), "{p}");
}

#[test]
fn source_addresses_and_timing_are_checked() {
    let one = |entry: &str| one_error(&format!("[sources]\n{entry}\n"));
    for (entry, message, help) in [
        (
            r#"news = { mode = "native", stale_after_s = 600, expire_after_s = 60 }"#,
            "must be shorter than `expire_after_s`",
            "",
        ),
        (
            r#"weather = { mode = "native", url = "https://x.example/" }"#,
            "`url` is not used by this source",
            "urls = { forecast",
        ),
        (
            r#"holidays = { mode = "native", url = "https://x.example/" }"#,
            "`url` is not used by this source",
            "computed",
        ),
        (r#"dudinh = { mode = "native" }"#, "`url` is missing", ""),
        (
            r#"markets = { mode = "native", urls = { silver = "https://x.example/" } }"#,
            "`urls.silver` is not an address",
            "usd, gold, fuel",
        ),
        (
            r#"markets = { mode = "native", urls = { usd = "http://x.example/" } }"#,
            "`urls.usd`",
            "",
        ),
        (
            r#"news = { mode = "native", user_agent = "é" }"#,
            "`user_agent` must be",
            "",
        ),
    ] {
        let p = one(entry);
        assert!(p.message().contains(message), "{entry}: {p}");
        assert!(p.help().unwrap_or_default().contains(help), "{entry}: {p}");
    }
    let fine = r#"
[sources]
markets = { mode = "native", urls = { usd = "https://x.example/r.xml" }, user_agent = "Mozilla/5.0 (x)" }
"#;
    assert!(problems(fine).is_empty(), "{}", render(&problems(fine)));
}

#[test]
fn days_off_are_checked() {
    let entry = |start: &str, end: &str| {
        format!(
            "[[days_off]]\nstart = \"{start}\"\nend = \"{end}\"\nname = {{ vi = \"Nghỉ\", en = \"Off\" }}\n"
        )
    };
    for (start, end) in [
        ("2027-02-04", "2027-02-10"),
        ("2028-02-29", "2028-02-29"),
        ("2027-12-31", "2028-01-14"),
    ] {
        assert!(problems(&entry(start, end)).is_empty(), "{start} {end}");
    }
    for (start, end, message) in [
        ("2027-02-29", "2027-03-01", "is not a date"),
        ("4/2/2027", "2027-03-01", "is not a date"),
        ("2027-02-04", "2027-02-03", "`start` or later"),
        ("2027-02-04", "2027-02-19", "at most 15 days"),
    ] {
        let p = one_error(&entry(start, end));
        assert!(p.message().contains(message), "{start} {end}: {p}");
    }
}

#[test]
fn source_credits_are_checked() {
    let p = one_error(
        "[sources]\nweather = { mode = \"native\", \
         credit = [{ part = \"usd\", name = \"X\", href = \"https://x.example/\" }] }\n",
    );
    assert!(p.message().contains("credit `usd`: unknown part"), "{p}");
    assert!(p.help().unwrap().contains("weather, air"), "{p}");
    let p = one_error(
        "[sources]\nholidays = { mode = \"native\", \
         credit = [{ name = \"X\", href = \"http://x.example/\" }] }\n",
    );
    assert!(p.message().contains("credit: `href`"), "{p}");
    let p = one_error(
        "[sources]\nnews = { mode = \"native\", credit = [\
         { part = \"world\", name = \"A\", href = \"https://a.example/\" }, \
         { part = \"world\", name = \"B\", href = \"https://b.example/\" }] }\n",
    );
    assert!(p.message().contains("given twice"), "{p}");
}

#[test]
fn health_timing_is_checked() {
    let p = one_error("health = { interval_s = 60, timeout_ms = 60000 }\n");
    assert!(
        p.message().contains("must be shorter than the interval"),
        "{p}"
    );
    let p = one_error("health = { timeout_ms = 900 }\n");
    assert!(
        p.message()
            .contains("`slow_ms` (1000) must be shorter than the timeout"),
        "{p}"
    );
    assert!(problems("health = { timeout_ms = 900, slow_ms = 0 }\n").is_empty());
    let p = one_error(&format!("{APP}check = {{ expect = [200, 999] }}\n"));
    assert!(
        p.message().contains("999, which is not an HTTP status"),
        "{p}"
    );
}

#[test]
fn embed_from_the_page_origin_is_an_error() {
    let body = r#"
[[embeds]]
id = "ticker"
title = "Ticker"
src = "https://qhome.cloud/ticker.html"
href = "https://www.tradingview.com/"
"#;
    let p = one_error(body);
    assert!(
        p.message().contains("may not have the page's own origin"),
        "{p}"
    );
    // R1-21 m3: the default port names the same origin; another port does not.
    for src in [
        "https://qhome.cloud:443/ticker.html",
        "https://qhome.cloud:0443/t",
    ] {
        let p = one_error(&body.replace("https://qhome.cloud/ticker.html", src));
        assert!(
            p.message().contains("may not have the page's own origin"),
            "{src}: {p}"
        );
    }
    let other_port = body.replace("https://qhome.cloud/", "https://qhome.cloud:8443/");
    assert!(
        problems(&other_port).is_empty(),
        "{}",
        render(&problems(&other_port))
    );
}

#[test]
fn the_old_frame_page_is_refused_with_the_new_value() {
    // 1.1.0 served /embed/tv itself; 1.1.1 frames TradingView directly and
    // check-config names what to write instead.
    let body = r#"
[[embeds]]
id = "ticker"
title = "Ticker"
src = "/embed/tv"
href = "https://www.tradingview.com/"
"#;
    let p = one_error(body);
    assert!(p.message().contains("is a path of this site"), "{p}");
    let help = p.help().unwrap_or_default();
    assert!(
        help.contains("no longer serves \"/embed/tv\"")
            && help.contains(
                "src = 'https://www.tradingview-widget.com/embed-widget/market-overview/#{"
            )
            && help.contains("CAPITALCOM:DXY"),
        "{help}"
    );
    for bad in ["/other", "//evil.example/x", "http://a.example/x"] {
        let p = one_error(&body.replace("/embed/tv", bad));
        assert!(p.message().contains("https://"), "{bad}: {p}");
    }
}

#[test]
fn frames_below_and_tradingview_settings_are_checked() {
    let body = r#"
[[embeds]]
id = "ticker"
title = "Ticker"
src = 'https://www.tradingview-widget.com/embed-widget/mini-symbol-overview/#{"symbol":"OANDA:XAUUSD"}'
below = ['https://www.tradingview-widget.com/embed-widget/tickers/#%7B%22symbols%22%3A%5B%5D%7D']
href = "https://www.tradingview.com/"
"#;
    assert!(problems(body).is_empty(), "{}", render(&problems(body)));
    // settings that are not one JSON object
    for bad in ["#[1]", "#{x", "", "#%E0"] {
        let text = body.replace(r#"#{"symbol":"OANDA:XAUUSD"}"#, bad);
        let p = one_error(&text);
        assert!(
            p.message().contains("TradingView widget page"),
            "{bad}: {p}"
        );
    }
    // below: the same rules as src, and at most two
    let own = body.replace(
        "https://www.tradingview-widget.com/embed-widget/tickers/",
        "https://qhome.cloud/t/",
    );
    assert!(
        one_error(&own)
            .message()
            .contains("`below`: a frame may not have the page's own origin")
    );
    let three = body.replace(
        "below = [",
        "below = ['https://a.example/1', 'https://a.example/2', ",
    );
    assert!(one_error(&three).message().contains("at most 2 frames"));
}

#[test]
fn ids_icons_and_occasions_are_checked() {
    let p = one_error(&APP.replace("id = \"passwords\"", "id = \"Pass words\""));
    assert!(p.message().contains("is not a valid id"), "{p}");
    let p = one_error(&APP.replace("icon = \"vaultwarden\"", "icon = \"Vault Warden.svg\""));
    assert!(
        p.message()
            .contains("neither an icon name nor an https:// URL"),
        "{p}"
    );

    let occasion = |dates: &str| {
        format!(
            "\n[[occasions]]\nid = \"gio\"\nname = {{ vi = \"Giỗ\", en = \"Anniversary\" }}\n{dates}\n"
        )
    };
    assert!(problems(&occasion("lunar = \"03-10\"")).is_empty());
    assert!(problems(&occasion("solar = \"02-29\"\nfrom = \"02-28\"")).is_empty());
    let p = one_error(&occasion("lunar = \"01-31\""));
    assert!(p.message().contains("is not a lunar date"), "{p}");
    let p = one_error(&occasion("solar = \"12-25\"\nto = \"12-32\""));
    assert!(p.message().contains("is not a solar to"), "{p}");
    let p = one_error(&occasion("solar = \"12-25\"\nlunar = \"01-01\""));
    assert!(p.message().contains("not both"), "{p}");
    let p = one_error(&occasion(""));
    assert!(p.message().contains("no date"), "{p}");
    let p = one_error(&occasion("solar = \"12-25\"\neffect = \"fireworks\""));
    assert!(p.message().contains("unknown variant `fireworks`"), "{p}");
}

#[test]
fn english_falls_back_to_vietnamese() {
    let body = APP.replace(", en = \"Passwords\"", "");
    let loaded = load_str(&format!("{HEAD}{body}"), "t.toml").unwrap();
    assert_eq!(loaded.warnings.len(), 1);
    assert_eq!(loaded.warnings[0].severity(), Severity::Warning);
    let name = loaded.config.apps[0].name.get_ref();
    assert_eq!(name.get(Lang::En), "Mật khẩu");
    assert_eq!(name.en(), None);
}

#[test]
fn caret_counts_characters_not_bytes() {
    // "Mật khẩu" has multi-byte letters before the bad value.
    let body = APP.replace(
        "subtitle = { vi = \"Vaultwarden: két mật khẩu\", en = \"Vaultwarden: password vault\" }",
        "subtitle = { vi = \"Mật\", en = \"\" }",
    );
    let p = one_error(&body);
    let at = p.location().unwrap();
    assert_eq!((at.line, at.column), (8, 12));
    assert_eq!(at.width, "{ vi = \"Mật\", en = \"\" }".chars().count());
}

/// `hint` (layout v3, owner 18/12/2026): optional; when written it is a text
/// like the others (Vietnamese required, English expected).
#[test]
fn app_hint_is_optional_and_checked_like_any_text() {
    let cfg = load_str(&format!("{HEAD}{APP}"), "t.toml").unwrap().config;
    assert!(cfg.apps[0].hint.is_none());

    let body = APP.replace(
        "href = \"https://luupass",
        "hint = { vi = \"Vaultwarden: két mật khẩu\", en = \"Vaultwarden: password vault\" }\nhref = \"https://luupass",
    );
    let cfg = load_str(&format!("{HEAD}{body}"), "t.toml").unwrap().config;
    let hint = cfg.apps[0].hint.as_ref().expect("hint").get_ref();
    assert_eq!(hint.get(Lang::En), "Vaultwarden: password vault");

    let p = one_error(&APP.replace(
        "href = \"https://luupass",
        "hint = { vi = \" \", en = \"Vault\" }\nhref = \"https://luupass",
    ));
    assert!(
        p.message().contains("`hint`: the `vi` text is empty"),
        "{p}"
    );
}

/// `[apps.tip]` (owner, 21/12/2026): optional; a title, an optional lede
/// and note, up to ten labelled items, every text like the others and
/// within its line's room; unknown keys are errors.
#[test]
fn app_tip_is_optional_and_checked() {
    let cfg = load_str(&format!("{HEAD}{APP}"), "t.toml").unwrap().config;
    assert!(cfg.apps[0].tip.is_none());

    let tip = r#"
[apps.tip]
title = { vi = "Vaultwarden — trình quản lý mật khẩu riêng", en = "Vaultwarden — a private password manager" }
lede = { vi = "Tạo, lưu và đồng bộ mật khẩu.", en = "Create, store and sync passwords." }
note = { vi = "Chỉ cho cả nhà.", en = "For the family only." }

[[apps.tip.items]]
label = { vi = "Tự điền", en = "Autofill" }
text = { vi = "ứng dụng và tiện ích Bitwarden", en = "the Bitwarden apps and extension" }

[[apps.tip.items]]
label = "2FA"
text = { vi = "mã xác thực hai lớp", en = "two-factor codes" }
"#;
    let loaded = load_str(&format!("{HEAD}{APP}{tip}"), "t.toml").unwrap();
    assert!(loaded.warnings.is_empty(), "{}", render(&loaded.warnings));
    let t = loaded.config.apps[0].tip.as_ref().expect("tip");
    assert_eq!(
        t.title.get_ref().get(Lang::En),
        "Vaultwarden — a private password manager"
    );
    assert_eq!(t.items.len(), 2);
    assert_eq!(t.items[1].label.get_ref().get(Lang::Vi), "2FA");
    assert_eq!(
        t.note.as_ref().unwrap().get_ref().get(Lang::Vi),
        "Chỉ cho cả nhà."
    );

    // the title alone is enough
    let only = "\n[apps.tip]\ntitle = { vi = \"Két mật khẩu\", en = \"Password vault\" }\n";
    let cfg = load_str(&format!("{HEAD}{APP}{only}"), "t.toml")
        .unwrap()
        .config;
    let t = cfg.apps[0].tip.as_ref().unwrap();
    assert!(t.lede.is_none() && t.note.is_none() && t.items.is_empty());

    // no title, an unknown key, an empty text, a missing English text
    let p = one_error(&format!("{APP}\n[apps.tip]\nlede = \"x\"\n"));
    assert!(p.message().contains("title"), "{p}");
    let p = one_error(&format!("{APP}{only}badge = \"QHome\"\n"));
    assert!(p.message().contains("badge"), "{p}");
    let p = one_error(&format!(
        "{APP}{only}\n[[apps.tip.items]]\nlabel = {{ vi = \" \", en = \"X\" }}\ntext = \"y\"\n"
    ));
    assert!(
        p.message()
            .contains("app `passwords`: `tip`.items[1].label: the `vi` text is empty"),
        "{p}"
    );
    let p = problems(&format!(
        "{APP}{only}note = {{ vi = \"Chỉ cho cả nhà.\" }}\n"
    ));
    assert_eq!(p.len(), 1, "{}", render(&p));
    assert!(
        !p[0].is_error() && p[0].message().contains("`tip`.note: no `en` text"),
        "{}",
        p[0]
    );

    // each text within its line's room, at most ten items
    let long = "ầ".repeat(81);
    let p = one_error(&format!(
        "{APP}\n[apps.tip]\ntitle = {{ vi = \"{long}\", en = \"Vault\" }}\n"
    ));
    assert!(
        p.message()
            .contains("`tip`.title: the `vi` text has 81 characters, more than 80"),
        "{p}"
    );
    let item = "\n[[apps.tip.items]]\nlabel = \"A\"\ntext = \"b\"\n";
    let p = one_error(&format!("{APP}{only}{}", item.repeat(11)));
    assert!(p.message().contains("11 items, more than 10"), "{p}");
    assert!(problems(&format!("{APP}{only}{}", item.repeat(10))).is_empty());
}

// --- R2 keys (R2-PLAN § 2.4): one test per key ------------------------------

#[test]
fn scene_landmarks_are_known_ids_listed_once() {
    let cfg = |body: &str| load_str(&format!("{HEAD}{body}"), "t.toml").map(|l| l.config);
    let picked = cfg("[scene]\nlandmarks = [\"cau-rong\", \"landmark-81\"]\n").unwrap();
    let ids: Vec<&str> = picked
        .scene
        .landmarks
        .iter()
        .map(|l| l.get_ref().id())
        .collect();
    assert_eq!(ids, ["cau-rong", "landmark-81"], "order is the file's");
    assert!(
        cfg("[scene]\nlandmarks = []\n")
            .unwrap()
            .scene
            .landmarks
            .is_empty()
    );

    let p = one_error("[scene]\nlandmarks = [\"eiffel\", \"ben-thanh\"]\n");
    assert!(p.message().contains("unknown variant `ben-thanh`"), "{p}");
    for id in Landmark::ALL {
        assert!(
            p.message().contains(id.id()),
            "the known ids are listed: {p}"
        );
    }
    let p = one_error("[scene]\nlandmarks = [\"eiffel\", \"big-ben\", \"eiffel\"]\n");
    assert!(p.message().contains("lists `eiffel` twice"), "{p}");
    assert_eq!(
        p.location().unwrap().column,
        35,
        "points at the second one: {p}"
    );
}

#[test]
fn scene_life_is_a_switch() {
    let cfg = load_str(&format!("{HEAD}[scene]\nlife = false\n"), "t.toml")
        .unwrap()
        .config;
    assert!(!cfg.scene.life && cfg.scene.rain);
    let p = one_error("[scene]\nlife = \"yes\"\n");
    assert!(p.message().contains("expected a boolean"), "{p}");
}

#[test]
fn scene_life_gap_is_a_range_of_seconds() {
    for ok in ["[30, 3600]", "[90, 90]"] {
        assert!(
            problems(&format!("[scene]\nlife_gap_s = {ok}\n")).is_empty(),
            "{ok}"
        );
    }
    for bad in ["[10, 60]", "[200, 100]", "[60, 4000]"] {
        let p = one_error(&format!("[scene]\nlife_gap_s = {bad}\n"));
        assert!(
            p.message()
                .contains("is not a range of seconds from 30 to 3600"),
            "{bad}: {p}"
        );
        assert_eq!(line(&p), 4, "{p}");
    }
    for bad in ["[]", "[60]", "[60, 120, 180]", "60", "[60, -1]"] {
        let p = one_error(&format!("[scene]\nlife_gap_s = {bad}\n"));
        assert_eq!(line(&p), 4, "{bad}: {p}");
    }
}

#[test]
fn scene_rain_is_a_switch() {
    let cfg = load_str(&format!("{HEAD}[scene]\nrain = false\n"), "t.toml")
        .unwrap()
        .config;
    assert!(!cfg.scene.rain && cfg.scene.life);
    let p = one_error("[scene]\nrain = 1\n");
    assert!(p.message().contains("expected a boolean"), "{p}");
    let p = one_error("[scene]\nsnow = true\n");
    assert!(p.message().contains("unknown field `snow`"), "{p}");
}

#[test]
fn mascot_show_and_hints_are_switches() {
    let cfg = load_str(&format!("{HEAD}[mascot]\nshow = true\n"), "t.toml")
        .unwrap()
        .config;
    assert!(cfg.mascot.show && cfg.mascot.hints);
    let cfg = load_str(&format!("{HEAD}[mascot]\nhints = false\n"), "t.toml")
        .unwrap()
        .config;
    assert!(!cfg.mascot.show && !cfg.mascot.hints);
    for bad in ["show = \"off\"", "hints = 0"] {
        let p = one_error(&format!("[mascot]\n{bad}\n"));
        assert!(p.message().contains("expected a boolean"), "{bad}: {p}");
    }
    let p = one_error("[mascot]\nname = \"ngựa\"\n");
    assert!(p.message().contains("unknown field `name`"), "{p}");
}

#[test]
fn idle_after_min_is_checked() {
    for (body, minutes) in [("after_min = 0", 0), ("after_min = 1440", 1440)] {
        let cfg = load_str(&format!("{HEAD}[idle]\n{body}\n"), "t.toml")
            .unwrap()
            .config;
        assert_eq!(*cfg.idle.after_min.get_ref(), minutes);
    }
    let p = one_error("[idle]\nafter_min = 1441\n");
    assert!(p.message().contains("more than 1440 minutes"), "{p}");
    assert_eq!(line(&p), 4, "{p}");
    let p = one_error("[idle]\nafter_min = -1\n");
    assert!(p.is_error(), "{p}");
}

#[test]
fn pwa_enabled_is_a_switch() {
    let cfg = load_str(&format!("{HEAD}[pwa]\nenabled = false\n"), "t.toml")
        .unwrap()
        .config;
    assert!(!cfg.pwa.enabled);
    let p = one_error("[pwa]\nenabled = \"no\"\n");
    assert!(p.message().contains("expected a boolean"), "{p}");
}

fn occasion_with(extra: &str) -> String {
    format!(
        "\n[[occasions]]\nid = \"noel\"\nname = {{ vi = \"Giáng sinh\", en = \"Christmas\" }}\nsolar = \"12-25\"\n{extra}\n"
    )
}

#[test]
fn occasion_outfit_is_built_in() {
    let cfg = load_str(
        &format!("{HEAD}{}", occasion_with("outfit = \"non-la\"")),
        "t.toml",
    )
    .unwrap()
    .config;
    assert_eq!(cfg.occasions[0].outfit, Some(Outfit::NonLa));
    assert_eq!(Outfit::NonLa.id(), "non-la");
    let p = one_error(&occasion_with("outfit = \"crown\""));
    assert!(p.message().contains("unknown variant `crown`"), "{p}");
    assert!(
        p.message().contains("tet-duong-lich"),
        "the known ids are listed: {p}"
    );
}

#[test]
fn effect_lasts_needs_an_effect_that_falls() {
    for (effect, ok) in [
        ("effect = \"snow\"", true),
        ("effect = \"petal\"", true),
        ("effect = \"mai\"", true),
        ("effect = \"bat\"", false),
        ("", false),
    ] {
        let body = occasion_with(&format!("{effect}\neffect_lasts = true"));
        if ok {
            assert!(problems(&body).is_empty(), "{effect}");
        } else {
            let p = one_error(&body);
            assert!(p.message().contains("needs an effect that falls"), "{p}");
        }
    }
}

#[test]
fn occasion_decoration_is_built_in() {
    let cfg = load_str(
        &format!("{HEAD}{}", occasion_with("decoration = \"trung-thu\"")),
        "t.toml",
    )
    .unwrap()
    .config;
    assert_eq!(cfg.occasions[0].decoration, Some(Decoration::TrungThu));
    assert_eq!(Decoration::TrungThu.id(), "trung-thu");
    assert_eq!(Decoration::CoDo.id(), "co-do");
    let p = one_error(&occasion_with("decoration = \"balloons\""));
    assert!(p.message().contains("unknown variant `balloons`"), "{p}");
}

#[test]
fn occasion_greeting_is_short_text_in_both_languages() {
    let ok =
        occasion_with("greeting = { vi = \"Giáng sinh an lành!\", en = \"Merry Christmas!\" }");
    assert!(problems(&ok).is_empty());
    // 60 characters is the limit, counted in characters, not bytes.
    let sixty = "ầ".repeat(60);
    assert!(problems(&occasion_with(&format!("greeting = \"{sixty}\""))).is_empty());

    let p = one_error(&occasion_with(&format!(
        "greeting = {{ vi = \"{sixty}ầ\", en = \"Hi\" }}"
    )));
    assert!(
        p.message()
            .contains("occasion `noel`: `greeting`: the `vi` text has 61 characters, more than 60"),
        "{p}"
    );
    let p = one_error(&occasion_with("greeting = { vi = \" \", en = \"Hi\" }"));
    assert!(
        p.message().contains("`greeting`: the `vi` text is empty"),
        "{p}"
    );
    let p = problems(&occasion_with("greeting = { vi = \"Chúc mừng!\" }"));
    assert_eq!(p.len(), 1, "{}", render(&p));
    assert_eq!(p[0].severity(), Severity::Warning);
    assert!(p[0].message().contains("no `en` text"), "{}", p[0]);
}
