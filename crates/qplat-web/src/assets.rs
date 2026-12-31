//! Asset serving (ARCHITECTURE-D0 § 3.1, § 3.2).
//!
//! Two modes behind one [`Assets`] value:
//!
//! - **Embedded** (release, and debug when `dist/` exists): the table that
//!   `cargo xtask assets` wrote and the app's build script compiled in
//!   ([`Embedded`]). Files are served under their content-hashed names only,
//!   with `Cache-Control: public, max-age=31536000, immutable`, a strong
//!   `ETag` per representation and the pre-compressed `br` or `gzip` copy
//!   the request accepts (`Vary: Accept-Encoding`).
//! - **Disk** (debug build without `dist/`): files read from `web/` on each
//!   request under their plain names with `no-store`, so CSS and JS edits
//!   need no rebuild. The stylesheet is concatenated on the fly in
//!   `css/order.txt` order, exactly as `xtask assets` does.
//!
//! Templates ask [`Assets::url`] for every asset URL; the bootstrap script
//! that the page inlines comes from [`Assets::boot_script`], and its CSP
//! hash from [`Assets::boot_hash`] (equal to what
//! [`crate::security::Policy`] puts in `script-src`).
//!
//! [`compressed`] and [`html`] compress a rendered page or JSON body per
//! request (brotli quality 5 or gzip, by `Accept-Encoding`).

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::Path as UrlPath;
use axum::http::header::{
    ACCEPT_ENCODING, CACHE_CONTROL, CONTENT_ENCODING, CONTENT_TYPE, ETAG, IF_NONE_MATCH, VARY,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use sha2::{Digest, Sha256};

/// URL prefix of the hashed assets.
pub const PREFIX: &str = "/assets/";
/// `Cache-Control` of a hashed asset.
pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";
/// `Cache-Control` of a fixed-name file ([`FIXED_NAMES`]).
pub const FIXED_CACHE: &str = "public, max-age=86400";
/// `Cache-Control` of a page: always revalidate (ARCHITECTURE-D0 § 3.2).
pub const HTML_CACHE: &str = "no-cache";
/// `Cache-Control` of disk mode, of 404s and of JSON that must not be kept.
pub const NO_STORE: &str = "no-store";
/// `Content-Type` of a page.
pub const HTML_TYPE: &str = "text/html; charset=utf-8";
/// Files clients ask for by convention, served at `/<name>` from
/// `web/static/` (ARCHITECTURE-D0 § 3.1). The list is closed.
pub const FIXED_NAMES: [&str; 8] = [
    "favicon.ico",
    "favicon.svg",
    "apple-touch-icon.png",
    "manifest.webmanifest",
    "og.png",
    // the web app icons of manifest.webmanifest (R2-06)
    "icon-192.png",
    "icon-512.png",
    "icon-maskable-512.png",
];
/// Logical name of the one stylesheet, built from `web/css/order.txt`.
pub const STYLESHEET: &str = "css/app.css";
/// The inline bootstrap, relative to `web/`; never served as a file in
/// embedded mode.
pub const BOOT_SCRIPT: &str = "js/boot.js";

/// Brotli quality and window for per-request compression (§ 3.2).
const DYNAMIC_BROTLI_QUALITY: u32 = 5;
const BROTLI_WINDOW: u32 = 22;

/// One file of the embedded table, as the app's build script writes it.
#[derive(Debug)]
pub struct EmbeddedFile {
    /// Name used in templates: `css/app.css`, `js/main.js`, `favicon.ico`.
    pub logical: &'static str,
    /// URL it is served at: `/assets/css/app.<hash>.css`, `/favicon.ico`.
    pub url: &'static str,
    /// First 16 hex digits of the SHA-256 of `raw` (the `ETag`).
    pub hash: &'static str,
    pub raw: &'static [u8],
    /// Brotli copy, when smaller than `raw`.
    pub br: Option<&'static [u8]>,
    /// Gzip copy, when smaller than `raw`.
    pub gzip: Option<&'static [u8]>,
}

/// The table `crates/qdash/build.rs` generates from `dist/manifest.json`.
#[derive(Debug)]
pub struct Embedded {
    /// The exact bytes the page puts between `<script>` and `</script>`.
    pub boot_script: &'static str,
    pub files: &'static [EmbeddedFile],
}

/// The asset set the app serves; cheap to clone.
#[derive(Clone, Debug)]
pub struct Assets(Arc<Mode>);

#[derive(Debug)]
enum Mode {
    Embedded {
        table: &'static Embedded,
        by_logical: HashMap<&'static str, usize>,
        by_url: HashMap<&'static str, usize>,
    },
    Disk {
        root: PathBuf,
        boot_script: String,
    },
}

impl Assets {
    /// Serves the compiled-in table.
    pub fn embedded(table: &'static Embedded) -> Self {
        let mut by_logical = HashMap::with_capacity(table.files.len());
        let mut by_url = HashMap::with_capacity(table.files.len());
        for (i, file) in table.files.iter().enumerate() {
            by_logical.insert(file.logical, i);
            by_url.insert(file.url, i);
        }
        Self(Arc::new(Mode::Embedded {
            table,
            by_logical,
            by_url,
        }))
    }

    /// Serves `web_dir` from disk (development). Reads the bootstrap once:
    /// the CSP hash is fixed at start, so a `boot.js` edit needs a restart.
    pub fn disk(web_dir: impl Into<PathBuf>) -> std::io::Result<Self> {
        let root = web_dir.into();
        let boot_script = std::fs::read_to_string(root.join(BOOT_SCRIPT))?;
        Ok(Self(Arc::new(Mode::Disk { root, boot_script })))
    }

    /// `true` for the compiled-in table, `false` in disk mode.
    pub fn is_embedded(&self) -> bool {
        matches!(*self.0, Mode::Embedded { .. })
    }

    /// The URL of an asset by its logical name (`css/app.css`,
    /// `fonts/x.woff2`, `favicon.ico`): the hashed name when embedded, the
    /// plain name on disk. An unknown name gives its plain URL, which answers
    /// 404 in embedded mode; the page tests catch that.
    pub fn url(&self, logical: &str) -> String {
        if let Mode::Embedded {
            table, by_logical, ..
        } = &*self.0
            && let Some(&i) = by_logical.get(logical)
        {
            return table.files[i].url.to_owned();
        }
        if FIXED_NAMES.contains(&logical) {
            format!("/{logical}")
        } else {
            format!("{PREFIX}{logical}")
        }
    }

    /// [`Self::url`] with `?v=<first 8 hex digits of the file's hash>`, for
    /// the fixed names (`favicon.ico`, …): their path never changes, so
    /// browsers keep an old icon long after a release. Disk mode and
    /// unknown names: the plain URL.
    pub fn versioned(&self, logical: &str) -> String {
        if let Mode::Embedded {
            table, by_logical, ..
        } = &*self.0
            && let Some(&i) = by_logical.get(logical)
            && let Some(v) = table.files[i].hash.get(..8)
        {
            return format!("{}?v={v}", table.files[i].url);
        }
        self.url(logical)
    }

    /// Every embedded file (empty in disk mode), for budget checks and
    /// `modulepreload` lists.
    pub fn files(&self) -> &[EmbeddedFile] {
        match &*self.0 {
            Mode::Embedded { table, .. } => table.files,
            Mode::Disk { .. } => &[],
        }
    }

    /// The bootstrap the page inlines, byte for byte.
    pub fn boot_script(&self) -> &str {
        match &*self.0 {
            Mode::Embedded { table, .. } => table.boot_script,
            Mode::Disk { boot_script, .. } => boot_script,
        }
    }

    /// `sha256-<base64>` of [`Self::boot_script`]: the `script-src` source
    /// that lets exactly these bytes run.
    pub fn boot_hash(&self) -> String {
        format!(
            "sha256-{}",
            crate::security::base64(&Sha256::digest(self.boot_script().as_bytes()))
        )
    }

    /// `GET /assets/{*path}` and `GET /<name>` for each of [`FIXED_NAMES`]
    /// (`HEAD` follows `GET`; other methods get 405).
    pub fn router<S: Clone + Send + Sync + 'static>(&self) -> Router<S> {
        let assets = self.clone();
        let mut router = Router::new().route(
            "/assets/{*path}",
            get(move |UrlPath(path): UrlPath<String>, headers: HeaderMap| {
                let assets = assets.clone();
                async move { assets.serve(&format!("{PREFIX}{path}"), &headers) }
            }),
        );
        for name in FIXED_NAMES {
            let assets = self.clone();
            router = router.route(
                &format!("/{name}"),
                get(move |headers: HeaderMap| {
                    let assets = assets.clone();
                    async move { assets.serve(&format!("/{name}"), &headers) }
                }),
            );
        }
        router
    }

    /// The response for the URL path `path` (`/assets/…` or `/<fixed>`).
    pub fn serve(&self, path: &str, request: &HeaderMap) -> Response {
        match &*self.0 {
            Mode::Embedded { table, by_url, .. } => match by_url.get(path) {
                Some(&i) => serve_embedded(&table.files[i], request),
                None => not_found(),
            },
            Mode::Disk { root, .. } => serve_disk(root, path),
        }
    }
}

