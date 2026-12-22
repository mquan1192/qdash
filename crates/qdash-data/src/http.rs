//! The one shared HTTP client (RQ-03, RQ-08, ARCHITECTURE-D0 § 4.1).
//!
//! - `GET` only; `User-Agent: qdash/<version>` unless the request names
//!   another; URLs are built in or come from config.
//! - Redirects are not followed: a 3xx is returned as it is. A request
//!   marked [`Request::same_site`] follows up to [`MAX_HOPS`] of them, on
//!   https and on the same host only (with or without `www.`), so no request
//!   leaves the configured site.
//! - `https://` only, TLS verified by rustls (ring provider) against the
//!   system root store. Plain `http://` is refused, except to a loopback
//!   address when [`HttpOptions::allow_loopback_http`] is set (tests), and
//!   for a request marked [`Request::local`] (a health check of a site on
//!   the same host, at an address the operator's environment gives).
//! - Time limits: connect (DNS, TCP and TLS together) and total (headers and
//!   body); body size cap. Each request may tighten them (health: 3 s / 5 s,
//!   64 KiB read and dropped).
//! - Errors carry a [`ErrorKind`] for public answers and a detail for logs.
//!   The detail may name a private host: it never reaches a public response.

use std::error::Error as StdError;
use std::fmt;
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use bytes::{Bytes, BytesMut};
use http::header::{ACCEPT, CONTENT_LENGTH, ETAG, IF_NONE_MATCH, LOCATION, USER_AGENT};
use http::{HeaderValue, Method, Uri};
use http_body_util::{BodyExt, Empty};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioTimer};
use rustls::RootCertStore;

/// `qdash/<version>`.
pub const USER_AGENT_VALUE: &str = concat!("qdash/", env!("CARGO_PKG_VERSION"));

/// One mebibyte, the default body cap.
pub const MIB: usize = 1024 * 1024;

/// Most redirects one [`Request::same_site`] request follows.
pub const MAX_HOPS: usize = 3;

type BoxError = Box<dyn StdError + Send + Sync>;

/// Limits of the shared client. Defaults are RQ-03's (10 s, 1 MiB) and
/// RQ-08's connect limit and pool idle time (3 s, 90 s).
#[derive(Debug, Clone)]
pub struct HttpOptions {
    /// DNS, TCP connect and TLS handshake together.
    pub connect_timeout: Duration,
    /// Default limit for the whole request (headers and body).
    pub timeout: Duration,
    /// Default body cap; a larger body is an error.
    pub max_body: usize,
    /// How long an idle kept-alive connection stays in the pool.
    pub pool_idle: Duration,
    /// Allow `http://` to 127.0.0.0/8, `::1` and `localhost` (local test servers).
    pub allow_loopback_http: bool,
}

impl Default for HttpOptions {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(3),
            timeout: Duration::from_secs(10),
            max_body: MIB,
            pool_idle: Duration::from_secs(90),
            allow_loopback_http: false,
        }
    }
}

/// Why a request or an update failed. Stable keys for public answers come
/// from [`ErrorKind::key`] (sources) and [`ErrorKind::health_reason`] (RQ-08).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// A time limit passed.
    Timeout,
    /// The host name did not resolve.
    Dns,
    /// TCP connect failed or the connection broke.
    Connect,
    /// TLS handshake or certificate failure.
    Tls,
    /// Not the expected status, a redirect, or a broken HTTP answer.
    Http,
    /// The body is larger than the cap.
    TooLarge,
    /// The bytes are not the expected format (feed prefix, JSON).
    Parse,
    /// Well-formed but rejected: missing field, out-of-range number, future
    /// timestamp, a "fresh but empty" list.
    Invalid,
    /// The URL is not one this client may call (not https, credentials in it).
    Url,
}

