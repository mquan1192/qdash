//! Shared application state handed to every handler: the active config
//! (swapped whole on reload), the UI strings, the assets, the data hub with
//! its health checker, the clock and the security policy.

use std::sync::{Arc, OnceLock, RwLock};

use qdash_config::Config;
use qdash_config::sites::{self, LocalProbe};
use qdash_data::clock::SharedClock;
use qdash_data::health::{self, Health};
use qdash_data::hub::Hub;
use qdash_data::sources::{self as data_sources, Overrides, Slots};
use qplat_web::assets::Assets;
use qplat_web::i18n::I18n;
use qplat_web::security::{Policy, PolicyHandle, Sources};

use crate::account::Account;

/// Names of the Fluent files of each language, one per card slice
/// (R1-PLAN § 1): `locales/<lang>/<name>.ftl`. A test checks that every
/// file on disk is embedded.
pub const LOCALE_FILES: [&str; 12] = [
    "main",
    "chrome",
    "today",
    "door",
    "markets",
    "calendar",
    "rain",
    "news",
    "bookmarks",
    "footer",
    "states",
    "account",
];

/// The Fluent files, embedded (ARCHITECTURE-D0 § 6), in [`LOCALE_FILES`]
/// order, Vietnamese first.
pub const LOCALES: [(&str, &str); 24] = [
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/main.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/chrome.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/today.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/door.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/markets.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/calendar.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/rain.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/news.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/bookmarks.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/footer.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/states.ftl"
        )),
    ),
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/account.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/main.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/chrome.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/today.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/door.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/markets.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/calendar.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/rain.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/news.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/bookmarks.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/footer.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/states.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/account.ftl"
        )),
    ),
];

/// The UI strings of both languages, Vietnamese as the fallback.
pub fn i18n() -> Result<I18n, String> {
    I18n::new(&LOCALES, "vi").map_err(|e| format!("locale files: {e}"))
}

/// The page policy for a config: frame, image and form origins come from it
/// (ARCHITECTURE-D0 § 8, decision 7).
pub fn policy(assets: &Assets, config: &Config) -> Result<Policy, String> {
    Policy::new(assets.boot_script(), &sources(config)).map_err(|e| e.join("; "))
}

/// Where the sign-in service lives unless `QID_ISSUER` says otherwise (the
/// default of `vendor/qid-client`).
const SIGN_IN: &str = "https://id.qhome.cloud";

/// The frames of the config, plus, with sign-in on, the page itself and the
/// sign-in service: the library asks there in a hidden frame, so that a
/// visitor signed in on another QHome site is signed in here without the page
/// changing.
fn frames(config: &Config) -> Vec<String> {
    let mut frames = config.frame_origins();
    if config.account.enabled {
        let issuer = std::env::var("QID_ISSUER")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| SIGN_IN.to_owned());
        // an http issuer is a test server; the policy lists https only
        if qplat_web::security::origin(&issuer).is_ok() {
            frames.push(issuer);
        }
    }
    frames
}

fn sources(config: &Config) -> Sources {
    Sources {
        img_src: config.image_origins(),
        frame_src: frames(config),
        frame_self: config.account.enabled,
        form_action: config.form_origins(),
        trusted_types: vec!["qdash-sw".to_owned()],
        hsts_max_age_s: config.hsts_max_age_s.as_ref().map(|s| *s.get_ref()),
    }
}

/// Whether the page policy can be built from `config`: the origin check
/// `serve` runs, shared by `check-config` so both refuse the same files
/// (R0 security review m3). Fails with every problem.
pub fn check_policy(config: &Config) -> Result<(), Vec<String>> {
    Policy::new("", &sources(config))
        .map(drop)
        .map_err(|problems| {
            problems
                .iter()
                .map(|p| format!("error: content security policy: {p}"))
                .collect()
        })
}

/// What the test-hook build may change (feature `test-hooks`; the release
/// binary never has it).
#[derive(Clone, Debug, Default)]
pub struct Hooks {
    /// `id → url` replacing a check URL (plain `http://` to loopback allowed).
    pub checks: Vec<(String, String)>,
    /// Apps that are never checked (they stay `unknown`).
    pub never: Vec<String>,
    /// Data directory replacing the config's `data_dir` (a seeded one).
    pub data_dir: Option<std::path::PathBuf>,
    /// Source URL overrides and never-fetched sources.
    pub sources: Overrides,
    /// `QDASH_TEST_LIFE`, parsed: the fixed scene-life sequence the home
    /// page prints as `data-test-life`.
    pub life: Option<String>,
}

impl Hooks {
    /// Plain `http://` to loopback is needed by a check or source override.
    pub fn loopback(&self) -> bool {
        !self.checks.is_empty() || !self.sources.urls.is_empty()
    }
}