fn serve_embedded(file: &'static EmbeddedFile, request: &HeaderMap) -> Response {
    let cache = if file.url.starts_with(PREFIX) {
        IMMUTABLE
    } else {
        FIXED_CACHE
    };
    let varies = file.br.is_some() || file.gzip.is_some();
    let encoding = negotiate(request, file.br.is_some(), file.gzip.is_some());
    let (body, etag) = match encoding {
        Encoding::Brotli => (file.br.unwrap_or(file.raw), format!("\"{}-br\"", file.hash)),
        Encoding::Gzip => (
            file.gzip.unwrap_or(file.raw),
            format!("\"{}-gz\"", file.hash),
        ),
        Encoding::Identity => (file.raw, format!("\"{}\"", file.hash)),
    };

    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    if let Ok(v) = HeaderValue::from_str(&etag) {
        headers.insert(ETAG, v);
    }
    if varies {
        headers.insert(VARY, HeaderValue::from_static("Accept-Encoding"));
    }
    if if_none_match(request, &etag) {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static(content_type(file.logical)),
    );
    if let Some(token) = encoding.token() {
        headers.insert(CONTENT_ENCODING, HeaderValue::from_static(token));
    }
    (headers, Body::from(body)).into_response()
}

/// Disk mode. Blocking reads are acceptable here: debug builds only, a
/// handful of small files, one developer.
fn serve_disk(root: &Path, path: &str) -> Response {
    let bytes = if let Some(name) = path.strip_prefix('/').filter(|n| FIXED_NAMES.contains(n)) {
        std::fs::read(root.join("static").join(name)).ok()
    } else if let Some(rel) = path.strip_prefix(PREFIX) {
        if rel == STYLESHEET {
            read_stylesheet(root)
        } else {
            safe_relative(rel).and_then(|p| std::fs::read(root.join(p)).ok())
        }
    } else {
        None
    };
    match bytes {
        Some(bytes) => (
            [
                (CONTENT_TYPE, content_type(path)),
                (CACHE_CONTROL, NO_STORE),
            ],
            bytes,
        )
            .into_response(),
        None => not_found(),
    }
}

