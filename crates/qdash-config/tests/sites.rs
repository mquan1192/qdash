//! The host's site list (T-102): parsing, fail-soft reading, link
//! precedence, icon mapping, added sites, local checks kept out of sight,
//! and the new config keys.

use std::path::Path;

use qdash_config::model::AppKind;
use qdash_config::sites::{self, Env, Site};
use qdash_config::{Config, Lang, load_str};

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

/// The shape of the generated list (`version: 1`, a note, sorted keys).
const LIST: &str = r#"{
  "_note": "generated; do not edit",
  "sites": [
    { "access": false, "description": "Tra cứu văn bản pháp luật Việt Nam", "icon": "scale",
      "id": "qlaw", "name": "QLaw", "url": "https://qlaw.qhome.cloud/" },
    { "access": false, "description": "Tử vi, lịch, chọn ngày", "icon": "yin-yang",
      "id": "khk", "name": "Khảo Huyền Kinh", "url": "https://khk.qhome.cloud/" },
    { "access": false, "description": "Báo cáo chứng khoán hằng ngày", "icon": "chart",
      "id": "qstock", "name": "Q Stock", "url": "https://stock.qhome.cloud/" },
    { "access": true, "description": "Sổ tay gia đình", "icon": "book",
      "id": "family", "name": "QFamily", "url": "https://family.qhome.cloud/" },
    { "access": false, "description": "Sức khỏe", "icon": "heart",
      "id": "health", "name": "QHealth", "url": "https://qhealth.qhome.cloud/" }
  ],
  "version": 1
}"#;

fn example() -> Config {
    load_str(EXAMPLE, "example.toml")
        .expect("example loads")
        .config
}

fn list() -> Vec<Site> {
    let (sites, warnings) = sites::parse(LIST, "sites.json").expect("list parses");
    assert!(warnings.is_empty(), "{warnings:?}");
    sites
}

fn app<'a>(config: &'a Config, id: &str) -> &'a qdash_config::model::App {
    config
        .apps
        .iter()
        .find(|a| a.id.get_ref() == id)
        .unwrap_or_else(|| panic!("app {id}"))
}

fn check_url(config: &Config, id: &str) -> Option<String> {
    app(config, id)
        .check
        .as_ref()
        .and_then(|c| c.url.as_ref())
        .map(|u| u.get_ref().clone())
}

#[test]
fn parses_the_generated_list() {
    let sites = list();
    assert_eq!(sites.len(), 5);
    let khk = sites.iter().find(|s| s.id == "khk").unwrap();
    assert_eq!(khk.name, "Khảo Huyền Kinh");
    assert_eq!(khk.description, "Tử vi, lịch, chọn ngày");
    assert_eq!(khk.icon, "yin-yang");
    assert_eq!(khk.url, "https://khk.qhome.cloud/");
    assert!(!khk.access);
    assert!(khk.public, "an entry without `public` is public");
    assert!(sites.iter().find(|s| s.id == "family").unwrap().access);
}