impl ErrorKind {
    /// Key in the source envelope (`timeout`, `connect`, `http`, `parse`, `invalid`).
    pub fn key(self) -> &'static str {
        match self {
            ErrorKind::Timeout => "timeout",
            ErrorKind::Dns | ErrorKind::Connect | ErrorKind::Tls | ErrorKind::Url => "connect",
            ErrorKind::Http | ErrorKind::TooLarge => "http",
            ErrorKind::Parse => "parse",
            ErrorKind::Invalid => "invalid",
        }
    }

    /// RQ-08 `reason` of a down service (`timeout`, `connect`, `dns`, `tls`, `status`).
    pub fn health_reason(self) -> &'static str {
        match self {
            ErrorKind::Timeout => "timeout",
            ErrorKind::Dns => "dns",
            ErrorKind::Tls => "tls",
            ErrorKind::Connect | ErrorKind::Url => "connect",
            ErrorKind::Http | ErrorKind::TooLarge | ErrorKind::Parse | ErrorKind::Invalid => {
                "status"
            }
        }
    }
}

/// A failed fetch: a kind for answers and a detail for the log only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchError {
    kind: ErrorKind,
    detail: String,
}

impl FetchError {
    pub fn new(kind: ErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Text for the operator's log; may name hosts. Never put it in an answer.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.detail)
    }
}

impl StdError for FetchError {}

/// What to do with the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyLimit {
    /// Read it whole; more than this many bytes is [`ErrorKind::TooLarge`].
    Keep(usize),
    /// Read at most this many bytes and drop them (health checks).
    Discard(usize),
}

/// One `GET`.
#[derive(Debug, Clone)]
pub struct Request<'a> {
    url: &'a str,
    timeout: Option<Duration>,
    body: Option<BodyLimit>,
    if_none_match: Option<&'a str>,
    local: bool,
    agent: Option<&'a str>,
    same_site: bool,
}

impl<'a> Request<'a> {
    pub fn get(url: &'a str) -> Self {
        Self {
            url,
            timeout: None,
            body: None,
            if_none_match: None,
            local: false,
            agent: None,
            same_site: false,
        }
    }

    /// `User-Agent` of this request, instead of [`USER_AGENT_VALUE`].
    pub fn user_agent(mut self, agent: &'a str) -> Self {
        self.agent = Some(agent);
        self
    }

    /// Follow redirects that stay on the site (see the module text).
    pub fn same_site(mut self) -> Self {
        self.same_site = true;
        self
    }

    /// A local address from the operator (`QHOME_LOCAL_<ID>`): plain
    /// `http://` is allowed for this request.
    pub fn local(mut self, local: bool) -> Self {
        self.local = local;
        self
    }

    /// Total limit for this request, instead of [`HttpOptions::timeout`].
    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = Some(d);
        self
    }

    /// Body handling, instead of `Keep(HttpOptions::max_body)`.
    pub fn body(mut self, limit: BodyLimit) -> Self {
        self.body = Some(limit);
        self
    }

    /// Revalidate with a stored `ETag`; a match answers 304 with no body.
    pub fn if_none_match(mut self, etag: Option<&'a str>) -> Self {
        self.if_none_match = etag;
        self
    }
}

/// A received answer (any status, redirects included).
#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub etag: Option<String>,
    /// Empty when the body was discarded.
    pub body: Bytes,
    /// From sending the request to the response headers.
    pub latency: Duration,
    /// `Location` of a redirect that was not followed.
    pub location: Option<String>,
}

impl Response {
    /// Itself when the status is 200, else an `http` error that names the
    /// status (and where a redirect points, for the operator's log).
    pub fn ok(self) -> Result<Self, FetchError> {
        if self.status == 200 {
            return Ok(self);
        }
        let to = self
            .location
            .map(|l| format!(", redirect to {}", l.chars().take(200).collect::<String>()))
            .unwrap_or_default();
        Err(FetchError::new(
            ErrorKind::Http,
            format!("status {}{to}", self.status),
        ))
    }
}

type Connector = TimeoutConnector<HttpsConnector<HttpConnector>>;

/// The shared client; cheap to clone (one connection pool).
#[derive(Clone)]
pub struct Http {
    client: Client<Connector, Empty<Bytes>>,
    opts: Arc<HttpOptions>,
}

impl fmt::Debug for Http {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Http").field("opts", &self.opts).finish()
    }
}

static ROOTS_WARNED: AtomicBool = AtomicBool::new(false);