/// A path under `web/` that disk mode may serve: no empty, `.`/`..` or
/// hidden segment, no backslash, not under `templates/` or `static/`.
fn safe_relative(rel: &str) -> Option<PathBuf> {
    let segments: Vec<&str> = rel.split('/').collect();
    let ok = !rel.contains('\\')
        && segments
            .iter()
            .all(|s| !s.is_empty() && !s.starts_with('.'))
        && !matches!(segments.first(), Some(&("templates" | "static")));
    ok.then(|| segments.iter().collect())
}

/// `css/order.txt` concatenated: one file name per line (blank lines and
/// `#` comments skipped), each file followed by a newline if it lacks one.
/// `xtask assets` builds `css/app.css` the same way.
fn read_stylesheet(root: &Path) -> Option<Vec<u8>> {
    let css = root.join("css");
    let order = std::fs::read_to_string(css.join("order.txt")).ok()?;
    let mut out = Vec::new();
    for name in order
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let mut part = std::fs::read(css.join(safe_relative(name)?)).ok()?;
        if part.last().is_some_and(|b| *b != b'\n') {
            part.push(b'\n');
        }
        out.extend_from_slice(&part);
    }
    Some(out)
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [
            (CONTENT_TYPE, "text/plain; charset=utf-8"),
            (CACHE_CONTROL, NO_STORE),
        ],
        "not found",
    )
        .into_response()
}

