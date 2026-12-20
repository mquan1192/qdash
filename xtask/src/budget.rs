//! `cargo xtask budget [--binary PATH] [--json PATH] [--require]`: the size
//! gates of 06-BUDGETS from `dist/manifest.json` and from `/` and `/en/` as
//! served by the release binary (ARCHITECTURE-D0 § 9, RQ-07 D2), and the
//! JS total tripwire of R2-PLAN § 4.1 (every script, lazy ones too).
//!
//! First-load set of a page: module scripts, `modulepreload` links and the
//! static-import closure of both (read from `dist/`); inline scripts count by
//! their gzip size. Dynamic `import()` targets are "lazy" and not counted.
//! Sizes are gzip (the `.gz` file of the manifest; raw when gzip is not
//! smaller); brotli is printed beside it. A URL the page references that the
//! manifest does not know fails the run: the size tool must not be blind.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value, json};

use crate::harness::{self, Cmp, Gate, Limits, Server, Unit};

/// One file of `dist/manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub url: String,
    pub file: String,
    pub raw: u64,
    pub gzip: Option<u64>,
    pub br: Option<u64>,
}

impl Asset {
    /// Compressed size on the budget basis: gzip, or raw when gzip is absent.
    pub fn wire(&self) -> u64 {
        self.gzip.map_or(self.raw, |g| g.min(self.raw))
    }
}

/// `url -> asset`.
pub type Manifest = BTreeMap<String, Asset>;

pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let files = v
        .get("files")
        .and_then(Value::as_array)
        .ok_or("manifest.json has no `files` array")?;
    let mut out = Manifest::new();
    for f in files {
        let s = |k: &str| f.get(k).and_then(Value::as_str).map(str::to_owned);
        let n = |k: &str| f.get(k).and_then(Value::as_u64);
        let (Some(url), Some(file), Some(raw)) = (s("url"), s("file"), n("raw")) else {
            return Err(format!("manifest entry without url, file or raw: {f}"));
        };
        out.insert(
            url.clone(),
            Asset {
                url,
                file,
                raw,
                gzip: n("gzip"),
                br: n("br"),
            },
        );
    }
    Ok(out)
}

// ---------------------------------------------------------------- HTML scan

/// What the first-load analysis needs from a page.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PageRefs {
    pub scripts: Vec<String>,
    pub modulepreloads: Vec<String>,
    pub stylesheets: Vec<String>,
    pub font_preloads: Vec<String>,
    /// Bodies of executable inline `<script>` elements (no `src`, no data type).
    pub inline_scripts: Vec<String>,
    pub inline_styles: Vec<String>,
}

/// Attributes of one start tag, names lower-cased.
fn attrs(tag: &str) -> BTreeMap<String, String> {
    let b = tag.as_bytes();
    let mut i = tag.find(|c: char| c.is_whitespace()).unwrap_or(tag.len());
    let mut out = BTreeMap::new();
    while i < b.len() {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'/' {
            i += 1;
        }
        if start == i {
            i += 1;
            continue;
        }
        let name = tag[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                i += 1;
                let s = i;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                value = tag[s..i].to_owned();
                i += 1;
            } else {
                let s = i;
                while i < b.len() && !b[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = tag[s..i].to_owned();
            }
        }
        out.insert(name, value);
    }
    out
}

pub fn scan_html(html: &str) -> PageRefs {
    let mut refs = PageRefs::default();
    let lower = html.to_ascii_lowercase();
    let mut pos = 0;
    while let Some(rel) = html[pos..].find('<') {
        let at = pos + rel;
        if html[at..].starts_with("<!--") {
            pos = html[at..].find("-->").map_or(html.len(), |e| at + e + 3);
            continue;
        }
        let Some(end_rel) = html[at..].find('>') else {
            break;
        };
        let end = at + end_rel;
        let tag = &html[at + 1..end];
        let name: String = tag
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        pos = end + 1;
        match name.as_str() {
            "script" | "style" => {
                let close = format!("</{name}");
                let body_end = lower[pos..].find(&close).map_or(html.len(), |e| pos + e);
                let body = &html[pos..body_end];
                let a = attrs(tag);
                if name == "style" {
                    refs.inline_styles.push(body.to_owned());
                } else if let Some(src) = a.get("src") {
                    if is_js_type(a.get("type")) {
                        refs.scripts.push(src.clone());
                    }
                } else if is_js_type(a.get("type")) {
                    refs.inline_scripts.push(body.to_owned());
                }
                pos = html[body_end..]
                    .find('>')
                    .map_or(html.len(), |e| body_end + e + 1);
            }
            "link" => {
                let a = attrs(tag);
                let rel: Vec<String> = a
                    .get("rel")
                    .map(|r| r.split_whitespace().map(str::to_ascii_lowercase).collect())
                    .unwrap_or_default();
                let Some(href) = a.get("href") else { continue };
                let has = |w: &str| rel.iter().any(|r| r == w);
                if has("stylesheet") {
                    refs.stylesheets.push(href.clone());
                } else if has("modulepreload") {
                    refs.modulepreloads.push(href.clone());
                } else if has("preload")
                    && a.get("as").is_some_and(|v| v.eq_ignore_ascii_case("font"))
                {
                    refs.font_preloads.push(href.clone());
                }
            }
            _ => {}
        }
    }
    refs
}