impl Http {
    /// A client trusting the system root store (`SSL_CERT_FILE`,
    /// `SSL_CERT_DIR` or the distribution's bundle). With no roots, every
    /// https request fails with [`ErrorKind::Tls`]; this is logged once.
    pub fn new(opts: HttpOptions) -> Self {
        let found = rustls_native_certs::load_native_certs();
        let mut roots = RootCertStore::empty();
        let (added, _ignored) = roots.add_parsable_certificates(found.certs);
        if added == 0 && !ROOTS_WARNED.swap(true, Ordering::Relaxed) {
            log::error!(
                "no TLS root certificates found ({} errors); https fetches will fail",
                found.errors.len()
            );
        }
        Self::with_roots(opts, roots)
    }

    /// A client trusting exactly `roots`.
    #[allow(
        clippy::expect_used,
        reason = "built once at start from fixed settings, not from input"
    )]
    pub fn with_roots(opts: HttpOptions, roots: RootCertStore) -> Self {
        // rustls 0.23.48 deprecated the ring provider because it has no
        // post-quantum key exchange. qdash only reads public data over
        // these connections, so that is accepted; the provider with it
        // (aws-lc-rs) carries the OpenSSL licence, outside deny.toml (R0-11,
        // recorded in STATUS).
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("the ring provider supports the default TLS versions")
            .with_root_certificates(roots)
            .with_no_client_auth();
        let mut tcp = HttpConnector::new();
        tcp.enforce_http(false);
        tcp.set_nodelay(true);
        tcp.set_connect_timeout(Some(opts.connect_timeout));
        let https = HttpsConnectorBuilder::new()
            .with_tls_config(tls)
            // Scheme policy is enforced in `send`, before any connection.
            .https_or_http()
            .enable_http1()
            .wrap_connector(tcp);
        let connector = TimeoutConnector {
            inner: https,
            timeout: opts.connect_timeout,
        };
        let client = Client::builder(TokioExecutor::new())
            .pool_idle_timeout(opts.pool_idle)
            .pool_max_idle_per_host(2)
            .pool_timer(TokioTimer::new())
            .timer(TokioTimer::new())
            .build(connector);
        Self {
            client,
            opts: Arc::new(opts),
        }
    }

    pub fn options(&self) -> &HttpOptions {
        &self.opts
    }

    /// `GET url` with the default limits.
    pub async fn get(&self, url: &str) -> Result<Response, FetchError> {
        self.send(Request::get(url)).await
    }

    /// One `GET` (see [`Request::same_site`] for redirects). The time limit
    /// covers every hop.
    pub async fn send(&self, req: Request<'_>) -> Result<Response, FetchError> {
        let total = req.timeout.unwrap_or(self.opts.timeout);
        let mut uri = self.check_url(req.url, req.local)?;
        let work = async {
            let mut hops = 0usize;
            loop {
                let resp = self.once(&req, uri.clone()).await?;
                let next = (req.same_site && hops < MAX_HOPS)
                    .then(|| resp.location.as_deref().and_then(|l| next_hop(&uri, l)))
                    .flatten();
                let Some(next) = next else {
                    return Ok(resp);
                };
                uri = self.check_url(&next, req.local)?;
                hops = hops.saturating_add(1);
            }
        };
        match tokio::time::timeout(total, work).await {
            Ok(result) => result,
            Err(_) => Err(FetchError::new(
                ErrorKind::Timeout,
                format!("no complete answer within {} ms", total.as_millis()),
            )),
        }
    }

    async fn once(&self, req: &Request<'_>, uri: Uri) -> Result<Response, FetchError> {
        let agent = match req.agent {
            Some(a) => HeaderValue::from_str(a)
                .map_err(|_| FetchError::new(ErrorKind::Url, "a bad User-Agent"))?,
            None => HeaderValue::from_static(USER_AGENT_VALUE),
        };
        let mut builder = http::Request::builder()
            .method(Method::GET)
            .uri(uri)
            .header(USER_AGENT, agent)
            .header(ACCEPT, HeaderValue::from_static("*/*"));
        if let Some(tag) = req.if_none_match
            && let Ok(v) = HeaderValue::from_str(tag)
        {
            builder = builder.header(IF_NONE_MATCH, v);
        }
        let request = builder
            .body(Empty::new())
            .map_err(|e| FetchError::new(ErrorKind::Url, e.to_string()))?;
        let limit = req.body.unwrap_or(BodyLimit::Keep(self.opts.max_body));
        let started = Instant::now();
        let resp = self.client.request(request).await.map_err(classify)?;
        let latency = started.elapsed();
        let status = resp.status().as_u16();
        let header = |name| {
            resp.headers()
                .get(name)
                .and_then(|v: &HeaderValue| v.to_str().ok())
                .map(str::to_owned)
        };
        let etag = header(ETAG);
        let location = header(LOCATION).filter(|_| matches!(status, 301 | 302 | 303 | 307 | 308));
        let declared = header(CONTENT_LENGTH).and_then(|v| v.parse::<u64>().ok());
        let body = read_body(resp.into_body(), limit, declared).await?;
        Ok(Response {
            status,
            etag,
            body,
            latency,
            location,
        })
    }

    fn check_url(&self, url: &str, local: bool) -> Result<Uri, FetchError> {
        let uri: Uri = url
            .parse()
            .map_err(|e| FetchError::new(ErrorKind::Url, format!("bad URL: {e}")))?;
        let authority = uri
            .authority()
            .ok_or_else(|| FetchError::new(ErrorKind::Url, "URL without a host"))?;
        if authority.as_str().contains('@') {
            return Err(FetchError::new(ErrorKind::Url, "credentials in the URL"));
        }
        match uri.scheme_str() {
            Some("https") => Ok(uri),
            Some("http") if local => Ok(uri),
            Some("http") if self.opts.allow_loopback_http && is_loopback(authority.host()) => {
                Ok(uri)
            }
            _ => Err(FetchError::new(
                ErrorKind::Url,
                "only https:// URLs are fetched",
            )),
        }
    }
}