/// `true` when the request's `If-None-Match` names `etag` or `*` (weak
/// comparison, as RFC 9110 § 13.1.2 asks).
fn if_none_match(request: &HeaderMap, etag: &str) -> bool {
    request
        .get_all(IF_NONE_MATCH)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(str::trim)
        .any(|tag| tag == "*" || tag.strip_prefix("W/").unwrap_or(tag) == etag)
}

/// The `Content-Type` for a file name, by extension. Unknown →
/// `application/octet-stream` (with `nosniff`, never run as script).
pub fn content_type(name: &str) -> &'static str {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "html" => HTML_TYPE,
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        _ => "application/octet-stream",
    }
}

/// A content coding qdash can send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Brotli,
    Gzip,
    Identity,
}

impl Encoding {
    /// The `Content-Encoding` token; `None` for identity.
    pub fn token(self) -> Option<&'static str> {
        match self {
            Self::Brotli => Some("br"),
            Self::Gzip => Some("gzip"),
            Self::Identity => None,
        }
    }
}

/// Picks the coding to send from the request's `Accept-Encoding` and the
/// codings on offer: highest `q` wins, ties go to br, then gzip, then
/// identity. No header → identity. When nothing offered is acceptable,
/// identity anyway (RFC 9110 § 12.5.3 allows it; a 406 helps nobody).
pub fn negotiate(request: &HeaderMap, brotli: bool, gzip: bool) -> Encoding {
    let mut q: HashMap<String, f32> = HashMap::new();
    let mut seen = false;
    for value in request.get_all(ACCEPT_ENCODING) {
        let Ok(value) = value.to_str() else { continue };
        for item in value.split(',') {
            let mut parts = item.split(';');
            let coding = parts.next().unwrap_or("").trim().to_ascii_lowercase();
            if coding.is_empty() {
                continue;
            }
            seen = true;
            let weight = parts
                .filter_map(|p| p.trim().strip_prefix("q="))
                .find_map(|v| v.trim().parse::<f32>().ok())
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            let coding = if coding == "x-gzip" {
                "gzip".to_owned()
            } else {
                coding
            };
            q.insert(coding, weight);
        }
    }
    if !seen {
        return Encoding::Identity;
    }
    let star = q.get("*").copied();
    let weight = |name: &str| q.get(name).copied().or(star).unwrap_or(0.0);
    let identity = q.get("identity").copied().or(star).unwrap_or(1.0);
    let mut best = (Encoding::Identity, identity);
    for (encoding, offered, name) in [
        (Encoding::Gzip, gzip, "gzip"),
        (Encoding::Brotli, brotli, "br"),
    ] {
        let w = weight(name);
        if offered && w > 0.0 && w >= best.1 {
            best = (encoding, w);
        }
    }
    best.0
}