fn is_js_type(t: Option<&String>) -> bool {
    t.is_none_or(|t| {
        let t = t.trim().to_ascii_lowercase();
        t.is_empty() || t == "module" || t == "text/javascript" || t == "application/javascript"
    })
}

// ---------------------------------------------------------------- JS imports

/// Static and dynamic import specifiers of a JavaScript module.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Imports {
    pub static_: Vec<String>,
    pub dynamic: Vec<String>,
}

pub fn scan_imports(js: &str) -> Imports {
    let mut out = Imports::default();
    let b = js.as_bytes();
    let word = |i: usize, w: &str| -> bool {
        b[i..].starts_with(w.as_bytes())
            && (i == 0
                || !(b[i - 1].is_ascii_alphanumeric()
                    || b[i - 1] == b'_'
                    || b[i - 1] == b'$'
                    || b[i - 1] == b'.'))
    };
    let quoted = |mut i: usize| -> Option<String> {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let q = *b.get(i)?;
        if q != b'"' && q != b'\'' {
            return None;
        }
        let s = i + 1;
        let e = js[s..].find(q as char)? + s;
        Some(js[s..e].to_owned())
    };
    let mut i = 0;
    while i < b.len() {
        if word(i, "import") {
            let mut j = i + 6;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if b.get(j) == Some(&b'(') {
                if let Some(s) = quoted(j + 1) {
                    out.dynamic.push(s);
                }
            } else if let Some(s) = quoted(j) {
                out.static_.push(s);
            }
            i += 6;
        } else if word(i, "from") && b.get(i + 4).is_some_and(|c| !c.is_ascii_alphanumeric()) {
            if let Some(s) = quoted(i + 4) {
                out.static_.push(s);
            }
            i += 4;
        } else {
            i += 1;
        }
    }
    out
}

/// Resolves `spec` against the URL of the importing file.
pub fn resolve_url(base: &str, spec: &str) -> String {
    if spec.starts_with('/') {
        return spec.to_owned();
    }
    let mut parts: Vec<&str> = base.split('/').collect();
    parts.pop();
    for seg in spec.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

// ---------------------------------------------------------------- CSS fonts

/// Font file URLs of the `@font-face` rules whose `unicode-range` is absent or
/// covers Vietnamese (U+1EA0..U+1EF9 letters with stacked marks).
pub fn css_fonts(css: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = css;
    while let Some(i) = rest.find("@font-face") {
        rest = &rest[i + "@font-face".len()..];
        let Some(open) = rest.find('{') else { break };
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        let block = &rest[open + 1..open + close];
        rest = &rest[open + close..];
        if !covers_vietnamese(block) {
            continue;
        }
        let mut b = block;
        while let Some(u) = b.find("url(") {
            b = &b[u + 4..];
            let Some(e) = b.find(')') else { break };
            let url = b[..e].trim().trim_matches(['"', '\'']);
            if !url.starts_with("data:") {
                out.push(url.to_owned());
            }
            b = &b[e..];
        }
    }
    out
}

fn covers_vietnamese(block: &str) -> bool {
    let Some(i) = block.find("unicode-range") else {
        return true;
    };
    let value = block[i..].split_once(':').map_or("", |(_, v)| v);
    let value = value.split(';').next().unwrap_or("");
    let target = 0x1EA0_u32;
    value.split(',').any(|r| {
        let r = r
            .trim()
            .trim_start_matches(['U', 'u'])
            .trim_start_matches('+');
        let (lo, hi) = r.split_once('-').unwrap_or((r, r));
        if lo.contains('?') {
            let lo_v = u32::from_str_radix(&lo.replace('?', "0"), 16).unwrap_or(u32::MAX);
            let hi_v = u32::from_str_radix(&lo.replace('?', "F"), 16).unwrap_or(0);
            return (lo_v..=hi_v).contains(&target);
        }
        match (u32::from_str_radix(lo, 16), u32::from_str_radix(hi, 16)) {
            (Ok(l), Ok(h)) => (l..=h).contains(&target),
            _ => false,
        }
    })
}

// ---------------------------------------------------------------- analysis

/// Sizes of one page's first load.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct FirstLoad {
    pub js_files: Vec<String>,
    pub js_gzip: u64,
    pub js_br: u64,
    pub inline_js_gzip: u64,
    pub lazy: Vec<String>,
    pub lazy_gzip: u64,
    pub css_files: Vec<String>,
    pub css_gzip: u64,
    pub css_br: u64,
    pub inline_css_gzip: u64,
    pub font_files: Vec<String>,
    pub font_bytes: u64,
}