pub struct Shared {
    config: RwLock<Arc<Config>>,
    /// The typed slot of every configured source, swapped on reload.
    sources: RwLock<Slots>,
    pub i18n: I18n,
    pub assets: Assets,
    pub hub: Hub,
    pub health: Health,
    pub clock: SharedClock,
    pub policy: PolicyHandle,
    pub hooks: Hooks,
    pub not_found: crate::routes::pages::PageCache,
    /// `/` and `/en/` (R1-21 m4).
    pub home: crate::routes::pages::PageCache,
    /// `QHOME_URL_<ID>` and `QHOME_LOCAL_<ID>`, read once at start.
    site_env: sites::Env,
    /// Apps whose check asks a local address; swapped on reload. Read by the
    /// health targets only: never by a view, an answer or a log line.
    probes: RwLock<Vec<LocalProbe>>,
    /// Sign-in, set once before the router is built; empty: off.
    pub account: OnceLock<Account>,
}

/// Cheap to clone; one per router.
#[derive(Clone)]
pub struct AppState(Arc<Shared>);

impl std::ops::Deref for AppState {
    type Target = Shared;

    fn deref(&self) -> &Shared {
        &self.0
    }
}

impl AppState {
    /// Builds the state. Must run inside a Tokio runtime (the hub owns tasks);
    /// with `check` the health scheduler starts at once and the sources
    /// fetch. Without it (tests) nothing ever reaches the network: every
    /// app stays `unknown` and every source holds its disk copy. No site
    /// variables: see [`AppState::with_sites`].
    pub fn new(
        config: Arc<Config>,
        assets: Assets,
        hub: Hub,
        hooks: Hooks,
        check: bool,
    ) -> Result<Self, String> {
        Self::with_sites(config, assets, hub, hooks, check, sites::Env::default())
    }

    /// [`AppState::new`] with the site variables (`serve` passes the
    /// process environment); `config` is merged with its `sites_file` here
    /// and on every [`AppState::apply`].
    pub fn with_sites(
        config: Arc<Config>,
        assets: Assets,
        hub: Hub,
        mut hooks: Hooks,
        check: bool,
        site_env: sites::Env,
    ) -> Result<Self, String> {
        if !check {
            hooks.sources.never = vec!["*".to_owned()];
        }
        let (config, probes) = merge_sites(&config, &site_env);
        let i18n = i18n()?;
        let policy = PolicyHandle::new(policy(&assets, &config)?);
        let clock = hub.clock().clone();
        let health = Health::new(clock.clone(), hub.http().clone());
        let state = Self(Arc::new(Shared {
            config: RwLock::new(config.clone()),
            sources: RwLock::new(Slots::default()),
            i18n,
            assets,
            hub,
            health,
            clock,
            policy,
            hooks,
            not_found: Default::default(),
            home: Default::default(),
            site_env,
            probes: RwLock::new(probes),
            account: OnceLock::new(),
        }));
        state.apply_health(&config, check);
        state.apply_sources(&config);
        Ok(state)
    }