/// A dynamic body compressed for this request (brotli quality 5 or gzip),
/// with `Vary: Accept-Encoding`. Identity when the client takes neither
/// or compression does not shrink the body.
pub fn compressed(
    body: impl Into<Vec<u8>>,
    content_type: &'static str,
    cache_control: &'static str,
    request: &HeaderMap,
) -> Response {
    let raw = body.into();
    let encoding = negotiate(request, true, true);
    let packed = match encoding {
        Encoding::Brotli => {
            let mut w = brotli::CompressorWriter::new(
                Vec::new(),
                4096,
                DYNAMIC_BROTLI_QUALITY,
                BROTLI_WINDOW,
            );
            w.write_all(&raw).ok().map(|()| w.into_inner())
        }
        Encoding::Gzip => {
            let mut w = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            w.write_all(&raw).and_then(|()| w.finish()).ok()
        }
        Encoding::Identity => None,
    };
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache_control));
    headers.insert(VARY, HeaderValue::from_static("Accept-Encoding"));
    match (packed, encoding.token()) {
        (Some(packed), Some(token)) if packed.len() < raw.len() => {
            headers.insert(CONTENT_ENCODING, HeaderValue::from_static(token));
            (headers, packed).into_response()
        }
        _ => (headers, raw).into_response(),
    }
}