pub fn gzip_len(text: &str) -> u64 {
    let mut enc = GzEncoder::new(Vec::new(), Compression::best());
    let _ = enc.write_all(text.as_bytes());
    enc.finish().map_or(text.len() as u64, |v| v.len() as u64)
}

/// Reads a file of `dist/` by manifest entry.
type Reader<'a> = dyn Fn(&Asset) -> Result<String, String> + 'a;

pub fn analyze(
    refs: &PageRefs,
    manifest: &Manifest,
    read: &Reader<'_>,
) -> Result<FirstLoad, String> {
    let mut fl = FirstLoad::default();
    let known = |url: &str| -> Result<&Asset, String> {
        manifest
            .get(url)
            .ok_or_else(|| format!("the page references {url}, which dist/manifest.json does not list (the size tool is blind to it)"))
    };

    // JavaScript: roots, then the static closure; dynamic targets are lazy.
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut lazy: BTreeSet<String> = BTreeSet::new();
    let mut queue: Vec<String> = refs
        .scripts
        .iter()
        .chain(&refs.modulepreloads)
        .cloned()
        .collect();
    while let Some(url) = queue.pop() {
        if !seen.insert(url.clone()) {
            continue;
        }
        let asset = known(&url)?;
        let imports = scan_imports(&read(asset)?);
        for s in imports.static_ {
            queue.push(resolve_url(&url, &s));
        }
        for d in imports.dynamic {
            lazy.insert(resolve_url(&url, &d));
        }
    }
    for url in &seen {
        let a = known(url)?;
        fl.js_gzip += a.wire();
        fl.js_br += a.br.unwrap_or_else(|| a.wire());
        fl.js_files.push(url.clone());
    }
    for body in &refs.inline_scripts {
        let g = gzip_len(body);
        fl.inline_js_gzip += g;
        fl.js_gzip += g;
        fl.js_br += g;
    }
    for url in lazy.difference(&seen) {
        if let Some(a) = manifest.get(url) {
            fl.lazy_gzip += a.wire();
            fl.lazy.push(url.clone());
        }
    }

    // CSS and the fonts it declares.
    let mut font_urls: BTreeSet<String> = refs.font_preloads.iter().cloned().collect();
    for url in &refs.stylesheets {
        let a = known(url)?;
        fl.css_gzip += a.wire();
        fl.css_br += a.br.unwrap_or_else(|| a.wire());
        fl.css_files.push(url.clone());
        for f in css_fonts(&read(a)?) {
            font_urls.insert(resolve_url(url, &f));
        }
    }
    for body in &refs.inline_styles {
        let g = gzip_len(body);
        fl.inline_css_gzip += g;
        fl.css_gzip += g;
        fl.css_br += g;
        for f in css_fonts(body) {
            font_urls.insert(f);
        }
    }
    for url in font_urls {
        let a = known(&url)?;
        fl.font_bytes += a.raw;
        fl.font_files.push(url);
    }
    Ok(fl)
}

// ---------------------------------------------------------------- JS total

/// Every script the site ships, gzip: the modules of the manifest (lazy
/// ones too), the service worker and the inline bootstrap. Lazy code is
/// late, not free (R2-PLAN § 4.1 tripwire).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct JsTotal {
    pub files: usize,
    pub gzip: u64,
    pub br: u64,
}