#[test]
fn a_broken_file_is_one_warning_and_no_sites() {
    for (text, says) in [
        ("{ not json", "not valid JSON"),
        (r#"{ "version": 2, "sites": [] }"#, "version 2 is not known"),
        (r#"{ "sites": [] }"#, "no `version`"),
        (r#"{ "version": "1", "sites": [] }"#, "no `version`"),
        (r#"{ "version": 1 }"#, "no `sites`"),
        (r#"[1, 2]"#, "no `version`"),
    ] {
        let warning = sites::parse(text, "sites.json").expect_err(text);
        assert!(warning.contains(says), "{text}: {warning}");
        assert!(warning.contains("the configured apps stay"), "{warning}");
    }
    let missing = Path::new("/nonexistent/qdash-test/sites.json");
    let warning = sites::read(missing).expect_err("missing file");
    assert!(warning.contains("cannot read it"), "{warning}");

    let dir = std::env::temp_dir().join(format!("qdash-sites-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let big = dir.join("big.json");
    std::fs::write(&big, vec![b' '; sites::MAX_BYTES as usize + 1]).unwrap();
    assert!(
        sites::read(&big)
            .expect_err("too large")
            .contains("larger than")
    );
    let good = dir.join("sites.json");
    std::fs::write(&good, LIST).unwrap();
    assert_eq!(sites::read(&good).expect("reads").0, list());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bad_entries_are_skipped_with_a_warning() {
    let text = r#"{ "version": 1, "sites": [
      { "id": "plain", "name": "Plain", "url": "http://plain.qhome.cloud/" },
      { "id": "Bad_Id", "name": "Bad", "url": "https://bad.qhome.cloud/" },
      { "id": "noname", "name": " ", "url": "https://noname.qhome.cloud/" },
      { "id": "nourl", "name": "No URL" },
      { "id": "ok", "name": "OK", "url": "https://ok.qhome.cloud/" },
      { "id": "ok", "name": "OK again", "url": "https://ok2.qhome.cloud/" },
      "not an object"
    ] }"#;
    let (sites, warnings) = sites::parse(text, "sites.json").expect("the file parses");
    assert_eq!(
        sites.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["ok"]
    );
    assert_eq!(warnings.len(), 6, "{warnings:#?}");
    assert!(
        warnings[0].contains("not an https:// address"),
        "{}",
        warnings[0]
    );
    assert!(warnings[1].contains("not an id"));
    assert!(warnings[2].contains("no name"));
    assert!(warnings[3].contains("entry 3 skipped"));
    assert!(warnings[4].contains("listed twice"));
}

#[test]
fn icons_map_to_embedded_drawings() {
    assert_eq!(sites::icon("scale"), "qlaw");
    assert_eq!(sites::icon("yin-yang"), "qmystic");
    assert_eq!(sites::icon("chart"), "qstock");
    assert_eq!(sites::icon("heart"), "qhealth");
    for other in ["book", "", "home", "https://example.org/x.svg"] {
        assert_eq!(sites::icon(other), sites::GENERIC_ICON, "{other}");
    }
}

#[test]
fn env_ids_are_upper_case_with_underscores() {
    assert_eq!(sites::env_id("khk"), "KHK");
    assert_eq!(sites::env_id("q-stock-2"), "Q_STOCK_2");
}

#[test]
fn without_list_or_variables_the_config_is_unchanged() {
    let config = example();
    let r = sites::resolve(&config, None, &Env::default());
    assert!(r.warnings.is_empty() && r.probes.is_empty());
    assert_eq!(r.config.apps.len(), config.apps.len());
    for (a, b) in r.config.apps.iter().zip(&config.apps) {
        assert_eq!(a.id.get_ref(), b.id.get_ref());
        assert_eq!(a.href.get_ref(), b.href.get_ref());
        assert_eq!(
            check_url(&r.config, a.id.get_ref()),
            check_url(&config, b.id.get_ref())
        );
        assert!(!a.listed.access && !a.listed.added);
    }
}

#[test]
fn link_precedence_is_variable_then_list_then_href() {
    let config = example();
    let sites = list();
    let env = Env::from_pairs([
        ("QHOME_URL_KHK", "https://tuvi.example.org/"),
        ("QHOME_URL_QSTOCK", "http://stock.qhome.cloud/"), // not https: ignored
        ("PATH", "/usr/bin"),                              // not a site variable
    ]);
    let r = sites::resolve(&config, Some(&sites), &env);
    // variable
    let astro = app(&r.config, "astrology");
    assert_eq!(astro.href.get_ref(), "https://tuvi.example.org/");
    assert_eq!(
        check_url(&r.config, "astrology").as_deref(),
        Some("https://tuvi.example.org/healthz")
    );
    // the tile keeps its own names, hints, icon and its expected status
    assert_eq!(astro.name.get_ref().get(Lang::Vi), "Tử Vi");
    assert_eq!(astro.name.get_ref().get(Lang::En), "Astrology");
    assert_eq!(astro.icon.get_ref(), "qmystic");
    assert_eq!(
        astro.hint_in(Lang::En),
        Some("QMystic: birth charts, choosing days")
    );
    let expect = astro.check.as_ref().and_then(|c| c.expect.as_ref());
    assert_eq!(expect.map(|e| e.get_ref().clone()), Some(vec![200]));
    // list
    assert_eq!(
        app(&r.config, "law").href.get_ref(),
        "https://qlaw.qhome.cloud/"
    );
    assert_eq!(
        check_url(&r.config, "law").as_deref(),
        Some("https://qlaw.qhome.cloud/healthz")
    );
    // a bad variable falls back to the list, with a warning that names the
    // variable only
    assert_eq!(
        app(&r.config, "stocks").href.get_ref(),
        "https://stock.qhome.cloud/"
    );
    assert_eq!(r.warnings.len(), 1, "{:?}", r.warnings);
    assert!(r.warnings[0].contains("QHOME_URL_QSTOCK"));
    assert!(!r.warnings[0].contains("http://"));
    // href: an app without `site` is untouched
    assert_eq!(
        app(&r.config, "passwords").href.get_ref(),
        "https://luupass.qhome.cloud"
    );
    assert_eq!(check_url(&r.config, "passwords"), None);
    // the variable alone works without a list
    let alone = sites::resolve(&config, None, &env);
    assert_eq!(
        app(&alone.config, "astrology").href.get_ref(),
        "https://tuvi.example.org/"
    );
    assert_eq!(
        app(&alone.config, "law").href.get_ref(),
        "https://qlaw.qhome.cloud/"
    );
}

#[test]
fn a_named_site_missing_from_the_list_keeps_its_link_with_a_warning() {
    let config = example();
    let only_qlaw: Vec<Site> = list().into_iter().filter(|s| s.id == "qlaw").collect();
    let r = sites::resolve(&config, Some(&only_qlaw), &Env::default());
    assert_eq!(
        app(&r.config, "astrology").href.get_ref(),
        "https://qmystic.qhome.cloud/"
    );
    assert_eq!(
        check_url(&r.config, "astrology").as_deref(),
        Some("https://qmystic.qhome.cloud/healthz")
    );
    assert_eq!(r.warnings.len(), 3, "{:?}", r.warnings); // khk, qstock and health
    assert!(r.warnings[0].contains("`astrology` names site `khk`"));
}

#[test]
fn public_sites_no_app_names_are_added_after_the_own_apps() {
    let config = example();
    let mut sites = list();
    sites.push(Site {
        id: "private".into(),
        name: "Private".into(),
        description: String::new(),
        icon: String::new(),
        url: "https://private.qhome.cloud/".into(),
        access: true,
        public: false,
    });
    sites.push(Site {
        id: "passwords".into(), // an id the config already uses
        name: "Clash".into(),
        description: String::new(),
        icon: String::new(),
        url: "https://clash.qhome.cloud/".into(),
        access: false,
        public: true,
    });
    sites.push(Site {
        id: "home".into(), // this page itself
        name: "QHome".into(),
        description: String::new(),
        icon: "home".into(),
        url: "https://qhome.cloud/".into(),
        access: false,
        public: true,
    });
    let env = Env::from_pairs([("QHOME_URL_FAMILY", "https://giadinh.qhome.cloud/")]);
    let r = sites::resolve(&config, Some(&sites), &env);
    let ids: Vec<&str> = r
        .config
        .apps
        .iter()
        .map(|a| a.id.get_ref().as_str())
        .collect();
    // khk, qlaw, qstock and health are named by tiles; private is not public; the
    // clash and the page itself are left out
    assert_eq!(
        ids,
        [
            "astrology",
            "law",
            "plans",
            "stocks",
            "health",
            "family",
            "passwords",
            "files",
            "photos",
            "music",
            "films"
        ]
    );
    assert_eq!(r.warnings.len(), 1, "{:?}", r.warnings);
    assert!(r.warnings[0].contains("`passwords`"));

    let family = app(&r.config, "family");
    assert_eq!(family.kind, AppKind::Own);
    assert!(family.listed.added && family.listed.access);
    assert_eq!(family.href.get_ref(), "https://giadinh.qhome.cloud/");
    assert_eq!(
        check_url(&r.config, "family").as_deref(),
        Some("https://giadinh.qhome.cloud/healthz")
    );
    assert_eq!(family.icon.get_ref(), sites::GENERIC_ICON);
    assert_eq!(family.name.get_ref().get(Lang::Vi), "QFamily");
    assert_eq!(family.name.get_ref().get(Lang::En), "QFamily");
    // Vietnamese: the description; English: no Vietnamese text at all
    assert_eq!(family.hint_in(Lang::Vi), Some("Sổ tay gia đình"));
    assert_eq!(family.hint_in(Lang::En), None);
    assert_eq!(family.subtitle.get_ref().get(Lang::Vi), "Sổ tay gia đình");
    assert_eq!(
        family.subtitle.get_ref().get(Lang::En),
        "giadinh.qhome.cloud"
    );
    assert!(family.about.is_none());

    // the named tiles get the access flag of their site, not `added`
    let law = app(&r.config, "law");
    assert!(!law.listed.added && !law.listed.access);
}

#[test]
fn local_addresses_go_to_probes_only_and_are_never_printed() {
    let config = example();
    let secret = "http://local-probe.invalid:8090";
    let env = Env::from_pairs([
        ("QHOME_LOCAL_KHK", secret),
        ("QHOME_LOCAL_FAMILY", "http://local-probe.invalid:8093/"),
        ("QHOME_LOCAL_QLAW", "ftp://local-probe.invalid/"), // refused
    ]);
    let r = sites::resolve(&config, Some(&list()), &env);
    let probes: Vec<(&str, &str)> = r.probes.iter().map(|p| (p.app.as_str(), p.url())).collect();
    assert_eq!(
        probes,
        [
            ("astrology", "http://local-probe.invalid:8090/healthz"),
            ("family", "http://local-probe.invalid:8093/healthz"),
        ]
    );
    assert_eq!(r.warnings.len(), 1, "{:?}", r.warnings);
    assert!(r.warnings[0].contains("QHOME_LOCAL_QLAW"));
    // nowhere in the config, the warnings or any Debug output
    let printed = format!("{:?} {:?} {:?}", r.config, r.warnings, r.probes);
    let env_printed = format!("{env:?}");
    for text in [&printed, &env_printed] {
        assert!(!text.contains("local-probe"), "{text}");
    }
    assert!(env_printed.contains("QHOME_LOCAL_KHK"));
}

#[test]
fn new_keys_are_checked() {
    const HEAD: &str = r#"public_origin = "https://qhome.cloud"
place = { name = { vi = "TP.HCM", en = "Ho Chi Minh City" }, lat = 10.7769, lon = 106.7009 }
"#;
    let app = |id: &str, site: &str| {
        format!(
            "\n[[apps]]\nid = \"{id}\"\nkind = \"own\"\nname = \"A\"\nsubtitle = \"B\"\n\
             href = \"https://a.qhome.cloud/\"\nicon = \"qlaw\"\nsite = \"{site}\"\n"
        )
    };
    let errors = |body: &str| -> Vec<String> {
        match load_str(&format!("{HEAD}{body}"), "t.toml") {
            Ok(_) => Vec::new(),
            Err(p) => p.iter().map(|p| p.message().to_owned()).collect(),
        }
    };
    let ok = format!(
        "sites_file = \"/etc/qhome/sites.json\"\n{}",
        app("a", "khk")
    );
    assert!(errors(&ok).is_empty(), "{:?}", errors(&ok));
    let loaded = load_str(&format!("{HEAD}{ok}"), "t.toml").unwrap().config;
    assert_eq!(
        loaded.sites_file.as_ref().map(|f| f.get_ref().as_str()),
        Some("/etc/qhome/sites.json")
    );
    assert_eq!(
        errors("sites_file = \"sites.json\"\n"),
        ["`sites_file` is not an absolute path: \"sites.json\""]
    );
    assert_eq!(
        errors(&app("a", "KHK")),
        ["app `a`: site \"KHK\" is not a site id"]
    );
    assert_eq!(
        errors(&format!("{}{}", app("a", "khk"), app("b", "khk"))),
        ["app `b`: site `khk` is already named by app `a`"]
    );
    // the example names four sites and loads without a problem
    let loaded = load_str(EXAMPLE, "example.toml").unwrap();
    let named: Vec<&str> = loaded
        .config
        .apps
        .iter()
        .filter_map(|a| a.site.as_ref().map(|s| s.get_ref().as_str()))
        .collect();
    assert_eq!(named, ["khk", "qlaw", "qstock", "health"]);
    assert!(
        loaded.config.sites_file.is_none(),
        "commented out in the example"
    );
}
