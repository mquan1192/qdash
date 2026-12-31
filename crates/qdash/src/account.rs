//! Sign-in through QHome ID and the pets of the people who signed in (owner,
//! 28/12/2026). Off unless `[account] enabled = true` and the `QID_*`
//! variables are set. When it is on but cannot start, the page runs as it
//! does for a guest and the log says why.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::FromRef;
use qdash_data::pets::Pets;
use qid_client::{Access, Config, Qid};

use crate::state::AppState;

/// The site id of the home page at the sign-in service.
const SITE: &str = "dashboard";
/// How often the daily copy is looked at.
const COPY_CHECK: Duration = Duration::from_secs(3600);

/// Sign-in and storage, for the routes of `routes::api::pet`.
#[derive(Clone)]
pub struct Account {
    pub qid: Qid,
    pub pets: Arc<Pets>,
}

impl Account {
    /// From the environment (`QID_CLIENT_ID`, `QID_CLIENT_SECRET`,
    /// `QID_REDIRECT_URL`; optional `QID_IDP_HINT`, `QID_ISSUER`).
    pub fn from_env(data_dir: &Path) -> Result<Self, String> {
        Self::new(Config::from_env(SITE, Access::OpenByDefault)?, data_dir)
    }

    pub fn new(config: Config, data_dir: &Path) -> Result<Self, String> {
        Ok(Self {
            qid: Qid::new(config)?,
            pets: Arc::new(Pets::new(data_dir)),
        })
    }
}

/// The state of the routes that need a signed-in person.
#[derive(Clone)]
pub struct Signed {
    pub app: AppState,
    pub account: Account,
}

impl FromRef<Signed> for Qid {
    fn from_ref(s: &Signed) -> Self {
        s.account.qid.clone()
    }
}

/// Keeps one copy of the pets per local day, until the runtime ends. A stop
/// in the middle leaves an unfinished folder that the next copy replaces.
pub async fn copy_daily(app: AppState, pets: Arc<Pets>) {
    let mut tick = tokio::time::interval(COPY_CHECK);
    loop {
        tick.tick().await;
        let offset = app.config().utc_offset_minutes();
        let date = qplat_astro::LocalTime::from_unix(app.now(), offset).date;
        let day = format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day());
        let pets = Arc::clone(&pets);
        match tokio::task::spawn_blocking(move || pets.copy(&day)).await {
            Ok(Ok(true)) => log::info!("accounts: daily copy made"),
            Ok(Ok(false)) => {}
            Ok(Err(e)) => log::error!("accounts: daily copy failed: {e}"),
            Err(e) => log::error!("accounts: daily copy stopped: {e}"),
        }
    }
}