/// [`JsTotal`] from `dist/manifest.json`; `boot` is the bootstrap's text.
pub fn js_total(manifest_text: &str, boot: &str) -> Result<JsTotal, String> {
    let v: Value = serde_json::from_str(manifest_text).map_err(|e| e.to_string())?;
    let mut scripts: Vec<Asset> = parse_manifest(manifest_text)?
        .into_values()
        .filter(|a| a.file.ends_with(".js") || a.file.ends_with(".mjs"))
        .collect();
    if let Some(w) = v.get("worker").filter(|w| !w.is_null()) {
        let w = parse_manifest(&json!({ "files": [w] }).to_string())?;
        scripts.extend(w.into_values());
    }
    let mut total = JsTotal::default();
    for a in &scripts {
        total.files += 1;
        total.gzip += a.wire();
        total.br += a.br.unwrap_or_else(|| a.wire());
    }
    let g = gzip_len(boot);
    total.files += 1;
    total.gzip += g;
    total.br += g;
    Ok(total)
}

// ---------------------------------------------------------------- command

/// One page: path, first-load sizes, HTML gzip and brotli wire bytes.
type Page<'a> = (&'a str, FirstLoad, u64, u64);

const USAGE_DIST: &str = "--dist";

pub fn run(args: &[String]) -> Result<(), String> {
    let (common, dist) = harness::parse_common(args, USAGE_DIST)?;
    if !cfg!(target_os = "linux") && !common.require {
        println!("xtask budget: skipped (Linux only; pass --require to fail instead)");
        return Ok(());
    }
    let root = harness::root();
    let limits = Limits::load(&root.join("tests/budgets.json"))?;
    let dist = dist.unwrap_or_else(|| root.join("dist"));
    let manifest_text = fs::read_to_string(dist.join("manifest.json")).map_err(|e| {
        format!(
            "{}: {e} (run `cargo xtask assets` first)",
            dist.join("manifest.json").display()
        )
    })?;
    let manifest = parse_manifest(&manifest_text)?;
    let (binary, musl) = harness::default_binary(common.binary);
    let json_path = common
        .json
        .unwrap_or_else(|| root.join("target/budget/budget.json"));

    let mut server = Server::start(&binary)?;
    let mut pages: Vec<Page<'_>> = Vec::new();
    for path in ["/", "/en/"] {
        let (html_gzip, html_br, body) = fetch_html(&server, path)?;
        let refs = scan_html(&String::from_utf8_lossy(&body));
        let read = |a: &Asset| -> Result<String, String> { read_asset(&dist, a) };
        let first = analyze(&refs, &manifest, &read).map_err(|e| format!("{path}: {e}"))?;
        pages.push((path, first, html_gzip, html_br));
    }
    server.stop();
    drop(server);

    let boot_file = serde_json::from_str::<Value>(&manifest_text)
        .ok()
        .and_then(|v| {
            v.pointer("/boot/file")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .ok_or("manifest.json has no boot.file")?;
    let boot = fs::read_to_string(dist.join(&boot_file))
        .map_err(|e| format!("{}: {e}", dist.join(&boot_file).display()))?;
    let total = js_total(&manifest_text, &boot)?;

    let binary_bytes = fs::metadata(&binary).map_or(0, |m| m.len());
    let gates = build_gates(&limits, &pages, &total, binary_bytes);
    let report = json!({
        "binary": binary.display().to_string(),
        "binary_is_musl": musl,
        "basis": "gzip (manifest .gz size, raw when gzip is not smaller); inline scripts and styles gzip level 9; fonts raw WOFF2",
        "pages": pages.iter().map(|(p, f, g, b)| json!({
            "path": p, "html_gzip": g, "html_br": b,
            "js_files": f.js_files, "js_gzip": f.js_gzip, "js_br": f.js_br,
            "inline_js_gzip": f.inline_js_gzip, "lazy": f.lazy, "lazy_gzip": f.lazy_gzip,
            "css_files": f.css_files, "css_gzip": f.css_gzip, "css_br": f.css_br,
            "inline_css_gzip": f.inline_css_gzip,
            "font_files": f.font_files, "font_bytes": f.font_bytes,
        })).collect::<Vec<_>>(),
        "js_total": { "files": total.files, "gzip": total.gzip, "br": total.br },
    });
    if !musl {
        println!(
            "note: {} is not a musl build; sizes are unaffected, binary size is the glibc figure",
            binary.display()
        );
    }
    harness::finish(&gates, report, &json_path, "budget")
}

fn read_asset(dist: &Path, a: &Asset) -> Result<String, String> {
    let p: PathBuf = dist.join(&a.file);
    fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Gzip wire length, brotli wire length and the identity body of one page.
fn fetch_html(server: &Server, path: &str) -> Result<(u64, u64, Vec<u8>), String> {
    let mut conn = harness::Conn::open(server.addr).map_err(|e| e.to_string())?;
    let gz = conn
        .get(path, Some("gzip"))
        .map_err(|e| format!("GET {path}: {e}"))?;
    if gz.status != 200 {
        return Err(format!("GET {path}: status {}", gz.status));
    }
    if gz.header("content-encoding") != Some("gzip") {
        return Err(format!("GET {path}: expected content-encoding gzip"));
    }
    let wire_gz = gz.body.len() as u64;
    let br = conn
        .get(path, Some("br"))
        .map_err(|e| format!("GET {path} (br): {e}"))?;
    let wire_br = br.body.len() as u64;
    // The identity body is what the scanner reads.
    let plain = conn
        .get(path, Some("identity"))
        .map_err(|e| format!("GET {path} (identity): {e}"))?;
    if plain.status != 200 {
        return Err(format!("GET {path} (identity): status {}", plain.status));
    }
    Ok((wire_gz, wire_br, plain.body))
}

pub fn build_gates(
    limits: &Limits,
    pages: &[Page<'_>],
    total: &JsTotal,
    binary_bytes: u64,
) -> Vec<Gate> {
    let worst = |f: &dyn Fn(&Page<'_>) -> u64| -> u64 { pages.iter().map(f).max().unwrap_or(0) };
    let per_page = |f: &dyn Fn(&Page<'_>) -> String| -> String {
        pages
            .iter()
            .map(|p| format!("{} {}", p.0, f(p)))
            .collect::<Vec<_>>()
            .join("; ")
    };
    let kb = |n: u64| format!("{:.1} KB", n as f64 / 1000.0);
    let mut gates = vec![
        Gate::new(
            "JS first load (gzip)",
            worst(&|p| p.1.js_gzip) as f64,
            limits.js_bytes,
            Unit::Bytes,
            Cmp::AtMost,
            format!(
                "{}; br {}; {} modules + {} inline; lazy {}",
                per_page(&|p| kb(p.1.js_gzip)),
                kb(worst(&|p| p.1.js_br)),
                pages.first().map_or(0, |p| p.1.js_files.len()),
                pages
                    .first()
                    .map_or(0, |p| usize::from(p.1.inline_js_gzip > 0)),
                kb(worst(&|p| p.1.lazy_gzip)),
            ),
        ),
        Gate::new(
            "CSS (gzip)",
            worst(&|p| p.1.css_gzip) as f64,
            limits.css_bytes,
            Unit::Bytes,
            Cmp::AtMost,
            format!(
                "{}; br {}",
                per_page(&|p| kb(p.1.css_gzip)),
                kb(worst(&|p| p.1.css_br))
            ),
        ),
        Gate::new(
            "Font files",
            worst(&|p| p.1.font_files.len() as u64) as f64,
            limits.font_files,
            Unit::Count,
            Cmp::AtMost,
            per_page(&|p| p.1.font_files.len().to_string()),
        ),
        Gate::new(
            "Font bytes (WOFF2)",
            worst(&|p| p.1.font_bytes) as f64,
            limits.font_bytes,
            Unit::Bytes,
            Cmp::AtMost,
            per_page(&|p| kb(p.1.font_bytes)),
        ),
        Gate::new(
            "HTML (gzip)",
            worst(&|p| p.2) as f64,
            limits.html_bytes,
            Unit::Bytes,
            Cmp::AtMost,
            format!("{}; br {}", per_page(&|p| kb(p.2)), kb(worst(&|p| p.3))),
        ),
    ];
    gates.push(Gate::new(
        "JS total (gzip, tripwire)",
        total.gzip as f64,
        limits.js_total_bytes,
        Unit::Bytes,
        Cmp::AtMost,
        format!(
            "{} scripts: modules, lazy ones, worker, bootstrap; br {}",
            total.files,
            kb(total.br)
        ),
    ));
    gates.push(Gate::new(
        "Binary size (tripwire)",
        binary_bytes as f64,
        limits.binary_bytes,
        Unit::Bytes,
        Cmp::AtMost,
        "stripped release binary".to_owned(),
    ));
    gates
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(url: &str, raw: u64, gzip: Option<u64>) -> Asset {
        Asset {
            url: url.to_owned(),
            file: url.trim_start_matches("/assets/").to_owned(),
            raw,
            gzip,
            br: gzip.map(|g| g - 1),
        }
    }

    #[test]
    fn manifest_is_parsed() {
        let m = parse_manifest(
            r#"{"files":[{"url":"/assets/a.js","file":"a.js","raw":100,"gzip":60,"br":50},
                         {"url":"/assets/f.woff2","file":"f.woff2","raw":900,"gzip":null,"br":null}]}"#,
        )
        .unwrap();
        assert_eq!(m["/assets/a.js"].wire(), 60);
        assert_eq!(m["/assets/f.woff2"].wire(), 900);
        assert!(parse_manifest("{}").is_err());
    }

    #[test]
    fn wire_never_exceeds_raw() {
        assert_eq!(asset("/assets/x", 10, Some(30)).wire(), 10);
    }

    const PAGE: &str = r#"<!doctype html><html><head>
<!-- <script src="/assets/js/commented.js"></script> -->
<link rel="preload" href="/assets/fonts/a.woff2" as="font" type="font/woff2" crossorigin>
<link rel='stylesheet' href='/assets/css/app.css'>
<link rel="modulepreload" href="/assets/js/dep.js">
<link rel="icon" href="/assets/icons/x.svg">
<script>window.boot = "x"</script>
<script type="application/json" id="s">{"a":1}</script>
<script type="module" src="/assets/js/main.js"></script>
<style>a{color:red}</style>
</head><body></body></html>"#;

    #[test]
    fn html_refs() {
        let r = scan_html(PAGE);
        assert_eq!(r.scripts, ["/assets/js/main.js"]);
        assert_eq!(r.modulepreloads, ["/assets/js/dep.js"]);
        assert_eq!(r.stylesheets, ["/assets/css/app.css"]);
        assert_eq!(r.font_preloads, ["/assets/fonts/a.woff2"]);
        assert_eq!(r.inline_scripts, ["window.boot = \"x\""]);
        assert_eq!(r.inline_styles, ["a{color:red}"]);
    }

    #[test]
    fn imports_static_and_dynamic() {
        let js = r#"import { a } from "./a.js";
import "./side.js";
export { b } from '../b.js';
const x = () => import("./lazy.js");
const s = "a from here"; // not an import
obj.import("./no.js");
"#;
        let i = scan_imports(js);
        assert_eq!(i.static_, ["./a.js", "./side.js", "../b.js"]);
        assert_eq!(i.dynamic, ["./lazy.js"]);
    }

    #[test]
    fn urls_resolve() {
        assert_eq!(
            resolve_url("/assets/js/main.js", "./registry.js"),
            "/assets/js/registry.js"
        );
        assert_eq!(
            resolve_url("/assets/js/features/t.js", "../core/dom.js"),
            "/assets/js/core/dom.js"
        );
        assert_eq!(
            resolve_url("/assets/css/app.css", "../fonts/f.woff2"),
            "/assets/fonts/f.woff2"
        );
        assert_eq!(
            resolve_url("/assets/css/app.css", "/assets/fonts/f.woff2"),
            "/assets/fonts/f.woff2"
        );
    }

    #[test]
    fn fonts_need_vietnamese_coverage() {
        let css = r#"@font-face{src:url("../fonts/vi.woff2");unicode-range:U+0000-00FF,U+1EA0-1EF9;}
@font-face{src:url("../fonts/latin-ext.woff2");unicode-range:U+0100-024F;}
@font-face{src:url(../fonts/any.woff2);}
@font-face{src:local("Arial");}
@font-face{src:url(data:font/woff2;base64,AAA);}"#;
        assert_eq!(css_fonts(css), ["../fonts/vi.woff2", "../fonts/any.woff2"]);
        assert!(covers_vietnamese("unicode-range: U+1E??;"));
        assert!(!covers_vietnamese("unicode-range: U+0400-045F;"));
    }

    fn manifest() -> Manifest {
        let mut m = Manifest::new();
        for (u, raw, gz) in [
            ("/assets/js/main.js", 400, Some(200)),
            ("/assets/js/dep.js", 300, Some(100)),
            ("/assets/js/util.js", 100, Some(50)),
            ("/assets/js/lazy.js", 1000, Some(500)),
            ("/assets/css/app.css", 5000, Some(900)),
            ("/assets/fonts/a.woff2", 2000, None),
        ] {
            m.insert(u.to_owned(), asset(u, raw, gz));
        }
        m
    }

    #[test]
    fn first_load_follows_static_imports_and_skips_lazy() {
        let refs = scan_html(PAGE);
        let read = |a: &Asset| -> Result<String, String> {
            Ok(match a.url.as_str() {
                "/assets/js/main.js" => {
                    r#"import { u } from "./util.js"; const l = () => import("./lazy.js");"#
                        .to_owned()
                }
                "/assets/css/app.css" => r#"@font-face{src:url("../fonts/a.woff2");}"#.to_owned(),
                _ => String::new(),
            })
        };
        let fl = analyze(&refs, &manifest(), &read).unwrap();
        assert_eq!(fl.js_files.len(), 3, "main, dep, util: {:?}", fl.js_files);
        assert_eq!(fl.js_gzip, 200 + 100 + 50 + fl.inline_js_gzip);
        assert!(fl.inline_js_gzip > 0);
        assert_eq!(fl.lazy, ["/assets/js/lazy.js"]);
        assert_eq!(fl.lazy_gzip, 500);
        assert_eq!(fl.css_gzip, 900 + fl.inline_css_gzip);
        assert_eq!(fl.font_files, ["/assets/fonts/a.woff2"]);
        assert_eq!(fl.font_bytes, 2000);
    }

    #[test]
    fn js_total_counts_every_script_the_worker_and_the_bootstrap() {
        let m = r#"{"boot":{"file":"boot.js"},"files":[
            {"url":"/assets/js/a.1.js","file":"js/a.1.js","raw":100,"gzip":60,"br":50},
            {"url":"/assets/js/lazy.2.js","file":"js/lazy.2.js","raw":90,"gzip":null,"br":null},
            {"url":"/assets/css/app.3.css","file":"css/app.3.css","raw":900,"gzip":300,"br":250}],
            "worker":{"url":"/sw.js","file":"sw.js","raw":400,"gzip":200,"br":180}}"#;
        let boot = "(function(){})();\n";
        let t = js_total(m, boot).unwrap();
        assert_eq!(t.files, 4, "two modules, the worker, the bootstrap");
        assert_eq!(t.gzip, 60 + 90 + 200 + gzip_len(boot));
        assert_eq!(t.br, 50 + 90 + 180 + gzip_len(boot));
        let none = js_total(r#"{"files":[],"worker":null}"#, "").unwrap();
        assert_eq!(none.files, 1);
    }

    #[test]
    fn unknown_url_fails_the_run() {
        let refs = scan_html(r#"<script type="module" src="/assets/js/ghost.js"></script>"#);
        let read = |_: &Asset| -> Result<String, String> { Ok(String::new()) };
        let err = analyze(&refs, &manifest(), &read).unwrap_err();
        assert!(err.contains("ghost.js") && err.contains("blind"), "{err}");
    }

    #[test]
    fn gates_use_the_worst_page() {
        let limits = Limits::parse(include_str!("../../tests/budgets.json")).unwrap();
        let small = FirstLoad {
            js_gzip: 10_000,
            css_gzip: 10_000,
            font_files: vec!["f".into()],
            font_bytes: 26_000,
            ..FirstLoad::default()
        };
        let big = FirstLoad {
            js_gzip: 60_001,
            ..FirstLoad::default()
        };
        let pages = vec![("/", small, 20_000, 15_000), ("/en/", big, 61_000, 15_000)];
        let total = JsTotal {
            files: 3,
            gzip: 50_001,
            br: 40_000,
        };
        let gates = build_gates(&limits, &pages, &total, 6_000_000);
        let by = |n: &str| gates.iter().find(|g| g.name.starts_with(n)).unwrap();
        assert!(!by("JS first").pass());
        assert!(!by("JS total").pass());
        assert!(by("CSS").pass());
        assert!(by("Font files").pass());
        assert!(!by("HTML").pass());
        assert!(by("Binary").pass());
    }
}
