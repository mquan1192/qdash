//! `qdash serve`: load the config, start the `Hub`, bind the listener, drain on
//! `SIGTERM` within 5 s (ARCHITECTURE-D0 § 3, § 10).

use std::convert::Infallible;
use std::future::Future;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use axum::Router;
use axum::extract::ConnectInfo;
use axum::http::header::{CACHE_CONTROL, CONNECTION};
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use hyper::body::Incoming;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::GracefulShutdown;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;
use tower_service::Service;

use qdash_config::reload::{Outcome, POLL_INTERVAL, Reloader};
use qdash_data::clock::{SharedClock, SystemClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::proxy::TrustedProxies;
use qplat_web::security::CspReports;

use crate::account::{Account, copy_daily};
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

/// Per-connection limits of the listener (R0 security review M1). The
/// binary is meant to sit behind a proxy on loopback, but it must survive a
/// client that reaches the port directly.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Time to send a complete request head; also how long a keep-alive
    /// connection may sit idle between requests. Then the connection closes.
    pub header_read: Duration,
    /// Time for the handler, reading the request body included; then `408`
    /// and the connection closes.
    pub request: Duration,
    /// Read buffer per connection (bytes); a longer request head gets `431`.
    pub max_buf: usize,
    /// Open connections at once; further clients wait in the accept backlog.
    pub max_connections: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            header_read: Duration::from_secs(10),
            request: Duration::from_secs(10),
            max_buf: 32 * 1024,
            max_connections: 256,
        }
    }
}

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

/// `qdash check-sources`: asks every configured source once and prints one
/// line for each answer. `true` when all answered. Starts no server, reads
/// and writes no data directory.
pub fn check_sources(path: &Path) -> Result<bool, Error> {
    let config = qdash_config::load(path)
        .map_err(|problems| {
            let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
            Error::Config(lines.join("\n\n"))
        })?
        .config;
    let hooks = hooks();
    let http = Http::new(HttpOptions {
        allow_loopback_http: hooks.loopback(),
        ..HttpOptions::default()
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| Error::Runtime(format!("runtime: {e}")))?;
    let answers = runtime.block_on(qdash_data::sources::check(
        &config,
        &http,
        &clock(),
        &hooks.sources,
    ));
    for a in &answers {
        let name = match a.part {
            Some(part) => format!("{}/{part}", a.id),
            None => a.id.to_owned(),
        };
        match &a.answer {
            Ok(what) => println!("ok    {name:<28} {what}"),
            Err(why) => println!("FAIL  {name:<28} {why}"),
        }
    }
    let failed = answers.iter().filter(|a| a.answer.is_err()).count();
    println!("{} answers, {failed} failed", answers.len());
    Ok(failed == 0)
}

async fn serve(reloader: Reloader) -> Result<(), Error> {
    let config = reloader.current();
    crate::state::check_policy(&config).map_err(|p| Error::Config(p.join("\n\n")))?;
    let hooks = hooks();
    let clock = clock();
    let http = Http::new(HttpOptions {
        allow_loopback_http: hooks.loopback(),
        ..HttpOptions::default()
    });
    let zone = Zone::from_minutes(config.utc_offset_minutes());
    let data_dir = &hooks
        .data_dir
        .clone()
        .unwrap_or_else(|| config.data_dir.clone());
    let hub = Hub::new(clock, http, Store::new(data_dir), zone);
    let assets = crate::assets::load().map_err(|e| Error::Runtime(format!("assets: {e}")))?;
    let site_env = qdash_config::sites::Env::from_process();
    let state = AppState::with_sites(config.clone(), assets, hub.clone(), hooks, true, site_env)
        .map_err(Error::Runtime)?;
    log::info!("page CSP: {}", state.policy.current().page_csp());
    if config.account.enabled {
        match Account::from_env(data_dir) {
            Ok(account) => {
                tokio::spawn(copy_daily(state.clone(), account.pets.clone()));
                let _ = state.account.set(account);
                log::info!("sign-in: on");
            }
            // The home page matters more than sign-in: serve guests.
            Err(e) => log::error!("sign-in: off, everyone is a guest: {e}"),
        }
    }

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
    let listener = TcpListener::bind(addr)
        .await
        .map_err(|e| Error::Runtime(format!("listen on {addr}: {e}")))?;
    log::info!(
        "qdash {} listening on http://{addr}",
        env!("CARGO_PKG_VERSION")
    );
    listen(listener, app, Limits::default(), shutdown()).await;
    hub.shutdown();
    Ok(())
}

/// Serves `app` on `listener` (HTTP/1.1) with `limits` until `stop`
/// completes, then lets open connections finish for at most 5 s. The
/// handler sees the peer as `ConnectInfo<SocketAddr>`.
pub async fn listen(
    listener: TcpListener,
    app: Router,
    limits: Limits,
    stop: impl Future<Output = ()>,
) {
    let mut http = hyper::server::conn::http1::Builder::new();
    http.timer(TokioTimer::new())
        .header_read_timeout(limits.header_read)
        .max_buf_size(limits.max_buf);
    let slots = Arc::new(Semaphore::new(limits.max_connections));
    let graceful = GracefulShutdown::new();
    tokio::pin!(stop);
    loop {
        let slot = tokio::select! {
            slot = Arc::clone(&slots).acquire_owned() => match slot {
                Ok(slot) => slot,
                Err(_) => break,
            },
            () = &mut stop => break,
        };
        let (stream, peer) = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok(pair) => pair,
                Err(e) => {
                    accept_error(&e).await;
                    continue;
                }
            },
            () = &mut stop => break,
        };
        let app = app.clone();
        let service = hyper::service::service_fn(move |request: Request<Incoming>| {
            handle(app.clone(), peer, limits.request, request)
        });
        let connection = graceful.watch(http.serve_connection(TokioIo::new(stream), service));
        tokio::spawn(async move {
            let _ = connection.await;
            drop(slot);
        });
    }
    drop(listener);
    tokio::select! {
        () = graceful.shutdown() => {}
        () = tokio::time::sleep(DRAIN) => {}
    }
}

