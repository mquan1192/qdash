//! Security headers and the CSP report endpoint (RQ-06, ARCHITECTURE-D0 § 8).
//!
//! One static policy, built once at start and again after a config reload:
//! `default-src 'none'`, the single inline script (the theme bootstrap)
//! allowed by its SHA-256, no nonce, no inline style, Trusted Types enforced.
//! The origins in `img-src`, `frame-src` and `form-action` come from config
//! ([`Sources`]); nothing about the request goes into a header.
//!
//! [`layer`] sets the headers on every response by kind: HTML responses
//! (pages, the 404 page, error pages) get the full page set; an HTML answer
//! under [`FRAME_PAGE_PREFIX`] (a page the page itself frames, such as the
//! TradingView embed) gets the same set with its own policy
//! ([`Sources::frame_page`]) and `X-Frame-Options: SAMEORIGIN`; the service
//! worker script gets its own small policy; everything else (`/api/*`,
//! assets, plain 404s) gets `default-src 'none'; frame-ancestors 'none'`
//! and `nosniff`. Headers a handler set itself are overwritten.
//!
//! [`report_router`] serves `POST /api/csp-report` (RQ-06 D7): 16 KiB body
//! limit, rate-limited per client, one log line per distinct (directive,
//! blocked origin) with a counter. Bodies are never logged or stored; a
//! blocked URL is cut to its origin, so paths and queries (which may carry
//! personal data) never reach the log, and no client address is logged.

use std::collections::HashMap;
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex, RwLock};
use std::task::{Context, Poll};
use std::time::Instant;

use axum::Router;
use axum::body::to_bytes;
use axum::extract::{Request, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_LENGTH, CONTENT_SECURITY_POLICY, CONTENT_TYPE, REFERRER_POLICY,
    X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tower::{Layer, Service};

use crate::Log;
use crate::proxy::ClientIp;

/// Where browsers send CSP reports (`report-uri`, `Reporting-Endpoints`).
pub const REPORT_PATH: &str = "/api/csp-report";
/// Largest report body accepted (RQ-06 D7).
pub const REPORT_BODY_LIMIT: usize = 16 * 1024;
/// The service worker script, which takes its policy from its own response.
/// The worker policy applies to a JavaScript answer at this path only
/// (R0-sec n3): an HTML answer there (a 404 page) gets the page set, any
/// other answer the set of everything else.
pub const SERVICE_WORKER_PATH: &str = "/sw.js";
/// Pages the page frames itself (`frame-src 'self'`): an HTML answer under
/// this prefix gets [`Sources::frame_page`] as its policy.
pub const FRAME_PAGE_PREFIX: &str = "/embed/";

const SW_CSP: &str = "default-src 'none'; connect-src 'self'; frame-ancestors 'none'";
const OTHER_CSP: &str = "default-src 'none'; frame-ancestors 'none'";
const PERMISSIONS_POLICY: &str = "accelerometer=(), autoplay=(), camera=(), display-capture=(), \
    encrypted-media=(), geolocation=(), gyroscope=(), hid=(), idle-detection=(), magnetometer=(), \
    microphone=(), midi=(), payment=(), publickey-credentials-get=(), screen-wake-lock=(), \
    serial=(), usb=(), xr-spatial-tracking=()";

/// The config-derived parts of the page policy (ARCHITECTURE-D0 § 8,
/// decision 7). Each origin list takes origins or full URLs
/// (`https://embed.windy.com/embed2.html?…` → `https://embed.windy.com`);
/// `https` only. Order and duplicates do not matter: the header lists each
/// origin once, sorted, so the header depends on the set, not the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    /// Remote images and icons; `'self'` is always first.
    pub img_src: Vec<String>,
    /// Embedded frames; empty → `frame-src 'none'`.
    pub frame_src: Vec<String>,
    /// Form targets (the search engine); `'self'` is always first.
    pub form_action: Vec<String>,
    /// Trusted Types policy names the page creates (`qdash-sw`); empty →
    /// `trusted-types 'none'`.
    pub trusted_types: Vec<String>,
    /// The policy of the HTML pages under [`FRAME_PAGE_PREFIX`], which the
    /// page frames itself: `Some` adds `'self'` to `frame-src`. It must
    /// name `frame-ancestors 'self'` and a `sandbox` (the page runs in an
    /// opaque origin even when opened by itself); the report endpoint is
    /// appended. `None`: no such page, those paths get the page set.
    pub frame_page: Option<String>,
}

/// The headers of every response, built once from the bootstrap script and
/// the config.
#[derive(Clone, Debug)]
pub struct Policy {
    script_hash: String,
    page_csp: String,
    page: Vec<(HeaderName, HeaderValue)>,
    /// The page set with the frame page's policy (see [`Sources::frame_page`]).
    frame_page: Option<Vec<(HeaderName, HeaderValue)>>,
}