/// The address a redirect of `from` leads to, when it stays on the site: an
/// absolute path, or an `https` URL whose host is the same but for a leading
/// `www.`. Anything else is not followed.
fn next_hop(from: &Uri, location: &str) -> Option<String> {
    let host = from.authority()?;
    if location.starts_with('/') && !location.starts_with("//") {
        return Some(format!("{}://{host}{location}", from.scheme_str()?));
    }
    let to: Uri = location.parse().ok()?;
    let bare = |h: &str| {
        let h = h.to_ascii_lowercase();
        h.strip_prefix("www.").map(str::to_owned).unwrap_or(h)
    };
    let same = to.scheme_str() == Some("https")
        && to.port().is_none()
        && to.host().map(bare) == Some(bare(host.host()));
    same.then(|| location.to_owned())
}

fn is_loopback(host: &str) -> bool {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    bare.eq_ignore_ascii_case("localhost")
        || bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

async fn read_body(
    mut body: hyper::body::Incoming,
    limit: BodyLimit,
    declared: Option<u64>,
) -> Result<Bytes, FetchError> {
    let (cap, keep) = match limit {
        BodyLimit::Keep(n) => (n, true),
        BodyLimit::Discard(n) => (n, false),
    };
    if keep && declared.is_some_and(|len| len > cap as u64) {
        return Err(too_large(cap));
    }
    let mut buf = BytesMut::new();
    let mut seen = 0usize;
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|e| FetchError::new(ErrorKind::Connect, chain(&e)))?;
        let Ok(data) = frame.into_data() else {
            continue; // trailers
        };
        seen = seen.saturating_add(data.len());
        if seen > cap {
            if keep {
                return Err(too_large(cap));
            }
            break; // health: enough read; dropping the body closes the connection
        }
        if keep {
            buf.extend_from_slice(&data);
        }
    }
    Ok(buf.freeze())
}

fn too_large(cap: usize) -> FetchError {
    FetchError::new(ErrorKind::TooLarge, format!("body larger than {cap} bytes"))
}