async fn handle(
    mut app: Router,
    peer: SocketAddr,
    limit: Duration,
    mut request: Request<Incoming>,
) -> Result<Response, Infallible> {
    request.extensions_mut().insert(ConnectInfo(peer));
    let request = request.map(axum::body::Body::new);
    match tokio::time::timeout(limit, app.call(request)).await {
        Ok(response) => response,
        Err(_) => Ok((
            StatusCode::REQUEST_TIMEOUT,
            [(CACHE_CONTROL, "no-store"), (CONNECTION, "close")],
            "request timeout",
        )
            .into_response()),
    }
}

/// Accept failures: a client that went away is ignored; anything else
/// (out of file descriptors) is logged and the loop pauses for a second.
async fn accept_error(e: &std::io::Error) {
    use std::io::ErrorKind;
    if matches!(
        e.kind(),
        ErrorKind::ConnectionRefused | ErrorKind::ConnectionAborted | ErrorKind::ConnectionReset
    ) {
        return;
    }
    log::error!("accept: {e}");
    tokio::time::sleep(Duration::from_secs(1)).await;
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
/// `id=url;id=never;…`, `QDASH_TEST_SOURCES` = `data=dir;id=url;id=never;…`,
/// `QDASH_TEST_LIFE` = `actor@seconds,…`.
fn hooks() -> Hooks {
    #[cfg(feature = "test-hooks")]
    {
        let mut hooks = std::env::var("QDASH_TEST_CHECKS")
            .map(|spec| crate::hooks::parse_checks(&spec))
            .unwrap_or_default();
        if let Ok(spec) = std::env::var("QDASH_TEST_SOURCES") {
            crate::hooks::parse_sources(&spec, &mut hooks);
        }
        hooks.life = std::env::var("QDASH_TEST_LIFE")
            .ok()
            .and_then(|spec| crate::hooks::parse_life(&spec));
        hooks
    }
    #[cfg(not(feature = "test-hooks"))]
    Hooks::default()
}