impl Policy {
    /// Hashes `boot_script` (the exact bytes between `<script>` and
    /// `</script>` in the page) and builds the page policy. Fails with every
    /// bad source at once.
    pub fn new(boot_script: &str, sources: &Sources) -> Result<Self, Vec<String>> {
        let mut problems = Vec::new();
        let mut list = |name: &str, entries: &[String]| -> Vec<String> {
            let mut out = Vec::new();
            for entry in entries {
                match origin(entry) {
                    Ok(o) => out.push(o),
                    Err(e) => problems.push(format!("{name}: {e}")),
                }
            }
            out.sort();
            out.dedup();
            out
        };
        let img = list("img-src", &sources.img_src);
        let frame = list("frame-src", &sources.frame_src);
        let form = list("form-action", &sources.form_action);
        let mut trusted_types = Vec::new();
        for name in &sources.trusted_types {
            let ok = !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
            if ok {
                trusted_types.push(name.clone());
            } else {
                problems.push(format!("trusted-types: {name:?} is not a policy name"));
            }
        }
        trusted_types.sort();
        trusted_types.dedup();
        let frame_csp = sources.frame_page.as_deref().map(|csp| {
            format!(
                "{}; report-uri {REPORT_PATH}; report-to csp",
                csp.trim_end_matches([';', ' '])
            )
        });
        if let Some(csp) = &frame_csp {
            let has = |d: &str| csp.split(';').any(|p| p.trim().starts_with(d));
            if !csp.contains("frame-ancestors 'self'") || has("frame-ancestors 'self' ") {
                problems.push("frame page: its policy must be framed by 'self' only".to_owned());
            }
            if !has("sandbox") || !has("default-src 'none'") {
                problems.push(
                    "frame page: its policy needs default-src 'none' and a sandbox".to_owned(),
                );
            }
        }
        if !problems.is_empty() {
            return Err(problems);
        }

        let script_hash = format!("sha256-{}", base64(&Sha256::digest(boot_script.as_bytes())));
        let with_self = |extra: &[String]| {
            std::iter::once("'self'".to_owned())
                .chain(extra.iter().cloned())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let or_none = |items: &[String]| {
            if items.is_empty() {
                "'none'".to_owned()
            } else {
                items.join(" ")
            }
        };
        let page_csp = [
            "default-src 'none'".to_owned(),
            format!("script-src 'self' '{script_hash}'"),
            "style-src 'self'".to_owned(),
            format!("img-src {}", with_self(&img)),
            "font-src 'self'".to_owned(),
            "connect-src 'self'".to_owned(),
            format!(
                "frame-src {}",
                if frame_csp.is_some() {
                    with_self(&frame)
                } else {
                    or_none(&frame)
                }
            ),
            "worker-src 'self'".to_owned(),
            "manifest-src 'self'".to_owned(),
            format!("form-action {}", with_self(&form)),
            "base-uri 'none'".to_owned(),
            "frame-ancestors 'none'".to_owned(),
            "require-trusted-types-for 'script'".to_owned(),
            format!("trusted-types {}", or_none(&trusted_types)),
            format!("report-uri {REPORT_PATH}"),
            "report-to csp".to_owned(),
        ]
        .join("; ");

        let pairs: [(HeaderName, String); 8] = [
            (CONTENT_SECURITY_POLICY, page_csp.clone()),
            (
                HeaderName::from_static("reporting-endpoints"),
                format!("csp=\"{REPORT_PATH}\""),
            ),
            (X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            (
                REFERRER_POLICY,
                "strict-origin-when-cross-origin".to_owned(),
            ),
            (X_FRAME_OPTIONS, "DENY".to_owned()),
            (
                HeaderName::from_static("cross-origin-opener-policy"),
                "same-origin".to_owned(),
            ),
            (
                HeaderName::from_static("cross-origin-resource-policy"),
                "same-site".to_owned(),
            ),
            (
                HeaderName::from_static("permissions-policy"),
                PERMISSIONS_POLICY.to_owned(),
            ),
        ];
        let mut page = Vec::with_capacity(pairs.len());
        for (name, value) in pairs {
            match HeaderValue::from_str(&value) {
                Ok(v) => page.push((name, v)),
                Err(_) => return Err(vec![format!("{name}: not a valid header value")]),
            }
        }
        let frame_page = match frame_csp {
            Some(csp) => {
                let Ok(csp) = HeaderValue::from_str(&csp) else {
                    return Err(vec!["frame page: not a valid header value".to_owned()]);
                };
                let set = page
                    .iter()
                    .map(|(name, value)| {
                        let value = if *name == CONTENT_SECURITY_POLICY {
                            csp.clone()
                        } else if *name == X_FRAME_OPTIONS {
                            HeaderValue::from_static("SAMEORIGIN")
                        } else {
                            value.clone()
                        };
                        (name.clone(), value)
                    })
                    .collect();
                Some(set)
            }
            None => None,
        };
        Ok(Self {
            script_hash,
            page_csp,
            page,
            frame_page,
        })
    }

    /// `sha256-<base64>` of the bootstrap, as it appears in `script-src`.
    pub fn script_hash(&self) -> &str {
        &self.script_hash
    }

    /// The page `Content-Security-Policy` value (log it at start and after
    /// a reload).
    pub fn page_csp(&self) -> &str {
        &self.page_csp
    }

    /// The full header set of an HTML response, in a fixed order.
    pub fn page_headers(&self) -> &[(HeaderName, HeaderValue)] {
        &self.page
    }

    /// The header set of an HTML answer under [`FRAME_PAGE_PREFIX`], when
    /// the config has such a page.
    pub fn frame_page_headers(&self) -> Option<&[(HeaderName, HeaderValue)]> {
        self.frame_page.as_deref()
    }

    fn apply(&self, service_worker_path: bool, frame_page_path: bool, response: &mut Response) {
        // A 304 carries no Content-Type, and the browser merges its headers
        // into the copy it keeps: at the worker's path it must name the
        // worker's policy, or the next install from that copy is refused
        // its fetches (R2-sec M1).
        let not_modified = response.status() == StatusCode::NOT_MODIFIED;
        let headers = response.headers_mut();
        let media = headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.trim_start().to_ascii_lowercase())
            .unwrap_or_default();
        let is_html = media.starts_with("text/html");
        let service_worker = service_worker_path
            && (media.starts_with("text/javascript")
                || media.starts_with("application/javascript")
                || (not_modified && media.is_empty()));
        if is_html {
            let set = match &self.frame_page {
                Some(set) if frame_page_path => set,
                _ => &self.page,
            };
            for (name, value) in set {
                headers.insert(name.clone(), value.clone());
            }
        } else {
            let csp = if service_worker { SW_CSP } else { OTHER_CSP };
            headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(csp));
            headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
        }
    }
}

/// The policy in use, swapped as a whole after a config reload.
#[derive(Clone, Debug)]
pub struct PolicyHandle(Arc<RwLock<Arc<Policy>>>);

impl PolicyHandle {
    pub fn new(policy: Policy) -> Self {
        Self(Arc::new(RwLock::new(Arc::new(policy))))
    }

    /// The policy for the next responses.
    pub fn current(&self) -> Arc<Policy> {
        Arc::clone(&self.0.read().unwrap_or_else(|e| e.into_inner()))
    }

    /// Replaces the policy; responses already started keep the old one.
    pub fn replace(&self, policy: Policy) {
        *self.0.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(policy);
    }
}

impl From<Policy> for PolicyHandle {
    fn from(policy: Policy) -> Self {
        Self::new(policy)
    }
}

/// The header middleware: `router.layer(security::layer(handle.clone()))`.
pub fn layer(policy: impl Into<PolicyHandle>) -> SecurityLayer {
    SecurityLayer(policy.into())
}

