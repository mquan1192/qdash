//! Shared application state handed to every handler: the active config
//! (swapped whole on reload), the UI strings, the assets, the data hub with
//! its health checker, the clock and the security policy.

use std::sync::{Arc, RwLock};

use qdash_config::Config;
use qdash_data::clock::SharedClock;
use qdash_data::health::{self, Health};
use qdash_data::hub::Hub;
use qdash_data::sources::{self as data_sources, Overrides, Slots};
use qplat_web::assets::Assets;
use qplat_web::i18n::I18n;
use qplat_web::security::{Policy, PolicyHandle, Sources};

/// Names of the Fluent files of each language, one per card slice
/// (R1-PLAN § 1): `locales/<lang>/<name>.ftl`. A test checks that every
/// file on disk is embedded.
pub const LOCALE_FILES: [&str; 11] = [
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
];

/// The Fluent files, embedded (ARCHITECTURE-D0 § 6), in [`LOCALE_FILES`]
/// order, Vietnamese first.
pub const LOCALES: [(&str, &str); 22] = [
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

fn sources(config: &Config) -> Sources {
    Sources {
        img_src: config.image_origins(),
        frame_src: config.frame_origins(),
        form_action: config.form_origins(),
        trusted_types: vec!["qdash-sw".to_owned()],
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
    /// app stays `unknown` and every source holds its disk copy.
    pub fn new(
        config: Arc<Config>,
        assets: Assets,
        hub: Hub,
        mut hooks: Hooks,
        check: bool,
    ) -> Result<Self, String> {
        if !check {
            hooks.sources.never = vec!["*".to_owned()];
        }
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

    /// Swaps in a reloaded config: new policy, new health targets and source
    /// jobs (unchanged services and sources keep their state).
    pub fn apply(&self, config: Arc<Config>) -> Result<(), String> {
        let policy = policy(&self.assets, &config)?;
        log::info!("page CSP: {}", policy.page_csp());
        self.policy.replace(policy);
        *self.0.config.write().unwrap_or_else(|e| e.into_inner()) = config.clone();
        self.apply_health(&config, true);
        self.apply_sources(&config);
        Ok(())
    }

    fn apply_sources(&self, config: &Config) {
        let slots = data_sources::apply(&self.hub, config, &self.hooks.sources);
        *self.0.sources.write().unwrap_or_else(|e| e.into_inner()) = slots;
    }

    fn apply_health(&self, config: &Config, check: bool) {
        let mut targets = health::targets(config);
        for t in &mut targets {
            if let Some((_, url)) = self.hooks.checks.iter().find(|(id, _)| *id == t.id) {
                t.url.clone_from(url);
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;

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
