//! Shared application state handed to every handler: the active config
//! (swapped whole on reload), the UI strings, the assets, the data hub with
//! its health checker, the clock and the security policy.

use std::sync::{Arc, RwLock};

use qdash_config::Config;
use qdash_data::clock::SharedClock;
use qdash_data::health::{self, Health};
use qdash_data::hub::Hub;
use qplat_web::assets::Assets;
use qplat_web::i18n::I18n;
use qplat_web::security::{Policy, PolicyHandle, Sources};

/// The Fluent files, embedded (ARCHITECTURE-D0 § 6).
pub const LOCALES: [(&str, &str); 2] = [
    (
        "vi",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/vi/main.ftl"
        )),
    ),
    (
        "en",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../locales/en/main.ftl"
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
}

pub struct Shared {
    config: RwLock<Arc<Config>>,
    pub i18n: I18n,
    pub assets: Assets,
    pub hub: Hub,
    pub health: Health,
    pub clock: SharedClock,
    pub policy: PolicyHandle,
    pub hooks: Hooks,
    pub not_found: crate::routes::pages::NotFoundCache,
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
    /// with `check` the health scheduler starts at once.
    pub fn new(
        config: Arc<Config>,
        assets: Assets,
        hub: Hub,
        hooks: Hooks,
        check: bool,
    ) -> Result<Self, String> {
        let i18n = i18n()?;
        let policy = PolicyHandle::new(policy(&assets, &config)?);
        let clock = hub.clock().clone();
        let health = Health::new(clock.clone(), hub.http().clone());
        let state = Self(Arc::new(Shared {
            config: RwLock::new(config.clone()),
            i18n,
            assets,
            hub,
            health,
            clock,
            policy,
            hooks,
            not_found: Default::default(),
        }));
        state.apply_health(&config, check);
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

    /// Swaps in a reloaded config: new policy, new health targets (unchanged
    /// services keep their state).
    pub fn apply(&self, config: Arc<Config>) -> Result<(), String> {
        let policy = policy(&self.assets, &config)?;
        log::info!("page CSP: {}", policy.page_csp());
        self.policy.replace(policy);
        *self.0.config.write().unwrap_or_else(|e| e.into_inner()) = config.clone();
        self.apply_health(&config, true);
        Ok(())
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
            self.health
                .apply(&self.hub, targets, interval, &self.hooks.never);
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
}