/// See [`layer`].
#[derive(Clone, Debug)]
pub struct SecurityLayer(PolicyHandle);

impl<S> Layer<S> for SecurityLayer {
    type Service = SecurityService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        SecurityService {
            inner,
            policy: self.0.clone(),
        }
    }
}

/// See [`layer`].
#[derive(Clone, Debug)]
pub struct SecurityService<S> {
    inner: S,
    policy: PolicyHandle,
}

impl<S> Service<Request> for SecurityService<S>
where
    S: Service<Request, Response = Response> + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Response, S::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let path = request.uri().path();
        let service_worker = path == SERVICE_WORKER_PATH;
        let frame_page = path.starts_with(FRAME_PAGE_PREFIX);
        let policy = self.policy.current();
        let future = self.inner.call(request);
        Box::pin(async move {
            let mut response = future.await?;
            policy.apply(service_worker, frame_page, &mut response);
            Ok(response)
        })
    }
}

/// The origin of an `https` URL or origin, lower-cased, default port
/// dropped: `https://Embed.Windy.com:443/embed2.html?x` →
/// `https://embed.windy.com`. Rejects other schemes, user info, wildcards,
/// IP literals in brackets and anything that could break the header.
pub fn origin(url: &str) -> Result<String, String> {
    let bad = |why: &str| Err(format!("{url:?}: {why}"));
    let Some(rest) = url
        .get(..8)
        .filter(|s| s.eq_ignore_ascii_case("https://"))
        .map(|_| &url[8..])
    else {
        return bad("not an https URL");
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return bad("user info is not allowed");
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => match p.parse::<u16>() {
            Ok(0) | Err(_) => return bad("bad port"),
            Ok(443) => (h, None),
            Ok(p) => (h, Some(p)),
        },
        None => (authority, None),
    };
    let host = host.to_ascii_lowercase();
    let labels_ok = host.split('.').all(|l| {
        !l.is_empty()
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    });
    if host.is_empty() || !labels_ok {
        return bad("not a host name");
    }
    Ok(match port {
        Some(p) => format!("https://{host}:{p}"),
        None => format!("https://{host}"),
    })
}

pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

// ---------------------------------------------------------------- reports

/// A client may send this many reports at once (one page load with a broken
/// policy sent 13 in RQ-06 check 18) ...
const CLIENT_BURST: f64 = 20.0;
/// ... and one more every 3 s after that.
const CLIENT_PER_SEC: f64 = 1.0 / 3.0;
/// All clients together.
const GLOBAL_BURST: f64 = 200.0;
const GLOBAL_PER_SEC: f64 = 2.0;
/// The last tokens of the global bucket serve only a client whose own
/// bucket is full (quiet for a minute: a visitor's first report of a page
/// load), so clients sending at their steady rate cannot shut real reports
/// out (R0 security review m2).
const GLOBAL_RESERVE: f64 = 50.0;
/// Clients tracked at once; idle ones are dropped first.
const MAX_CLIENTS: usize = 4_096;
/// Distinct (directive, origin) pairs counted at once; when full, pairs not
/// seen for `KIND_TTL` go first, then the least recently seen one, so a
/// flood of made-up pairs cannot hide a new real one.
const MAX_KINDS: usize = 256;
const KIND_TTL: std::time::Duration = std::time::Duration::from_secs(3_600);
/// Reports read from one `application/reports+json` body.
const MAX_REPORTS_PER_BODY: usize = 32;

#[derive(Clone, Copy, Debug)]
struct Bucket {
    tokens: f64,
    at: Instant,
}

impl Bucket {
    fn full(burst: f64, now: Instant) -> Self {
        Self {
            tokens: burst,
            at: now,
        }
    }

    fn refill(&mut self, burst: f64, per_sec: f64, now: Instant) {
        let secs = now.saturating_duration_since(self.at).as_secs_f64();
        self.tokens = (self.tokens + secs * per_sec).min(burst);
        self.at = now;
    }
}

/// Token buckets per client and for everyone. IPv6 clients are grouped by
/// their /64, since one host usually owns a whole /64.
#[derive(Debug)]
struct RateLimiter {
    clients: HashMap<u128, Bucket>,
    global: Bucket,
    /// Shared by clients that do not fit in the table, and by requests
    /// without a known address.
    overflow: Bucket,
}

impl RateLimiter {
    fn new(now: Instant) -> Self {
        Self {
            clients: HashMap::new(),
            global: Bucket::full(GLOBAL_BURST, now),
            overflow: Bucket::full(CLIENT_BURST, now),
        }
    }

    fn allow(&mut self, client: Option<IpAddr>, now: Instant) -> bool {
        self.global.refill(GLOBAL_BURST, GLOBAL_PER_SEC, now);
        if self.global.tokens < 1.0 {
            return false;
        }
        let key = client.map(|ip| match ip.to_canonical() {
            IpAddr::V4(v4) => u128::from(u32::from(v4)),
            // Top bit set keeps IPv6 groups apart from IPv4 addresses.
            IpAddr::V6(v6) => (u128::from(v6) >> 64) | (1 << 127),
        });
        if let Some(key) = key
            && !self.clients.contains_key(&key)
            && self.clients.len() >= MAX_CLIENTS
        {
            // Drop clients whose bucket has refilled: they are idle.
            self.clients.retain(|_, b| {
                b.refill(CLIENT_BURST, CLIENT_PER_SEC, now);
                b.tokens < CLIENT_BURST
            });
        }
        let bucket = match key {
            Some(key) if self.clients.len() < MAX_CLIENTS || self.clients.contains_key(&key) => {
                self.clients
                    .entry(key)
                    .or_insert_with(|| Bucket::full(CLIENT_BURST, now))
            }
            _ => &mut self.overflow,
        };
        bucket.refill(CLIENT_BURST, CLIENT_PER_SEC, now);
        let quiet = bucket.tokens >= CLIENT_BURST;
        if bucket.tokens < 1.0 || (!quiet && self.global.tokens < GLOBAL_RESERVE + 1.0) {
            return false;
        }
        bucket.tokens -= 1.0;
        self.global.tokens -= 1.0;
        true
    }
}

/// How often a (directive, origin) pair was reported, and when last.
#[derive(Clone, Copy, Debug)]
struct Kind {
    count: u64,
    last: Instant,
}