/// Maps a client error to a kind by walking its source chain.
fn classify(err: hyper_util::client::legacy::Error) -> FetchError {
    let text = chain(&err);
    let mut nodes = Vec::new();
    collect(&err, &mut nodes);
    let found = nodes.iter().find_map(|e| {
        if e.is::<ConnectTimeout>() {
            return Some(ErrorKind::Timeout);
        }
        if e.is::<rustls::Error>() {
            return Some(ErrorKind::Tls);
        }
        match e.downcast_ref::<std::io::Error>() {
            Some(io) if io.kind() == std::io::ErrorKind::TimedOut => Some(ErrorKind::Timeout),
            _ => None,
        }
    });
    let kind = found.unwrap_or(if err.is_connect() {
        // shortcut: hyper-util's resolver error type is private; its message
        // "dns error" is the only marker. Re-check when hyper-util changes.
        if text.contains("dns error") {
            ErrorKind::Dns
        } else {
            ErrorKind::Connect
        }
    } else {
        ErrorKind::Http
    });
    FetchError::new(kind, text)
}

/// Every error in the chain, looking inside boxes and `io::Error`s too:
/// `io::Error` hides its inner error from `source()`.
fn collect<'a>(err: &'a (dyn StdError + 'static), out: &mut Vec<&'a (dyn StdError + 'static)>) {
    if out.len() > 32 {
        return;
    }
    out.push(err);
    if let Some(inner) = err
        .downcast_ref::<std::io::Error>()
        .and_then(|io| io.get_ref())
    {
        collect(inner, out);
    }
    if let Some(next) = err.source() {
        collect(next, out);
    }
}

fn chain(err: &(dyn StdError + 'static)) -> String {
    let mut out = err.to_string();
    let mut source = err.source();
    while let Some(e) = source {
        out.push_str(": ");
        out.push_str(&e.to_string());
        source = e.source();
    }
    out
}

/// The connect limit was reached (DNS, TCP and TLS together).
#[derive(Debug)]
struct ConnectTimeout;

impl fmt::Display for ConnectTimeout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("connect timed out")
    }
}

impl StdError for ConnectTimeout {}

/// Wraps a connector so that the whole connection setup has one time limit.
#[derive(Clone)]
struct TimeoutConnector<C> {
    inner: C,
    timeout: Duration,
}

impl<C> tower_service::Service<Uri> for TimeoutConnector<C>
where
    C: tower_service::Service<Uri>,
    C::Future: Send + 'static,
    C::Error: Into<BoxError>,
{
    type Response = C::Response;
    type Error = BoxError;
    type Future = Pin<Box<dyn Future<Output = Result<C::Response, BoxError>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), BoxError>> {
        self.inner.poll_ready(cx).map_err(Into::into)
    }

    fn call(&mut self, dst: Uri) -> Self::Future {
        let fut = self.inner.call(dst);
        let limit = self.timeout;
        Box::pin(async move {
            match tokio::time::timeout(limit, fut).await {
                Ok(result) => result.map_err(Into::into),
                Err(_) => Err(Box::new(ConnectTimeout) as BoxError),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts() {
        assert!(is_loopback("127.0.0.1"));
        assert!(is_loopback("[::1]"));
        assert!(is_loopback("LOCALHOST"));
        assert!(!is_loopback("10.0.0.1"));
        assert!(!is_loopback("example.com"));
    }

    #[test]
    fn public_keys_never_widen() {
        assert_eq!(ErrorKind::Dns.key(), "connect");
        assert_eq!(ErrorKind::TooLarge.key(), "http");
        assert_eq!(ErrorKind::Dns.health_reason(), "dns");
        assert_eq!(ErrorKind::Http.health_reason(), "status");
    }

    #[tokio::test]
    async fn refuses_plain_http_and_credentials() {
        let strict = Http::with_roots(HttpOptions::default(), RootCertStore::empty());
        for url in [
            "http://127.0.0.1:9/x",
            "http://example.com/",
            "ftp://example.com/",
            "https://user:pw@example.com/",
            "/relative",
        ] {
            let err = strict.get(url).await.unwrap_err();
            assert_eq!(err.kind(), ErrorKind::Url, "{url}");
        }
        let loose = Http::with_roots(
            HttpOptions {
                allow_loopback_http: true,
                ..HttpOptions::default()
            },
            RootCertStore::empty(),
        );
        let err = loose.get("http://example.com/").await.unwrap_err();
        assert_eq!(
            err.kind(),
            ErrorKind::Url,
            "only loopback may be plain http"
        );
    }
}