/// A rendered page: `text/html`, `Cache-Control: no-cache`, compressed per
/// request.
pub fn html(body: impl Into<Vec<u8>>, request: &HeaderMap) -> Response {
    compressed(body, HTML_TYPE, HTML_CACHE, request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    use axum::body::to_bytes;
    use axum::http::{Method, Request};
    use tower::ServiceExt;

    const BOOT: &str = "try{document.documentElement.dataset.theme=\"light\"}catch(e){}";
    const CSS: &[u8] = b"body{background:url(\"../fonts/f.0123456789abcdef.woff2\")}\n";

    fn br(data: &[u8]) -> &'static [u8] {
        let mut w = brotli::CompressorWriter::new(Vec::new(), 4096, 11, 22);
        w.write_all(data).unwrap();
        Vec::leak(w.into_inner())
    }

    fn gz(data: &[u8]) -> &'static [u8] {
        let mut w = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        w.write_all(data).unwrap();
        Vec::leak(w.finish().unwrap())
    }

    /// A table shaped like the build script's output: a stylesheet with
    /// both copies, a font with none, a fixed-name icon.
    fn table() -> &'static Embedded {
        let css = CSS.repeat(20).leak();
        let files = vec![
            EmbeddedFile {
                logical: "css/app.css",
                url: "/assets/css/app.aaaaaaaaaaaaaaaa.css",
                hash: "aaaaaaaaaaaaaaaa",
                raw: css,
                br: Some(br(css)),
                gzip: Some(gz(css)),
            },
            EmbeddedFile {
                logical: "fonts/f.woff2",
                url: "/assets/fonts/f.0123456789abcdef.woff2",
                hash: "0123456789abcdef",
                raw: b"wOF2 not really",
                br: None,
                gzip: None,
            },
            EmbeddedFile {
                logical: "favicon.ico",
                url: "/favicon.ico",
                hash: "bbbbbbbbbbbbbbbb",
                raw: b"\0\0\x01\0",
                br: None,
                gzip: None,
            },
        ];
        Box::leak(Box::new(Embedded {
            boot_script: BOOT,
            files: files.leak(),
        }))
    }

    async fn get(
        assets: &Assets,
        method: Method,
        path: &str,
        headers: &[(&str, &str)],
    ) -> Response {
        let mut request = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            request = request.header(*k, *v);
        }
        assets
            .router::<()>()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    fn header<'a>(r: &'a Response, name: &str) -> Option<&'a str> {
        r.headers().get(name).map(|v| v.to_str().unwrap())
    }

    async fn body(r: Response) -> Vec<u8> {
        to_bytes(r.into_body(), usize::MAX).await.unwrap().to_vec()
    }

    fn unbrotli(data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        brotli::Decompressor::new(data, 4096)
            .read_to_end(&mut out)
            .unwrap();
        out
    }

    fn ungzip(data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(data)
            .read_to_end(&mut out)
            .unwrap();
        out
    }

    fn accept(value: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(ACCEPT_ENCODING, HeaderValue::from_str(value).unwrap());
        h
    }

    #[test]
    fn url_gives_hashed_names_when_embedded_and_plain_names_on_disk() {
        let embedded = Assets::embedded(table());
        assert!(embedded.is_embedded());
        assert_eq!(
            embedded.url("css/app.css"),
            "/assets/css/app.aaaaaaaaaaaaaaaa.css"
        );
        assert_eq!(embedded.url("favicon.ico"), "/favicon.ico");
        let versioned = embedded.versioned("favicon.ico");
        assert!(versioned.starts_with("/favicon.ico?v="), "{versioned}");
        assert_eq!(versioned.len(), "/favicon.ico?v=".len() + 8);
        assert_eq!(embedded.url("js/missing.js"), "/assets/js/missing.js");
        assert_eq!(embedded.files().len(), 3);

        let dir = TempWeb::new("url");
        let disk = Assets::disk(&dir.0).unwrap();
        assert!(!disk.is_embedded());
        assert_eq!(disk.url("css/app.css"), "/assets/css/app.css");
        assert_eq!(disk.url("og.png"), "/og.png");
        assert!(disk.files().is_empty());
    }

    #[test]
    fn boot_hash_is_the_csp_source_of_the_exact_bytes() {
        let assets = Assets::embedded(table());
        assert_eq!(assets.boot_script(), BOOT);
        let policy =
            crate::security::Policy::new(BOOT, &crate::security::Sources::default()).unwrap();
        assert_eq!(assets.boot_hash(), policy.script_hash());
        // Independent value: printf '%s' "$BOOT" | openssl dgst -sha256 -binary | base64
        assert_eq!(
            assets.boot_hash(),
            "sha256-WXovsYuyvWxCF47Av5Uli5ZNbFvGCiV/5PkIHrhudr0="
        );
    }

    #[tokio::test]
    async fn hashed_asset_is_immutable_typed_and_negotiated() {
        let assets = Assets::embedded(table());
        let url = "/assets/css/app.aaaaaaaaaaaaaaaa.css";
        let raw = table().files[0].raw;

        let r = get(
            &assets,
            Method::GET,
            url,
            &[("accept-encoding", "gzip, br")],
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(header(&r, "cache-control"), Some(IMMUTABLE));
        assert_eq!(header(&r, "content-type"), Some("text/css; charset=utf-8"));
        assert_eq!(header(&r, "vary"), Some("Accept-Encoding"));
        assert_eq!(header(&r, "content-encoding"), Some("br"));
        assert_eq!(header(&r, "etag"), Some("\"aaaaaaaaaaaaaaaa-br\""));
        assert_eq!(unbrotli(&body(r).await), raw);

        let r = get(&assets, Method::GET, url, &[("accept-encoding", "gzip")]).await;
        assert_eq!(header(&r, "content-encoding"), Some("gzip"));
        assert_eq!(header(&r, "etag"), Some("\"aaaaaaaaaaaaaaaa-gz\""));
        assert_eq!(ungzip(&body(r).await), raw);

        let r = get(&assets, Method::GET, url, &[]).await;
        assert_eq!(header(&r, "content-encoding"), None);
        assert_eq!(header(&r, "vary"), Some("Accept-Encoding"));
        assert_eq!(header(&r, "etag"), Some("\"aaaaaaaaaaaaaaaa\""));
        assert_eq!(body(r).await, raw);
    }

    #[tokio::test]
    async fn etag_revalidation_answers_304_per_representation() {
        let assets = Assets::embedded(table());
        let url = "/assets/css/app.aaaaaaaaaaaaaaaa.css";
        let r = get(
            &assets,
            Method::GET,
            url,
            &[
                ("accept-encoding", "br"),
                ("if-none-match", "\"x\", W/\"aaaaaaaaaaaaaaaa-br\""),
            ],
        )
        .await;
        assert_eq!(r.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(header(&r, "etag"), Some("\"aaaaaaaaaaaaaaaa-br\""));
        assert_eq!(header(&r, "cache-control"), Some(IMMUTABLE));
        assert!(body(r).await.is_empty());

        // The identity tag does not match the brotli representation.
        let r = get(
            &assets,
            Method::GET,
            url,
            &[
                ("accept-encoding", "br"),
                ("if-none-match", "\"aaaaaaaaaaaaaaaa\""),
            ],
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn binary_asset_and_fixed_name_files() {
        let assets = Assets::embedded(table());
        let r = get(
            &assets,
            Method::GET,
            "/assets/fonts/f.0123456789abcdef.woff2",
            &[("accept-encoding", "br, gzip")],
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(header(&r, "content-type"), Some("font/woff2"));
        assert_eq!(header(&r, "content-encoding"), None);
        assert_eq!(header(&r, "vary"), None);
        assert_eq!(header(&r, "cache-control"), Some(IMMUTABLE));

        let r = get(&assets, Method::GET, "/favicon.ico", &[]).await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(header(&r, "cache-control"), Some(FIXED_CACHE));
        assert_eq!(header(&r, "content-type"), Some("image/x-icon"));
        assert_eq!(header(&r, "etag"), Some("\"bbbbbbbbbbbbbbbb\""));

        // Fixed name not in the table, logical name, unknown hash: 404.
        for path in [
            "/og.png",
            "/assets/css/app.css",
            "/assets/css/app.0000000000000000.css",
            "/assets/favicon.ico",
        ] {
            let r = get(&assets, Method::GET, path, &[]).await;
            assert_eq!(r.status(), StatusCode::NOT_FOUND, "{path}");
            assert_eq!(header(&r, "cache-control"), Some(NO_STORE));
        }
    }

    #[tokio::test]
    async fn head_follows_get_and_other_methods_are_refused() {
        let assets = Assets::embedded(table());
        let url = "/assets/css/app.aaaaaaaaaaaaaaaa.css";
        let r = get(&assets, Method::HEAD, url, &[]).await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(header(&r, "cache-control"), Some(IMMUTABLE));
        assert!(body(r).await.is_empty());
        let r = get(&assets, Method::POST, url, &[]).await;
        assert_eq!(r.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[test]
    fn negotiation_follows_q_values() {
        let pick = |v: &str| negotiate(&accept(v), true, true);
        assert_eq!(negotiate(&HeaderMap::new(), true, true), Encoding::Identity);
        assert_eq!(pick("gzip, deflate, br, zstd"), Encoding::Brotli);
        assert_eq!(pick("br;q=0.5, gzip"), Encoding::Gzip);
        assert_eq!(pick("br;q=0, gzip;q=0"), Encoding::Identity);
        assert_eq!(pick("x-gzip"), Encoding::Gzip);
        assert_eq!(pick("*"), Encoding::Brotli);
        assert_eq!(pick("BR ; Q=1"), Encoding::Brotli);
        assert_eq!(pick("identity"), Encoding::Identity);
        assert_eq!(pick("gzip;q=0.5, identity;q=0.8"), Encoding::Identity);
        assert_eq!(pick("deflate"), Encoding::Identity);
        assert_eq!(pick("identity;q=0, deflate"), Encoding::Identity);
        assert_eq!(negotiate(&accept("br"), false, true), Encoding::Identity);
        assert_eq!(negotiate(&accept("br, gzip"), false, true), Encoding::Gzip);
    }

    #[test]
    fn content_types_by_extension() {
        for (name, ty) in [
            ("a.css", "text/css; charset=utf-8"),
            ("a.js", "text/javascript; charset=utf-8"),
            ("manifest.webmanifest", "application/manifest+json"),
            ("a.SVG", "image/svg+xml"),
            ("a.woff2", "font/woff2"),
            ("og.png", "image/png"),
            ("favicon.ico", "image/x-icon"),
            ("favicon.svg", "image/svg+xml"),
            ("a.json", "application/json"),
            ("noext", "application/octet-stream"),
        ] {
            assert_eq!(content_type(name), ty, "{name}");
        }
    }

    #[tokio::test]
    async fn html_is_no_cache_and_compressed_per_request() {
        let page = "<!doctype html><p>xin chào</p>".repeat(50);
        let r = html(page.clone(), &accept("gzip, br"));
        assert_eq!(header(&r, "cache-control"), Some(HTML_CACHE));
        assert_eq!(header(&r, "content-type"), Some(HTML_TYPE));
        assert_eq!(header(&r, "vary"), Some("Accept-Encoding"));
        assert_eq!(header(&r, "content-encoding"), Some("br"));
        assert_eq!(unbrotli(&body(r).await), page.as_bytes());

        let r = html(page.clone(), &accept("gzip"));
        assert_eq!(header(&r, "content-encoding"), Some("gzip"));
        assert_eq!(ungzip(&body(r).await), page.as_bytes());

        let r = html(page.clone(), &HeaderMap::new());
        assert_eq!(header(&r, "content-encoding"), None);
        assert_eq!(header(&r, "vary"), Some("Accept-Encoding"));
        assert_eq!(body(r).await, page.as_bytes());

        // Too small to shrink: sent as is.
        let r = compressed("{}", "application/json", NO_STORE, &accept("br"));
        assert_eq!(header(&r, "content-encoding"), None);
        assert_eq!(header(&r, "cache-control"), Some(NO_STORE));
    }

    /// A throw-away `web/` folder for disk mode, removed on drop.
    struct TempWeb(PathBuf);

    impl TempWeb {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("qplat-web-assets-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            for (path, data) in [
                (BOOT_SCRIPT, BOOT.as_bytes()),
                ("css/order.txt", b"# order\ntokens.css\n\nbase.css\n"),
                ("css/tokens.css", b":root{--a:1}"),
                ("css/base.css", b"body{margin:0}\n"),
                ("js/main.js", b"import \"./x.js\";\n"),
                ("static/favicon.ico", b"ico"),
                ("templates/base.html", b"<html>"),
                (".secret", b"no"),
            ] {
                let file = root.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, data).unwrap();
            }
            Self(root)
        }
    }

    impl Drop for TempWeb {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn disk_mode_serves_plain_names_uncached() {
        let dir = TempWeb::new("disk");
        let assets = Assets::disk(&dir.0).unwrap();
        assert_eq!(assets.boot_script(), BOOT);

        let r = get(&assets, Method::GET, "/assets/css/app.css", &[]).await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(header(&r, "cache-control"), Some(NO_STORE));
        assert_eq!(header(&r, "content-type"), Some("text/css; charset=utf-8"));
        assert_eq!(body(r).await, b":root{--a:1}\nbody{margin:0}\n");

        let r = get(&assets, Method::GET, "/assets/js/main.js", &[]).await;
        assert_eq!(
            header(&r, "content-type"),
            Some("text/javascript; charset=utf-8")
        );
        assert_eq!(body(r).await, b"import \"./x.js\";\n");

        // An edit shows on the next request.
        std::fs::write(dir.0.join("js/main.js"), "edited").unwrap();
        let r = get(&assets, Method::GET, "/assets/js/main.js", &[]).await;
        assert_eq!(body(r).await, b"edited");

        let r = get(&assets, Method::GET, "/favicon.ico", &[]).await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(header(&r, "cache-control"), Some(NO_STORE));

        for path in [
            "/assets/templates/base.html",
            "/assets/static/favicon.ico",
            "/assets/.secret",
            "/assets/js/../.secret",
            "/assets/js/%2e%2e/.secret",
            "/assets/js//main.js",
            "/assets/js/missing.js",
            "/og.png",
        ] {
            let r = get(&assets, Method::GET, path, &[]).await;
            assert_eq!(r.status(), StatusCode::NOT_FOUND, "{path}");
        }
    }

    #[test]
    fn disk_mode_needs_the_bootstrap() {
        let root = std::env::temp_dir().join(format!("qplat-web-empty-{}", std::process::id()));
        assert!(Assets::disk(root).is_err());
    }
}