#[derive(Debug)]
struct ReportsInner {
    limiter: Mutex<RateLimiter>,
    seen: Mutex<HashMap<(String, String), Kind>>,
    log: Log,
}

/// State of the CSP report endpoint: rate limits and counters, in memory
/// only.
#[derive(Clone, Debug)]
pub struct CspReports(Arc<ReportsInner>);

impl Default for CspReports {
    fn default() -> Self {
        Self::new(Log::default())
    }
}

impl CspReports {
    pub fn new(log: Log) -> Self {
        Self(Arc::new(ReportsInner {
            limiter: Mutex::new(RateLimiter::new(Instant::now())),
            seen: Mutex::new(HashMap::new()),
            log,
        }))
    }

    fn allow(&self, client: Option<IpAddr>) -> bool {
        let mut limiter = self.0.limiter.lock().unwrap_or_else(|e| e.into_inner());
        limiter.allow(client, Instant::now())
    }

    /// Counts one violation; logs the 1st, 10th, 100th … of each kind.
    fn record(&self, directive: String, blocked: String) {
        self.record_at(directive, blocked, Instant::now());
    }

    fn record_at(&self, directive: String, blocked: String, now: Instant) {
        let mut seen = self.0.seen.lock().unwrap_or_else(|e| e.into_inner());
        let key = (directive, blocked);
        if !seen.contains_key(&key) && seen.len() >= MAX_KINDS {
            seen.retain(|_, k| now.saturating_duration_since(k.last) < KIND_TTL);
            if seen.len() >= MAX_KINDS
                && let Some(oldest) = seen
                    .iter()
                    .min_by_key(|(_, k)| k.last)
                    .map(|(k, _)| k.clone())
            {
                seen.remove(&oldest);
            }
        }
        let kind = seen.entry(key.clone()).or_insert(Kind {
            count: 0,
            last: now,
        });
        kind.count += 1;
        kind.last = now;
        let count = kind.count;
        drop(seen);
        if count == 1 || is_power_of_ten(count) {
            self.0.log.write(&format!(
                "csp-report: directive={} blocked={} count={count}",
                key.0, key.1
            ));
        }
    }
}

fn is_power_of_ten(mut n: u64) -> bool {
    while n >= 10 && n.is_multiple_of(10) {
        n /= 10;
    }
    n == 1
}

/// `POST /api/csp-report` (other methods get 405), with its own state.
pub fn report_router<S: Clone + Send + Sync + 'static>(reports: CspReports) -> Router<S> {
    Router::new()
        .route(REPORT_PATH, post(csp_report))
        .with_state(reports)
}

fn reply(status: StatusCode) -> Response {
    (status, [(CACHE_CONTROL, "no-store")]).into_response()
}