    /// The active config.
    pub fn config(&self) -> Arc<Config> {
        self.0
            .config
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// The slots of the configured sources (cheap to clone).
    pub fn sources(&self) -> Slots {
        self.0
            .sources
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Swaps in a reloaded config (merged with its site list, read again):
    /// new policy, new health targets and source jobs (unchanged services
    /// and sources keep their state).
    pub fn apply(&self, config: Arc<Config>) -> Result<(), String> {
        let (config, probes) = merge_sites(&config, &self.site_env);
        let policy = policy(&self.assets, &config)?;
        log::info!("page CSP: {}", policy.page_csp());
        self.policy.replace(policy);
        *self.0.config.write().unwrap_or_else(|e| e.into_inner()) = config.clone();
        *self.0.probes.write().unwrap_or_else(|e| e.into_inner()) = probes;
        self.apply_health(&config, true);
        self.apply_sources(&config);
        Ok(())
    }

    fn apply_sources(&self, config: &Config) {
        let slots = data_sources::apply(&self.hub, config, &self.hooks.sources);
        *self.0.sources.write().unwrap_or_else(|e| e.into_inner()) = slots;
    }

    fn apply_health(&self, config: &Config, check: bool) {
        let targets = {
            let probes = self.0.probes.read().unwrap_or_else(|e| e.into_inner());
            check_targets(config, &probes, &self.hooks)
        };
        let interval =
            std::time::Duration::from_secs(u64::from(*config.health.interval_s.get_ref()));
        if check {
            // test hooks: `*=never` checks no app at all
            let never = if self.hooks.never.iter().any(|id| id == "*") {
                targets.iter().map(|t| t.id.clone()).collect()
            } else {
                self.hooks.never.clone()
            };
            self.health.apply(&self.hub, targets, interval, &never);
        } else {
            // Every app is listed (unknown) but nothing is checked: tests.
            let all: Vec<String> = targets.iter().map(|t| t.id.clone()).collect();
            self.health.apply(&self.hub, targets, interval, &all);
        }
    }

    /// Wall clock now, Unix seconds.
    pub fn now(&self) -> i64 {
        self.clock.now().as_second()
    }

    /// Grows whenever a source slot or the app status may have changed (see
    /// `Hub::changes`); with the second and the config, the key of the page
    /// caches.
    pub fn data_generation(&self) -> u64 {
        self.hub.changes().wrapping_add(self.health.changes())
    }
}

/// The config with its site list and the site variables merged in, and
/// the local checks. Problems are logged as warnings (never with a local
/// address) and leave the configured apps as they are.
fn merge_sites(config: &Arc<Config>, env: &sites::Env) -> (Arc<Config>, Vec<LocalProbe>) {
    let list = config.sites_file.as_ref().and_then(|file| {
        match sites::read(std::path::Path::new(file.get_ref())) {
            Ok((list, warnings)) => {
                for w in &warnings {
                    log::warn!("{w}");
                }
                Some(list)
            }
            Err(w) => {
                log::warn!("{w}");
                None
            }
        }
    });
    let resolved = sites::resolve(config, list.as_deref(), env);
    for w in &resolved.warnings {
        log::warn!("{w}");
    }
    (Arc::new(resolved.config), resolved.probes)
}

/// The check of every app: its link or `check.url`, a local address from
/// `probes` (plain `http://` allowed), then the test hooks.
fn check_targets(config: &Config, probes: &[LocalProbe], hooks: &Hooks) -> Vec<health::Target> {
    let mut targets = health::targets(config);
    for t in &mut targets {
        if let Some(probe) = probes.iter().find(|p| p.app == t.id) {
            t.url = probe.url().to_owned();
            t.local = true;
        }
        if let Some((_, url)) = hooks.checks.iter().find(|(id, _)| *id == t.id) {
            t.url.clone_from(url);
            t.local = false;
        }
    }
    targets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_probes_replace_the_check_url_and_hooks_win() {
        let config = qdash_config::load_str(
            include_str!("../../../config/example/qdash.toml"),
            "example.toml",
        )
        .expect("example loads")
        .config;
        let env = sites::Env::from_pairs([
            ("QHOME_URL_KHK", "https://khk.qhome.cloud/"),
            ("QHOME_LOCAL_KHK", "http://local-probe.invalid:8090"),
            ("QHOME_LOCAL_QLAW", "http://local-probe.invalid:8092/"),
        ]);
        let (merged, probes) = merge_sites(&Arc::new(config), &env);
        let targets = check_targets(&merged, &probes, &Hooks::default());
        let astro = targets.iter().find(|t| t.id == "astrology").unwrap();
        assert_eq!(astro.url, "http://local-probe.invalid:8090/healthz");
        assert!(astro.local);
        let law = targets.iter().find(|t| t.id == "law").unwrap();
        assert_eq!(law.url, "http://local-probe.invalid:8092/healthz");
        // no local address for stocks: its configured check is used
        let stocks = targets.iter().find(|t| t.id == "stocks").unwrap();
        assert_eq!(stocks.url, "https://stock.qhome.cloud/healthz");
        assert!(!stocks.local);
        // the page link is the public one
        let app = merged.apps.iter().find(|a| a.id.get_ref() == "astrology");
        assert_eq!(app.unwrap().href.get_ref(), "https://khk.qhome.cloud/");

        let hooks = Hooks {
            checks: vec![("astrology".into(), "http://127.0.0.1:9/x".into())],
            ..Hooks::default()
        };
        let targets = check_targets(&merged, &probes, &hooks);
        let astro = targets.iter().find(|t| t.id == "astrology").unwrap();
        assert_eq!(
            (astro.url.as_str(), astro.local),
            ("http://127.0.0.1:9/x", false)
        );
    }

    #[test]
    fn every_locale_file_is_embedded() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
        for lang in ["vi", "en"] {
            let mut on_disk: Vec<String> = std::fs::read_dir(root.join(lang))
                .unwrap()
                .filter_map(|e| {
                    let p = e.unwrap().path();
                    (p.extension()? == "ftl").then(|| p.file_stem()?.to_str().map(str::to_owned))?
                })
                .collect();
            on_disk.sort();
            let mut embedded: Vec<String> = LOCALE_FILES.iter().map(|f| (*f).to_owned()).collect();
            embedded.sort();
            assert_eq!(on_disk, embedded, "locales/{lang}/ against LOCALE_FILES");
        }
        assert_eq!(LOCALES.len(), 2 * LOCALE_FILES.len());
        i18n().expect("every embedded file loads");
    }
}
