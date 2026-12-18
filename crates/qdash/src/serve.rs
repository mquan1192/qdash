//! `qdash serve`: load the config, start the `Hub`, bind the listener, drain on
//! `SIGTERM` within 5 s (ARCHITECTURE-D0 § 3, § 10).

use std::net::SocketAddr;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use qdash_config::reload::{Outcome, POLL_INTERVAL, Reloader};
use qdash_data::clock::{SharedClock, SystemClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::proxy::TrustedProxies;
use qplat_web::security::CspReports;

use crate::state::{AppState, Hooks};

/// Why `serve` stopped; the CLI maps it to an exit code.
#[derive(Debug)]
pub enum Error {
    /// The config file is invalid (exit code 2); every problem is printed.
    Config(String),
    /// Anything else (exit code 1).
    Runtime(String),
}

/// How long open connections may take to finish after `SIGTERM`.
const DRAIN: Duration = Duration::from_secs(5);

struct StdoutLogger;

impl log::Log for StdoutLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            println!("{} {}: {}", record.level(), record.target(), record.args());
        }
    }

    fn flush(&self) {}
}

static LOGGER: StdoutLogger = StdoutLogger;

/// Runs the server until `SIGTERM` or Ctrl-C.
pub fn run(path: &Path) -> Result<(), Error> {
    let _ = log::set_logger(&LOGGER).map(|()| log::set_max_level(log::LevelFilter::Info));
    let (reloader, warnings) = Reloader::start(path).map_err(|problems| {
        Error::Config(
            problems
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n\n"),
        )
    })?;
    for w in &warnings {
        log::warn!("{w}");
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| Error::Runtime(format!("runtime: {e}")))?;
    runtime.block_on(serve(reloader))
}

async fn serve(reloader: Reloader) -> Result<(), Error> {
    let config = reloader.current();
    let hooks = hooks();
    let clock = clock();
    let http = Http::new(HttpOptions {
        allow_loopback_http: !hooks.checks.is_empty(),
        ..HttpOptions::default()
    });
    let zone = Zone::from_minutes(config.utc_offset_minutes());
    let hub = Hub::new(clock, http, Store::new(&config.data_dir), zone);
    let assets = crate::assets::load().map_err(|e| Error::Runtime(format!("assets: {e}")))?;
    let state =
        AppState::new(config.clone(), assets, hub.clone(), hooks, true).map_err(Error::Runtime)?;
    log::info!("page CSP: {}", state.policy.current().page_csp());

    let load_time = LoadTime::default();
    load_time.set(unix(reloader.loaded_at()));
    let trusted = TrustedProxies::parse(config.trusted_proxies.iter().map(|p| p.get_ref()))
        .map_err(|e| Error::Runtime(e.join("; ")))?;

    let on_reload = {
        let state = state.clone();
        let load_time = load_time.clone();
        move |_trigger, outcome| match outcome {
            Outcome::Applied {
                config,
                warnings,
                loaded_at,
                needs_restart,
            } => {
                for w in &warnings {
                    log::warn!("{w}");
                }
                if !needs_restart.is_empty() {
                    log::warn!(
                        "config: {} change(s) need a restart",
                        needs_restart.join(", ")
                    );
                }
                match state.apply(config) {
                    Ok(()) => {
                        load_time.set(unix(loaded_at));
                        log::info!("config reloaded");
                    }
                    Err(e) => log::error!("config reload not applied: {e}"),
                }
            }
            Outcome::Rejected(problems) => {
                for p in &problems {
                    log::error!("{p}");
                }
                log::error!("config rejected; the last good config stays active");
            }
            Outcome::Unchanged => {}
        }
    };
    let _reload = reloader
        .spawn(POLL_INTERVAL, on_reload)
        .map_err(|e| Error::Runtime(format!("reload: {e}")))?;

    let app = crate::routes::router(state, load_time, CspReports::default())
        .layer(axum::Extension(trusted));
    let addr: SocketAddr = match std::env::var("QDASH_LISTEN") {
        Ok(v) => v
            .parse()
            .map_err(|_| Error::Runtime(format!("QDASH_LISTEN: {v:?} is not an address")))?,
        Err(_) => config.listen_addr(),
    };
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| Error::Runtime(format!("listen on {addr}: {e}")))?;
    log::info!(
        "qdash {} listening on http://{addr}",
        env!("CARGO_PKG_VERSION")
    );
    let server = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown());
    let result = tokio::select! {
        r = server => r.map_err(|e| Error::Runtime(format!("server: {e}"))),
        () = async { shutdown().await; tokio::time::sleep(DRAIN).await } => Ok(()),
    };
    hub.shutdown();
    result
}

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = term.recv() => {}
                    _ = tokio::signal::ctrl_c() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

fn unix(t: std::time::SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// The clock: the system clock, or with the `test-hooks` feature and
/// `QDASH_TEST_NOW=<RFC 3339>` the system clock shifted to start there.
fn clock() -> SharedClock {
    #[cfg(feature = "test-hooks")]
    if let Some(start) = std::env::var("QDASH_TEST_NOW")
        .ok()
        .and_then(|v| v.parse::<jiff::Timestamp>().ok())
    {
        return std::sync::Arc::new(crate::hooks::ShiftedClock::new(start));
    }
    SystemClock::shared()
}

/// Test hooks (feature `test-hooks` only): `QDASH_TEST_CHECKS` =
/// `id=url;id=never;…`.
fn hooks() -> Hooks {
    #[cfg(feature = "test-hooks")]
    if let Ok(spec) = std::env::var("QDASH_TEST_CHECKS") {
        return crate::hooks::parse_checks(&spec);
    }
    Hooks::default()
}