/// Accepts `application/reports+json` (Reporting API) and
/// `application/csp-report` (`report-uri`), and `application/json` in
/// either shape. Answers 204, or 429 (rate limit), 415 (other type), 413
/// (over the limit, or a body that could not be read), 400 (not JSON).
pub async fn csp_report(
    State(reports): State<CspReports>,
    client: ClientIp,
    request: Request,
) -> Response {
    if !reports.allow(client.ip) {
        return reply(StatusCode::TOO_MANY_REQUESTS);
    }
    let headers = request.headers();
    let media = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .map(|v| v.trim().to_ascii_lowercase());
    if !matches!(
        media.as_deref(),
        Some("application/csp-report" | "application/reports+json" | "application/json")
    ) {
        return reply(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    let declared = headers
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    if declared.is_some_and(|n| n > REPORT_BODY_LIMIT as u64) {
        return reply(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let Ok(body) = to_bytes(request.into_body(), REPORT_BODY_LIMIT).await else {
        return reply(StatusCode::PAYLOAD_TOO_LARGE);
    };
    let Ok(json) = serde_json::from_slice::<Value>(&body) else {
        return reply(StatusCode::BAD_REQUEST);
    };
    for (directive, blocked) in violations(&json) {
        if let Some(blocked) = blocked_origin(&blocked) {
            reports.record(directive_name(&directive), blocked);
        }
    }
    reply(StatusCode::NO_CONTENT)
}

/// `(directive, blocked URL)` pairs from either report shape.
fn violations(json: &Value) -> Vec<(String, String)> {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    if let Some(legacy) = json.get("csp-report") {
        let mut directive = text(legacy, "effective-directive");
        if directive.is_empty() {
            directive = text(legacy, "violated-directive");
        }
        return vec![(directive, text(legacy, "blocked-uri"))];
    }
    json.as_array()
        .map(|reports| {
            reports
                .iter()
                .take(MAX_REPORTS_PER_BODY)
                .filter(|r| r.get("type").and_then(Value::as_str) == Some("csp-violation"))
                .filter_map(|r| r.get("body"))
                .map(|b| (text(b, "effectiveDirective"), text(b, "blockedURL")))
                .collect()
        })
        .unwrap_or_default()
}

/// CSP directive names a browser may report; anything else is `other`.
const DIRECTIVES: [&str; 27] = [
    "base-uri",
    "child-src",
    "connect-src",
    "default-src",
    "fenced-frame-src",
    "font-src",
    "form-action",
    "frame-ancestors",
    "frame-src",
    "img-src",
    "manifest-src",
    "media-src",
    "object-src",
    "prefetch-src",
    "report-to",
    "require-trusted-types-for",
    "sandbox",
    "script-src",
    "script-src-attr",
    "script-src-elem",
    "style-src",
    "style-src-attr",
    "style-src-elem",
    "trusted-types",
    "upgrade-insecure-requests",
    "webrtc",
    "worker-src",
];

/// A directive name as logged: `script-src-elem`, else `other`.
fn directive_name(raw: &str) -> String {
    let name = raw
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if DIRECTIVES.contains(&name.as_str()) {
        name
    } else {
        "other".to_owned()
    }
}

/// What may be logged of a blocked resource: a keyword (`inline`, `eval`),
/// a scheme (`data:`), or an origin. `None` for browser extensions, which
/// are noise (RQ-06 Risk 7).
fn blocked_origin(raw: &str) -> Option<String> {
    let raw = raw.trim();
    const KEYWORDS: [&str; 6] = [
        "inline",
        "eval",
        "wasm-eval",
        "self",
        "trusted-types-policy",
        "trusted-types-sink",
    ];
    if raw.is_empty() {
        return Some("none".to_owned());
    }
    if let Some(k) = KEYWORDS.iter().find(|k| raw.eq_ignore_ascii_case(k)) {
        return Some((*k).to_owned());
    }
    let Some((scheme, rest)) = raw.split_once(':') else {
        return Some("other".to_owned());
    };
    let scheme = scheme.to_ascii_lowercase();
    if scheme.ends_with("-extension") {
        return None;
    }
    if !matches!(scheme.as_str(), "http" | "https" | "ws" | "wss") {
        let known = ["data", "blob", "about", "filesystem", "javascript"];
        return Some(if known.contains(&scheme.as_str()) {
            format!("{scheme}:")
        } else {
            "other".to_owned()
        });
    }
    let authority = rest
        .strip_prefix("//")
        .unwrap_or("")
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    let host_port = authority
        .rsplit('@')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let fine = !host_port.is_empty()
        && host_port.len() <= 100
        && host_port
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'));
    Some(if fine {
        format!("{scheme}://{host_port}")
    } else {
        "other".to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::SocketAddr;
    use std::time::Duration;

    use axum::body::Body;
    use axum::extract::ConnectInfo;
    use axum::http::Method;
    use axum::response::Html;
    use axum::routing::get;
    use tower::ServiceExt;

    use crate::proxy::TrustedProxies;

    /// A stand-in bootstrap. Its hash was computed outside Rust:
    /// `printf '%s' "$BOOT" | openssl dgst -sha256 -binary | base64`.
    const BOOT: &str = "try{document.documentElement.dataset.theme=localStorage.getItem(\"qdash:theme\")||\"auto\"}catch(e){}";
    const BOOT_HASH: &str = "sha256-wJitlOHmnwv+m+p3Jb8Qi+nk6fEClAHZ79T4pG1PClk=";

    /// The sources `config/example/qdash.toml` gives (ARCHITECTURE-D0 § 5),
    /// as URLs, unsorted and with a duplicate, to show they are normalised.
    fn example_sources() -> Sources {
        Sources {
            img_src: vec![
                "https://r2.qhome.cloud/qr.png".into(),
                "https://qhome.cloud/khk/yinyang.svg".into(),
                "https://QHOME.cloud:443/luat/icon.svg".into(),
            ],
            frame_src: vec![
                "https://feeds.qhome.cloud/tradingview-ticker-lite.html".into(),
                "https://embed.windy.com/embed2.html?lat=10.7769&lon=106.7009&zoom=8".into(),
            ],
            form_action: vec!["https://www.google.com/search".into()],
            trusted_types: vec!["qdash-sw".into()],
            frame_page: None,
        }
    }

    /// The golden page header set: ARCHITECTURE-D0 § 8 with `<BOOT>` filled in.
    fn golden_page_headers() -> Vec<(&'static str, String)> {
        vec![
            (
                "content-security-policy",
                format!(
                    "default-src 'none'; script-src 'self' '{BOOT_HASH}'; style-src 'self'; \
                     img-src 'self' https://qhome.cloud https://r2.qhome.cloud; font-src 'self'; \
                     connect-src 'self'; frame-src https://embed.windy.com https://feeds.qhome.cloud; \
                     worker-src 'self'; manifest-src 'self'; form-action 'self' https://www.google.com; \
                     base-uri 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; \
                     trusted-types qdash-sw; report-uri /api/csp-report; report-to csp"
                ),
            ),
            ("reporting-endpoints", "csp=\"/api/csp-report\"".into()),
            ("x-content-type-options", "nosniff".into()),
            ("referrer-policy", "strict-origin-when-cross-origin".into()),
            ("x-frame-options", "DENY".into()),
            ("cross-origin-opener-policy", "same-origin".into()),
            ("cross-origin-resource-policy", "same-site".into()),
            (
                "permissions-policy",
                "accelerometer=(), autoplay=(), camera=(), display-capture=(), encrypted-media=(), \
                 geolocation=(), gyroscope=(), hid=(), idle-detection=(), magnetometer=(), \
                 microphone=(), midi=(), payment=(), publickey-credentials-get=(), \
                 screen-wake-lock=(), serial=(), usb=(), xr-spatial-tracking=()"
                    .into(),
            ),
        ]
    }

    fn app(policy: &PolicyHandle) -> Router {
        Router::new()
            .route("/", get(|| async { Html("<!doctype html><p>page</p>") }))
            .route(
                "/custom",
                get(|| async {
                    (
                        [
                            (CONTENT_SECURITY_POLICY, "default-src *"),
                            (CONTENT_TYPE, "TEXT/HTML; charset=utf-8"),
                        ],
                        "<p>x</p>",
                    )
                }),
            )
            .route(
                "/api/status",
                get(|| async { axum::Json(serde_json::json!({"ok": true})) }),
            )
            .route(
                "/embed/x",
                get(|| async { Html("<!doctype html><p>frame</p>") }),
            )
            .route(
                "/sw.js",
                get(|| async {
                    (
                        [(CONTENT_TYPE, "text/javascript")],
                        "self.addEventListener('fetch',()=>{})",
                    )
                }),
            )
            .fallback(|| async { (StatusCode::NOT_FOUND, Html("<!doctype html><p>404</p>")) })
            .merge(report_router(CspReports::default()))
            .layer(layer(policy.clone()))
    }

    async fn headers_of(app: Router, path: &str) -> Vec<(String, String)> {
        let request = axum::http::Request::builder()
            .uri(path)
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        response
            .headers()
            .iter()
            .filter(|(k, _)| *k != CONTENT_TYPE && *k != CONTENT_LENGTH)
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap().to_owned()))
            .collect()
    }

    fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn bootstrap_hash_matches_an_independent_tool() {
        let policy = Policy::new(BOOT, &example_sources()).unwrap();
        assert_eq!(policy.script_hash(), BOOT_HASH);
        // Known SHA-256 vectors through our base64.
        assert_eq!(
            base64(&Sha256::digest(b"")),
            "47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU="
        );
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
    }

    #[tokio::test]
    async fn golden_header_set_for_pages() {
        let policy = Policy::new(BOOT, &example_sources()).unwrap();
        let golden = golden_page_headers();
        assert_eq!(policy.page_csp(), golden[0].1);
        let expected: Vec<(String, String)> =
            golden.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
        let handle = PolicyHandle::new(policy);
        // A page, the designed 404 and a page whose handler tried its own CSP.
        for path in ["/", "/no-such-page", "/custom"] {
            assert_eq!(headers_of(app(&handle), path).await, expected, "{path}");
        }
    }

    #[tokio::test]
    async fn golden_header_set_for_everything_else() {
        let handle = PolicyHandle::new(Policy::new(BOOT, &example_sources()).unwrap());
        assert_eq!(
            headers_of(app(&handle), "/api/status").await,
            owned(&[
                (
                    "content-security-policy",
                    "default-src 'none'; frame-ancestors 'none'"
                ),
                ("x-content-type-options", "nosniff"),
            ])
        );
        assert_eq!(
            headers_of(app(&handle), "/sw.js").await,
            owned(&[
                (
                    "content-security-policy",
                    "default-src 'none'; connect-src 'self'; frame-ancestors 'none'"
                ),
                ("x-content-type-options", "nosniff"),
            ])
        );
    }

    /// A page the page frames itself (`/embed/…`): its own policy and
    /// `SAMEORIGIN`, `'self'` in the page's `frame-src`; JSON there and
    /// pages elsewhere keep their sets; without one, `/embed/…` is a page.
    #[tokio::test]
    async fn frame_page_gets_its_own_policy() {
        const FRAME: &str = "default-src 'none'; script-src https://widgets.example; \
                             frame-ancestors 'self'; sandbox allow-scripts";
        let sources = Sources {
            frame_page: Some(FRAME.to_owned()),
            ..example_sources()
        };
        let policy = Policy::new(BOOT, &sources).unwrap();
        assert!(
            policy
                .page_csp()
                .contains("frame-src 'self' https://embed.windy.com https://feeds.qhome.cloud; "),
            "{}",
            policy.page_csp()
        );
        let handle = PolicyHandle::new(policy);
        let got = headers_of(app(&handle), "/embed/x").await;
        let get = |k: &str| got.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        assert_eq!(
            get("content-security-policy").as_deref(),
            Some(&*format!(
                "{FRAME}; report-uri /api/csp-report; report-to csp"
            ))
        );
        assert_eq!(get("x-frame-options").as_deref(), Some("SAMEORIGIN"));
        assert_eq!(get("x-content-type-options").as_deref(), Some("nosniff"));
        assert_eq!(got.len(), golden_page_headers().len(), "{got:?}");
        // the page itself keeps DENY and frame-ancestors 'none'
        let page = headers_of(app(&handle), "/").await;
        assert!(page.contains(&("x-frame-options".to_owned(), "DENY".to_owned())));
        // no frame page configured: the path is an ordinary page
        let plain = PolicyHandle::new(Policy::new(BOOT, &example_sources()).unwrap());
        let got = headers_of(app(&plain), "/embed/x").await;
        assert!(got.contains(&("x-frame-options".to_owned(), "DENY".to_owned())));
        // a frame page policy must be framed by 'self' only and sandboxed
        for bad in [
            "default-src 'none'; frame-ancestors *; sandbox allow-scripts",
            "default-src 'none'; frame-ancestors 'self' https://a.example; sandbox",
            "default-src 'none'; frame-ancestors 'self'",
            "script-src *; frame-ancestors 'self'; sandbox allow-scripts",
        ] {
            let sources = Sources {
                frame_page: Some(bad.to_owned()),
                ..example_sources()
            };
            assert!(Policy::new(BOOT, &sources).is_err(), "{bad}");
        }
    }

    /// R0-sec n3: the worker policy needs the path and a script answer.
    #[tokio::test]
    async fn worker_policy_needs_the_path_and_a_script() {
        let handle = PolicyHandle::new(Policy::new(BOOT, &example_sources()).unwrap());
        let other = owned(&[
            (
                "content-security-policy",
                "default-src 'none'; frame-ancestors 'none'",
            ),
            ("x-content-type-options", "nosniff"),
        ]);
        // The designed 404 page at /sw.js is a page.
        let html = Router::new()
            .fallback(|| async { (StatusCode::NOT_FOUND, Html("<!doctype html><p>404</p>")) })
            .layer(layer(handle.clone()));
        let page: Vec<(String, String)> = golden_page_headers()
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();
        assert_eq!(headers_of(html, "/sw.js").await, page);
        // A plain-text answer there is not a worker.
        let plain = Router::new()
            .route(
                "/sw.js",
                get(|| async {
                    (
                        StatusCode::NOT_FOUND,
                        [(CONTENT_TYPE, "text/plain; charset=utf-8")],
                        "not found",
                    )
                }),
            )
            .layer(layer(handle.clone()));
        assert_eq!(headers_of(plain, "/sw.js").await, other);
        // A script elsewhere is not the worker either.
        let script = Router::new()
            .route(
                "/other.js",
                get(|| async { ([(CONTENT_TYPE, "text/javascript; charset=utf-8")], "1") }),
            )
            .layer(layer(handle.clone()));
        assert_eq!(headers_of(script, "/other.js").await, other);
        // R2-sec M1: a 304 at /sw.js revalidates the stored worker; the
        // browser merges these headers into that copy, so they are the
        // worker's. A 304 anywhere else keeps the ordinary set.
        let worker = owned(&[
            (
                "content-security-policy",
                "default-src 'none'; connect-src 'self'; frame-ancestors 'none'",
            ),
            ("x-content-type-options", "nosniff"),
        ]);
        let not_modified = || async { StatusCode::NOT_MODIFIED };
        let revalidated = Router::new()
            .route("/sw.js", get(not_modified))
            .route("/other.js", get(not_modified))
            .layer(layer(handle));
        assert_eq!(headers_of(revalidated.clone(), "/sw.js").await, worker);
        assert_eq!(headers_of(revalidated, "/other.js").await, other);
    }

    #[tokio::test]
    async fn a_reload_swaps_the_policy() {
        let handle = PolicyHandle::new(Policy::new(BOOT, &example_sources()).unwrap());
        let router = app(&handle);
        handle.replace(Policy::new(BOOT, &Sources::default()).unwrap());
        let headers = headers_of(router, "/").await;
        let csp = &headers[0].1;
        assert!(csp.contains("img-src 'self'; "), "{csp}");
        assert!(csp.contains("frame-src 'none'; "), "{csp}");
        assert!(csp.contains("form-action 'self'; "), "{csp}");
        assert!(csp.contains("trusted-types 'none'; "), "{csp}");
    }

    #[test]
    fn sources_are_checked() {
        let bad = Sources {
            img_src: vec!["http://qhome.cloud".into(), "https://*.qhome.cloud".into()],
            frame_src: vec![
                "https://user@evil.example/".into(),
                "https://a.example; script-src *".into(),
            ],
            form_action: vec!["https://www.google.com:0".into()],
            trusted_types: vec!["qdash-sw 'allow-duplicates'".into()],
            frame_page: None,
        };
        let problems = Policy::new(BOOT, &bad).unwrap_err();
        assert_eq!(problems.len(), 6, "{problems:?}");
        assert_eq!(
            origin("https://Feeds.QHome.cloud:8443/x").unwrap(),
            "https://feeds.qhome.cloud:8443"
        );
        assert_eq!(
            origin("HTTPS://qhome.cloud").unwrap(),
            "https://qhome.cloud"
        );
        assert!(origin("https://").is_err());
        assert!(origin("https://-a.example").is_err());
        assert!(origin("https://[2001:db8::1]/").is_err());
    }

    // ------------------------------------------------------------ reports

    fn report_request(
        content_type: &str,
        body: impl Into<Body>,
        peer: Option<&str>,
    ) -> axum::http::Request<Body> {
        let mut request = axum::http::Request::builder()
            .method(Method::POST)
            .uri(REPORT_PATH)
            .header(CONTENT_TYPE, content_type)
            .body(body.into())
            .unwrap();
        if let Some(peer) = peer {
            let addr: SocketAddr = format!("{peer}:50000").parse().unwrap();
            request.extensions_mut().insert(ConnectInfo(addr));
        }
        request
    }

    fn reports_app() -> (Router, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&lines);
        let reports = CspReports::new(Log::new(move |l| sink.lock().unwrap().push(l.to_owned())));
        let router = report_router(reports).layer(axum::Extension(TrustedProxies::none()));
        (router, lines)
    }

    async fn status(app: &Router, request: axum::http::Request<Body>) -> StatusCode {
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.headers().get(CACHE_CONTROL).unwrap(), "no-store");
        response.status()
    }

    const LEGACY: &str = r#"{"csp-report":{"document-uri":"https://qhome.cloud/?q=private","violated-directive":"script-src-elem 'self'","effective-directive":"script-src-elem","blocked-uri":"https://evil.example:8443/x.js?token=secret","original-policy":"..."}}"#;

    #[tokio::test]
    async fn reports_are_counted_without_personal_data() {
        let (app, lines) = reports_app();
        for _ in 0..10 {
            let got = status(
                &app,
                report_request("application/csp-report", LEGACY, Some("198.51.100.7")),
            )
            .await;
            assert_eq!(got, StatusCode::NO_CONTENT);
        }
        let modern = r#"[
            {"type":"csp-violation","url":"https://qhome.cloud/en/","body":{"effectiveDirective":"img-src","blockedURL":"https://user:pw@Tracker.example/p.gif?id=42","documentURL":"https://qhome.cloud/en/"}},
            {"type":"csp-violation","body":{"effectiveDirective":"script-src-elem","blockedURL":"inline"}},
            {"type":"csp-violation","body":{"effectiveDirective":"script-src-elem","blockedURL":"chrome-extension://abc/x.js"}},
            {"type":"deprecation","body":{"id":"x"}}
        ]"#;
        let got = status(
            &app,
            report_request("application/reports+json", modern, Some("198.51.100.8")),
        )
        .await;
        assert_eq!(got, StatusCode::NO_CONTENT);
        let lines = lines.lock().unwrap();
        assert_eq!(
            *lines,
            [
                "csp-report: directive=script-src-elem blocked=https://evil.example:8443 count=1",
                "csp-report: directive=script-src-elem blocked=https://evil.example:8443 count=10",
                "csp-report: directive=img-src blocked=https://tracker.example count=1",
                "csp-report: directive=script-src-elem blocked=inline count=1",
            ]
        );
        let all = lines.join("\n");
        for secret in [
            "secret",
            "private",
            "198.51.100",
            "user",
            "pw",
            "42",
            "chrome-extension",
        ] {
            assert!(!all.contains(secret), "{secret} reached the log");
        }
    }

    #[tokio::test]
    async fn bad_reports_are_refused() {
        let (app, lines) = reports_app();
        let peer = Some("198.51.100.9");
        assert_eq!(
            status(&app, report_request("text/plain", LEGACY, peer)).await,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        assert_eq!(
            status(&app, report_request("application/json", "{not json", peer)).await,
            StatusCode::BAD_REQUEST
        );
        let big = format!(
            "{{\"csp-report\":{{\"blocked-uri\":\"{}\"}}}}",
            "a".repeat(REPORT_BODY_LIMIT)
        );
        assert_eq!(
            status(
                &app,
                report_request("application/csp-report", big.clone(), peer)
            )
            .await,
            StatusCode::PAYLOAD_TOO_LARGE
        );
        // A declared length over the limit is refused before reading.
        let mut declared = report_request("application/csp-report", "{}", peer);
        declared
            .headers_mut()
            .insert(CONTENT_LENGTH, HeaderValue::from(REPORT_BODY_LIMIT + 1));
        assert_eq!(status(&app, declared).await, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(
            status(
                &app,
                report_request("application/json; charset=utf-8", LEGACY, peer)
            )
            .await,
            StatusCode::NO_CONTENT
        );
        let get = axum::http::Request::builder()
            .uri(REPORT_PATH)
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            app.clone().oneshot(get).await.unwrap().status(),
            StatusCode::METHOD_NOT_ALLOWED
        );
        assert_eq!(lines.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn reports_are_rate_limited_per_client() {
        let (app, _) = reports_app();
        let mut accepted = 0;
        for _ in 0..30 {
            let got = status(
                &app,
                report_request("application/csp-report", LEGACY, Some("198.51.100.20")),
            )
            .await;
            if got == StatusCode::NO_CONTENT {
                accepted += 1;
            } else {
                assert_eq!(got, StatusCode::TOO_MANY_REQUESTS);
            }
        }
        assert_eq!(accepted, 20);
        // Another client is not affected.
        let got = status(
            &app,
            report_request("application/csp-report", LEGACY, Some("198.51.100.21")),
        )
        .await;
        assert_eq!(got, StatusCode::NO_CONTENT);
    }

    #[test]
    fn limiter_refills_groups_ipv6_and_bounds_memory() {
        let t0 = Instant::now();
        let mut limiter = RateLimiter::new(t0);
        let a: IpAddr = "2001:db8:1:2::1".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2::ffff".parse().unwrap();
        for _ in 0..20 {
            assert!(limiter.allow(Some(a), t0));
        }
        assert!(!limiter.allow(Some(b), t0), "same /64 shares a bucket");
        assert!(limiter.allow(Some(b), t0 + Duration::from_secs(3)));
        // Many clients: the table never grows past its bound, the global
        // bucket caps the total.
        let mut limiter = RateLimiter::new(t0);
        let mut ok = 0;
        for i in 0..10_000u32 {
            let ip = IpAddr::from((0xC633_6400u32 | i).to_be_bytes());
            let now = t0 + Duration::from_millis(u64::from(i) * 10);
            if limiter.allow(Some(ip), now) {
                ok += 1;
            }
            assert!(limiter.clients.len() <= MAX_CLIENTS);
        }
        // 200 at once plus 2 per second over 100 s.
        assert!(ok <= 200 + 2 * 100 + 1, "{ok}");
        assert!(limiter.allow(None, t0 + Duration::from_secs(1_000)));
    }

    /// R0 security review m2: one client's burst of made-up pairs fills the
    /// table, yet a later real violation is still logged by name, and the
    /// table never grows past its bound.
    #[tokio::test]
    async fn a_flood_of_made_up_reports_cannot_hide_a_real_one() {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&lines);
        let reports = CspReports::new(Log::new(move |l| sink.lock().unwrap().push(l.to_owned())));
        let app = report_router(reports.clone()).layer(axum::Extension(TrustedProxies::none()));
        for burst in 0..20 {
            let body: Vec<String> = (0..MAX_REPORTS_PER_BODY)
                .map(|i| {
                    format!(
                        r#"{{"type":"csp-violation","body":{{"effectiveDirective":"img-src","blockedURL":"https://a{burst}-{i}.example/"}}}}"#
                    )
                })
                .collect();
            let body = format!("[{}]", body.join(","));
            let got = status(
                &app,
                report_request("application/reports+json", body, Some("203.0.113.5")),
            )
            .await;
            assert_eq!(got, StatusCode::NO_CONTENT);
        }
        assert_eq!(reports.0.seen.lock().unwrap().len(), MAX_KINDS);
        let got = status(
            &app,
            report_request("application/csp-report", LEGACY, Some("198.51.100.7")),
        )
        .await;
        assert_eq!(got, StatusCode::NO_CONTENT);
        assert_eq!(
            lines.lock().unwrap().last().unwrap(),
            "csp-report: directive=script-src-elem blocked=https://evil.example:8443 count=1"
        );
        assert!(reports.0.seen.lock().unwrap().len() <= MAX_KINDS);
        // Pairs not seen for an hour are forgotten when room is needed.
        let later = Instant::now() + KIND_TTL + Duration::from_secs(1);
        reports.record_at("img-src".into(), "https://b.example".into(), later);
        assert_eq!(reports.0.seen.lock().unwrap().len(), 1);
        // Directive names outside the CSP list are not keys of their own.
        assert_eq!(directive_name("made-up-directive"), "other");
    }

    /// R0 security review m2: clients at their steady rate (or one client
    /// sending as fast as it can) cannot push a quiet visitor's first report
    /// to 429; the last tokens of the global bucket are kept for it.
    #[test]
    fn steady_clients_cannot_drain_the_reserve() {
        let t0 = Instant::now();
        let client = |i: u32| IpAddr::from((0xCB00_7100u32 | i).to_be_bytes());
        // One client alone takes its burst and no more.
        let mut limiter = RateLimiter::new(t0);
        let taken = (0..1_000)
            .filter(|_| limiter.allow(Some(client(0)), t0))
            .count();
        assert_eq!(taken, 20);
        assert!(limiter.global.tokens >= GLOBAL_BURST - CLIENT_BURST);
        // Twelve clients: a burst each, then one request a second each for
        // a minute (four times their steady rate together, twice the refill).
        let mut limiter = RateLimiter::new(t0);
        for i in 0..12 {
            for _ in 0..20 {
                limiter.allow(Some(client(i)), t0);
            }
        }
        for sec in 1..=60 {
            for i in 0..12 {
                limiter.allow(Some(client(i)), t0 + Duration::from_secs(sec));
            }
        }
        let now = t0 + Duration::from_secs(60);
        assert!(limiter.global.tokens >= GLOBAL_RESERVE - 12.0);
        assert!(
            limiter.allow(Some(client(100)), now),
            "a quiet visitor gets in"
        );
    }

    #[test]
    fn blocked_values_are_reduced() {
        assert_eq!(
            blocked_origin("https://a.example/p?q=1").as_deref(),
            Some("https://a.example")
        );
        assert_eq!(
            blocked_origin("wss://a.example:444").as_deref(),
            Some("wss://a.example:444")
        );
        assert_eq!(
            blocked_origin("data:image/png;base64,AAAA").as_deref(),
            Some("data:")
        );
        assert_eq!(blocked_origin("eval").as_deref(), Some("eval"));
        assert_eq!(blocked_origin("").as_deref(), Some("none"));
        assert_eq!(blocked_origin("moz-extension://x").as_deref(), None);
        assert_eq!(blocked_origin("weird thing").as_deref(), Some("other"));
        assert_eq!(
            blocked_origin("https://a\u{0007}b/").as_deref(),
            Some("other")
        );
        assert_eq!(directive_name("frame-src 'none'"), "frame-src");
        assert_eq!(directive_name("script-src;evil"), "other");
        assert!(
            is_power_of_ten(1)
                && is_power_of_ten(1000)
                && !is_power_of_ten(20)
                && !is_power_of_ten(0)
        );
    }
}
