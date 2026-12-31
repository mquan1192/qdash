//! `cargo xtask assets [--web DIR] [--out DIR]`: reads `web/`, writes
//! `dist/` (ARCHITECTURE-D0 § 3.2).
//!
//! - `css/*.css` are concatenated in `css/order.txt` order into
//!   `css/app.css` (one file name per line, `#` comments; every CSS file
//!   listed exactly once), then comments and indentation are dropped
//!   ([`strip_css`]): they were a third of the stylesheet's gzip bytes, and
//!   the stylesheet blocks the first paint (R2-01). Disk mode in `qplat-web`
//!   concatenates the same way and keeps them.
//! - Every script (`*.js`, `*.mjs`, the bootstrap and the worker template)
//!   loses its comments, indentation and blank lines before anything else
//!   reads it ([`strip_js`], R2-20b); line breaks between statements stay.
//!   Disk mode serves `web/` as written.
//! - `icons/sprite.svg` is built from the icons that `icons/sprite.txt`
//!   lists ([`crate::sprite`]): one request for every tile (R2-01);
//!   `icons/logos.svg` from `icons/logos.txt` (the brokers' wordmarks,
//!   asked for after load: R2-L4).
//! - Every other file keeps its folder and gets `<stem>.<hash>.<ext>`, the
//!   hash being the first 8 hex digits of the SHA-256 of its final bytes
//!   (a name is in every module that imports it, and hex does not compress).
//! - References are rewritten leaf-first, so a changed font changes the
//!   stylesheet's name too: `url("…")` in CSS, `from "…"`, `import "…"` and
//!   `import("…")` in JS. Only the one linted form is accepted (double
//!   quotes, a literal path); a relative path or `/assets/…` must name a file
//!   that exists, and an import cycle is an error.
//! - `static/` holds the fixed-name files (`favicon.ico`, …), copied under
//!   their own names; `js/boot.js` (the inline bootstrap) is copied as
//!   `boot.js`; `templates/`, hidden files, `*.md` and `*.txt` are skipped.
//! - Text files get `.br` (quality 11) and `.gz` (level 9, no time stamp)
//!   copies when they are smaller. Output is byte-reproducible.
//! - `sw.js` (the service worker, R2-PLAN § 2.6) is a template, written
//!   last as `sw.js` (served at `/sw.js`, never hashed): the release
//!   version and the precache list replace its two markers ([`worker`]).
//! - `manifest.json` lists every file (logical name, URL, file, hash, sizes
//!   raw / br / gzip), the bootstrap's SHA-256 and the worker (file,
//!   version, precache list, sizes); `crates/qdash/build.rs` reads it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::jsstrip::strip_js;

/// Kept in step with `qplat_web::assets::FIXED_NAMES` (the closed route list).
const FIXED_NAMES: [&str; 8] = [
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
const STYLESHEET: &str = "css/app.css";
const BOOT_SCRIPT: &str = "js/boot.js";
/// The service worker template, relative to `web/`.
const WORKER: &str = "sw.js";
/// Its markers: a JS string and a JS array of one string.
const WORKER_VERSION: &str = "\"__QD_VERSION__\"";
const WORKER_PRECACHE: &str = "[\"__QD_PRECACHE__\"]";
/// The module that lists the features (`when: "boot"` ones are first-load).
const REGISTRY: &str = "js/registry.js";
const MAIN_SCRIPT: &str = "js/main.js";
/// First-screen pictures the worker stores at install: the tile and logos
/// sprites and the header's QHome mark (`crates/qdash/src/views/icons.rs`).
const PRECACHE_ICONS: [&str; 3] = [
    crate::sprite::SPRITE,
    crate::sprite::LOGOS,
    "icons/qhome.svg",
];
const COMPRESSIBLE: [&str; 9] = [
    "css",
    "js",
    "mjs",
    "svg",
    "json",
    "webmanifest",
    "ico",
    "xml",
    "html",
];

pub fn run(args: &[String]) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("no workspace root")?
        .to_path_buf();
    let mut web = root.join("web");
    let mut out = root.join("dist");
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--web" => web = PathBuf::from(args.next().ok_or("--web needs a folder")?),
            "--out" => out = PathBuf::from(args.next().ok_or("--out needs a folder")?),
            other => return Err(format!("unexpected argument: {other}")),
        }
    }
    let summary = build(&web, &out)?;
    println!(
        "xtask assets: {} files in {}: {} bytes raw, {} br, {} gzip",
        summary.files,
        out.display(),
        summary.raw,
        summary.br,
        summary.gzip
    );
    Ok(())
}

/// Totals of one build (the best copy of each file counts for br / gzip).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub files: usize,
    pub raw: usize,
    pub br: usize,
    pub gzip: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Css,
    Js,
    Other,
}

struct Source {
    bytes: Vec<u8>,
    kind: Kind,
}

/// A reference found in a CSS or JS file: the byte range of the path
/// inside the quotes, and the logical name it points at.
struct Ref {
    start: usize,
    end: usize,
    target: String,
}

/// Builds `out` from `web`. `out` is replaced only when it is empty or an
/// earlier output (holds `manifest.json`).
pub fn build(web: &Path, out: &Path) -> Result<Summary, String> {
    let (mut sources, mut fixed, boot, template) = collect(web)?;
    stamp_manifest(&mut fixed)?;

    // Leaf-first: each file's references are final before its hash.
    let mut done: BTreeMap<String, (String, Vec<u8>)> = BTreeMap::new();
    let names: Vec<String> = sources.keys().cloned().collect();
    for name in &names {
        finish(name, &mut sources, &mut done, &mut Vec::new())?;
    }

    prepare_out(out)?;
    let mut entries = Vec::new();
    let mut summary = Summary::default();
    for (logical, (hashed, bytes)) in &done {
        let url = format!("/assets/{hashed}");
        entries.push(write_file(out, logical, &url, hashed, bytes, &mut summary)?);
    }
    for (name, bytes) in &fixed {
        let file = format!("static/{name}");
        entries.push(write_file(
            out,
            name,
            &format!("/{name}"),
            &file,
            bytes,
            &mut summary,
        )?);
    }
    entries.sort_by(|a, b| a["logical"].as_str().cmp(&b["logical"].as_str()));
    write(&out.join("boot.js"), boot.as_bytes())?;
    let worker_entry = match template {
        Some(template) => {
            let w = worker(&template, &sources, &done, &fixed)?;
            let mut entry = write_file(
                out,
                WORKER,
                "/sw.js",
                WORKER,
                w.script.as_bytes(),
                &mut summary,
            )?;
            entry["version"] = json!(w.version);
            entry["precache"] = json!(w.precache);
            entry
        }
        None => Value::Null,
    };
    let manifest = json!({
        "version": 1,
        "boot": {
            "file": "boot.js",
            "sha256": hex(&Sha256::digest(boot.as_bytes())),
            "raw": boot.len(),
        },
        "files": entries,
        "worker": worker_entry,
    });
    let mut text = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    text.push('\n');
    write(&out.join("manifest.json"), text.as_bytes())?;
    Ok(summary)
}

/// Puts `?v=<first 8 hex digits of the file's SHA-256>` after every fixed
/// name that `manifest.webmanifest` names, so a changed icon has a new
/// address and no browser keeps the old picture. The server ignores the
/// query. The page does the same (`Assets::versioned`).
fn stamp_manifest(fixed: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    const NAME: &str = "manifest.webmanifest";
    let Some(bytes) = fixed.get(NAME) else {
        return Ok(());
    };
    let mut text = String::from_utf8(bytes.clone()).map_err(|_| format!("{NAME}: not UTF-8"))?;
    for (name, bytes) in fixed.iter().filter(|(name, _)| *name != NAME) {
        let v = hex(&Sha256::digest(bytes));
        text = text.replace(
            &format!("\"/{name}\""),
            &format!("\"/{name}?v={}\"", &v[..8]),
        );
    }
    fixed.insert(NAME.to_owned(), text.into_bytes());
    Ok(())
}

type Collected = (
    BTreeMap<String, Source>,
    BTreeMap<String, Vec<u8>>,
    String,
    Option<String>,
);

/// Sorts `web/` into hashed sources, fixed-name files, the bootstrap and
/// the worker template.
fn collect(web: &Path) -> Result<Collected, String> {
    if !web.is_dir() {
        return Err(format!("{}: not a folder", web.display()));
    }
    let mut files = Vec::new();
    walk(web, "", &mut files)?;
    let mut sources = BTreeMap::new();
    let mut fixed = BTreeMap::new();
    let mut css_files = Vec::new();
    let mut boot = None;
    let mut template = None;
    for rel in files {
        let read = || std::fs::read(web.join(&rel)).map_err(|e| format!("{rel}: {e}"));
        let ext = rel.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
        if rel.starts_with("templates/") || matches!(ext, "md" | "txt") {
            continue;
        }
        if let Some(name) = rel.strip_prefix("static/") {
            if !FIXED_NAMES.contains(&name) {
                return Err(format!(
                    "{rel}: static/ holds only {} (closed route list)",
                    FIXED_NAMES.join(", ")
                ));
            }
            fixed.insert(name.to_owned(), read()?);
        } else if rel == BOOT_SCRIPT {
            boot = Some(script(&rel, read()?)?);
        } else if rel == WORKER {
            template = Some(script(&rel, read()?)?);
        } else if rel.starts_with("css/") && ext == "css" {
            if rel == STYLESHEET || rel["css/".len()..].contains('/') {
                return Err(format!(
                    "{rel}: CSS files live directly in css/ and none is called app.css"
                ));
            }
            css_files.push(rel);
        } else {
            let (bytes, kind) = if matches!(ext, "js" | "mjs") {
                (script(&rel, read()?)?.into_bytes(), Kind::Js)
            } else {
                (read()?, Kind::Other)
            };
            sources.insert(rel.clone(), Source { bytes, kind });
        }
    }
    let boot = boot.ok_or_else(|| format!("{BOOT_SCRIPT}: missing"))?;
    if let Some(css) = stylesheet(web, &css_files)? {
        sources.insert(
            STYLESHEET.to_owned(),
            Source {
                bytes: css,
                kind: Kind::Css,
            },
        );
    }
    for (sprite, svg) in crate::sprite::build_all(web)? {
        sources.insert(
            sprite.to_owned(),
            Source {
                bytes: svg,
                kind: Kind::Other,
            },
        );
    }
    Ok((sources, fixed, boot, template))
}

/// A script's text without comments and indentation ([`strip_js`]).
fn script(rel: &str, bytes: Vec<u8>) -> Result<String, String> {
    let text = String::from_utf8(bytes).map_err(|_| format!("{rel}: not UTF-8"))?;
    strip_js(rel, &text)
}

/// The filled service worker.
struct Worker {
    script: String,
    version: String,
    precache: Vec<String>,
}

/// Fills the worker template. Precache list (URLs, sorted): the
/// stylesheet and the fonts it names, `main.js` and the features the
/// registry starts at `boot` with their static imports (the page's
/// `modulepreload` set), and [`PRECACHE_ICONS`]; lazy modules are stored by
/// the worker on first use. Version: the first 16 hex digits of the SHA-256
/// of the template and of every output file's name and hash, so any change
/// in a release gives a new worker (and new caches).
fn worker(
    template: &str,
    sources: &BTreeMap<String, Source>,
    done: &BTreeMap<String, (String, Vec<u8>)>,
    fixed: &BTreeMap<String, Vec<u8>>,
) -> Result<Worker, String> {
    for marker in [WORKER_VERSION, WORKER_PRECACHE] {
        if template.matches(marker).count() != 1 {
            return Err(format!("{WORKER}: needs {marker} exactly once"));
        }
    }
    let mut logical: Vec<String> = Vec::new();
    if let Some(css) = sources.get(STYLESHEET) {
        logical.push(STYLESHEET.to_owned());
        for r in css_refs(STYLESHEET, &css.bytes)? {
            if r.target.starts_with("fonts/") {
                logical.push(r.target);
            }
        }
    }
    let mut roots = vec![MAIN_SCRIPT.to_owned()];
    if let Some(registry) = sources.get(REGISTRY) {
        let text =
            std::str::from_utf8(&registry.bytes).map_err(|_| format!("{REGISTRY}: not UTF-8"))?;
        let refs = js_refs(REGISTRY, &registry.bytes)?;
        // One entry per line (the registry's own rule, `cargo xtask lint`).
        let mut end = 0;
        for line in text.split_inclusive('\n') {
            let start = end;
            end += line.len();
            if line.contains("when:\"boot\"") && !line.contains("stub:true") {
                roots.extend(
                    refs.iter()
                        .filter(|r| r.start >= start && r.end <= end)
                        .map(|r| r.target.clone()),
                );
            }
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    while let Some(name) = roots.pop() {
        let Some(source) = sources.get(&name) else {
            continue;
        };
        if !seen.insert(name.clone()) {
            continue;
        }
        for r in js_refs(&name, &source.bytes)? {
            let before = source.bytes[..r.start - 1].trim_ascii_end();
            if !before.ends_with(b"import(") {
                roots.push(r.target);
            }
        }
    }
    logical.extend(seen);
    logical.extend(PRECACHE_ICONS.iter().map(|s| (*s).to_owned()));
    let mut precache: Vec<String> = logical
        .iter()
        .filter_map(|name| {
            done.get(name)
                .map(|(hashed, _)| format!("/assets/{hashed}"))
        })
        .collect();
    precache.sort();
    precache.dedup();

    let mut h = Sha256::new();
    h.update(template.as_bytes());
    for (name, (hashed, _)) in done {
        h.update(name.as_bytes());
        h.update([0]);
        h.update(hashed.as_bytes());
        h.update([0]);
    }
    for (name, bytes) in fixed {
        h.update(name.as_bytes());
        h.update([0]);
        h.update(Sha256::digest(bytes));
    }
    let version = hex(&h.finalize())[..16].to_owned();
    let list = serde_json::to_string(&precache).map_err(|e| e.to_string())?;
    let script = template
        .replacen(WORKER_VERSION, &format!("\"{version}\""), 1)
        .replacen(WORKER_PRECACHE, &list, 1);
    Ok(Worker {
        script,
        version,
        precache,
    })
}

/// Every file under `dir` as a `/`-separated path, hidden entries skipped.
fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) -> Result<(), String> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| format!("{}: file name is not UTF-8", entry.path().display()))?;
        if name.starts_with('.') {
            continue;
        }
        let rel = format!("{prefix}{name}");
        let kind = entry.file_type().map_err(|e| format!("{rel}: {e}"))?;
        if kind.is_dir() {
            walk(&entry.path(), &format!("{rel}/"), out)?;
        } else {
            out.push(rel);
        }
    }
    Ok(())
}

/// `css/app.css` from `css/order.txt`; `None` when there is no CSS at all.
fn stylesheet(web: &Path, css_files: &[String]) -> Result<Option<Vec<u8>>, String> {
    let order_path = web.join("css/order.txt");
    if !order_path.exists() {
        return if css_files.is_empty() {
            Ok(None)
        } else {
            Err("css/order.txt: missing, but css/ holds CSS files".to_owned())
        };
    }
    let order = std::fs::read_to_string(&order_path).map_err(|e| format!("css/order.txt: {e}"))?;
    let mut listed = Vec::new();
    let mut out = Vec::new();
    for (n, line) in order.lines().enumerate() {
        let name = line.trim();
        if name.is_empty() || name.starts_with('#') {
            continue;
        }
        let rel = format!("css/{name}");
        if name.contains('/') || !css_files.contains(&rel) {
            return Err(format!(
                "css/order.txt:{}: {name}: not a CSS file in css/",
                n + 1
            ));
        }
        if listed.contains(&rel) {
            return Err(format!("css/order.txt:{}: {name}: listed twice", n + 1));
        }
        let mut part = std::fs::read(web.join(&rel)).map_err(|e| format!("{rel}: {e}"))?;
        // Checked per file so that errors name the file and line; the
        // concatenation resolves the same (same folder).
        css_refs(&rel, &part)?;
        if part.last().is_some_and(|b| *b != b'\n') {
            part.push(b'\n');
        }
        out.extend_from_slice(&part);
        listed.push(rel);
    }
    if let Some(missing) = css_files.iter().find(|f| !listed.contains(f)) {
        return Err(format!("{missing}: not listed in css/order.txt"));
    }
    let text = String::from_utf8(out).map_err(|_| "css/app.css: not UTF-8".to_owned())?;
    Ok(Some(strip_css(&text)?.into_bytes()))
}

/// The stylesheet without its comments and with every run of white space
/// cut to one character (a newline if the run held one, else a space), so
/// indentation and blank lines go. Strings are copied as they are. Nothing
/// else changes: no token is joined or split (a comment is only ever written
/// between declarations or rules), so the rules mean what they meant.
pub(crate) fn strip_css(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len() / 2);
    // White space seen since the last token: None, Some(false) a space,
    // Some(true) a newline. Written before the next token, never at the start.
    let mut space: Option<bool> = None;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == '/' && text[i..].starts_with("/*") {
            let end = text[i + 2..]
                .find("*/")
                .ok_or_else(|| format!("css/app.css:{}: comment not closed", line(text, i)))?;
            let stop = i + 2 + end + 2;
            while chars.peek().is_some_and(|(j, _)| *j < stop) {
                chars.next();
            }
            continue;
        }
        if c.is_whitespace() {
            space = Some(space == Some(true) || c == '\n');
            continue;
        }
        if let Some(newline) = space.take()
            && !out.is_empty()
        {
            out.push(if newline { '\n' } else { ' ' });
        }
        out.push(c);
        if c == '"' || c == '\'' {
            let mut closed = false;
            while let Some((_, d)) = chars.next() {
                out.push(d);
                if d == '\\' {
                    if let Some((_, e)) = chars.next() {
                        out.push(e);
                    }
                } else if d == c {
                    closed = true;
                    break;
                } else if d == '\n' {
                    break;
                }
            }
            if !closed {
                return Err(format!("css/app.css:{}: string not closed", line(text, i)));
            }
        }
    }
    out.push('\n');
    Ok(out)
}

/// Gives `name` its final bytes and hashed name, after its references.
fn finish(
    name: &str,
    sources: &mut BTreeMap<String, Source>,
    done: &mut BTreeMap<String, (String, Vec<u8>)>,
    stack: &mut Vec<String>,
) -> Result<(), String> {
    if done.contains_key(name) {
        return Ok(());
    }
    if let Some(at) = stack.iter().position(|s| s == name) {
        let mut cycle = stack[at..].to_vec();
        cycle.push(name.to_owned());
        return Err(format!("reference cycle: {}", cycle.join(" → ")));
    }
    let source = sources
        .get(name)
        .ok_or_else(|| format!("{name}: no such file"))?;
    let refs = match source.kind {
        Kind::Css => css_refs(name, &source.bytes)?,
        Kind::Js => js_refs(name, &source.bytes)?,
        Kind::Other => Vec::new(),
    };
    stack.push(name.to_owned());
    for r in &refs {
        if !sources.contains_key(&r.target) {
            return Err(format!(
                "{name}: references {}, which does not exist",
                r.target
            ));
        }
        finish(&r.target, sources, done, stack)?;
    }
    stack.pop();

    let source = &sources[name];
    let mut bytes = Vec::with_capacity(source.bytes.len());
    let mut at = 0;
    for r in &refs {
        let spec = std::str::from_utf8(&source.bytes[r.start..r.end]).unwrap_or_default();
        let (path, suffix) = split_suffix(spec);
        let hashed = &done[&r.target].0;
        let base = hashed.rsplit('/').next().unwrap_or(hashed);
        let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
        bytes.extend_from_slice(&source.bytes[at..r.start]);
        if dir.is_empty() {
            bytes.extend_from_slice(base.as_bytes());
        } else {
            bytes.extend_from_slice(format!("{dir}/{base}").as_bytes());
        }
        bytes.extend_from_slice(suffix.as_bytes());
        at = r.end;
    }
    bytes.extend_from_slice(&source.bytes[at..]);

    let hash = hex(&Sha256::digest(&bytes[..]))[..8].to_owned();
    let (dir, file) = match name.rsplit_once('/') {
        Some((d, f)) => (format!("{d}/"), f),
        None => (String::new(), name),
    };
    let hashed = match file.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => format!("{dir}{stem}.{hash}.{ext}"),
        _ => format!("{dir}{file}.{hash}"),
    };
    done.insert(name.to_owned(), (hashed, bytes));
    Ok(())
}

/// `url("…")` references. Data URIs, fragments and absolute URLs with a
/// scheme are left alone; `/favicon.ico`-style fixed names too.
fn css_refs(name: &str, bytes: &[u8]) -> Result<Vec<Ref>, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| format!("{name}: not UTF-8"))?;
    let mut refs = Vec::new();
    for (pos, _) in text.match_indices("url(") {
        if pos > 0 && is_ident(text.as_bytes()[pos - 1]) {
            continue;
        }
        let start = pos + "url(".len();
        let Some(end) = quoted(text, start) else {
            return Err(format!(
                "{name}:{}: write url(\"…\") with double quotes",
                line(text, pos)
            ));
        };
        if !text[end + 1..].starts_with(')') {
            return Err(format!("{name}:{}: url(\"…\") must close", line(text, pos)));
        }
        if let Some(target) = resolve(name, text, start + 1, end)? {
            refs.push(Ref {
                start: start + 1,
                end,
                target,
            });
        }
    }
    Ok(refs)
}

/// `from "…"`, `import "…"` and `import("…")` references whose path is
/// relative or under `/assets/`; other strings are not module paths.
fn js_refs(name: &str, bytes: &[u8]) -> Result<Vec<Ref>, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| format!("{name}: not UTF-8"))?;
    let b = text.as_bytes();
    let mut refs = Vec::new();
    let mut found: Vec<(usize, usize)> = Vec::new();
    for keyword in ["from", "import"] {
        for (pos, _) in text.match_indices(keyword) {
            let after = pos + keyword.len();
            if (pos > 0 && (is_ident(b[pos - 1]) || b[pos - 1] == b'.'))
                || b.get(after).is_some_and(|c| is_ident(*c))
            {
                continue;
            }
            let mut i = after;
            while b.get(i) == Some(&b' ') {
                i += 1;
            }
            let dynamic = keyword == "import" && b.get(i) == Some(&b'(');
            if dynamic {
                i += 1;
                if b.get(i) != Some(&b'"') {
                    return Err(format!(
                        "{name}:{}: import(…) needs a literal path in double quotes",
                        line(text, pos)
                    ));
                }
            }
            match b.get(i) {
                Some(b'"') => {}
                Some(b'\'' | b'`') if looks_like_path(&text[i + 1..]) => {
                    return Err(format!(
                        "{name}:{}: write module paths in double quotes",
                        line(text, pos)
                    ));
                }
                _ => continue,
            }
            let Some(end) = quoted(text, i) else { continue };
            if !looks_like_path(&text[i + 1..end]) {
                continue;
            }
            found.push((i + 1, end));
        }
    }
    found.sort_unstable();
    found.dedup();
    for (start, end) in found {
        if let Some(target) = resolve(name, text, start, end)? {
            refs.push(Ref { start, end, target });
        }
    }
    Ok(refs)
}

fn looks_like_path(s: &str) -> bool {
    s.starts_with("./") || s.starts_with("../") || s.starts_with("/assets/")
}

/// With `text[open] == '"'`, the index of the closing quote on that line.
fn quoted(text: &str, open: usize) -> Option<usize> {
    if text.as_bytes().get(open) != Some(&b'"') {
        return None;
    }
    let rest = &text[open + 1..];
    let close = rest.find(['"', '\n'])?;
    (rest.as_bytes()[close] == b'"').then_some(open + 1 + close)
}

/// The logical name `text[start..end]` points at, seen from file `name`;
/// `None` for what is not a local asset path.
fn resolve(name: &str, text: &str, start: usize, end: usize) -> Result<Option<String>, String> {
    let spec = &text[start..end];
    let (path, _) = split_suffix(spec);
    let err = |why: &str| Err(format!("{name}:{}: {spec}: {why}", line(text, start)));
    if path.is_empty() || path.starts_with('#') || path.starts_with("//") || path.contains(':') {
        return Ok(None);
    }
    if let Some(rest) = path.strip_prefix("/assets/") {
        return Ok(Some(rest.to_owned()));
    }
    if let Some(fixed) = path.strip_prefix('/') {
        return if FIXED_NAMES.contains(&fixed) {
            Ok(None)
        } else {
            err("absolute paths must start with /assets/")
        };
    }
    let mut parts: Vec<&str> = name.split('/').collect();
    parts.pop();
    for segment in path.split('/') {
        match segment {
            "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return err("leaves web/");
                }
            }
            "" => return err("empty path segment"),
            s => parts.push(s),
        }
    }
    Ok(Some(parts.join("/")))
}

/// `a.woff2?v=1#x` → (`a.woff2`, `?v=1#x`).
fn split_suffix(spec: &str) -> (&str, &str) {
    spec.split_at(spec.find(['?', '#']).unwrap_or(spec.len()))
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

fn line(text: &str, pos: usize) -> usize {
    text[..pos].bytes().filter(|b| *b == b'\n').count() + 1
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Replaces `out` only when it is safe to: missing, empty, or an earlier
/// output of this command.
fn prepare_out(out: &Path) -> Result<(), String> {
    if out.exists() {
        let empty = std::fs::read_dir(out)
            .map_err(|e| format!("{}: {e}", out.display()))?
            .next()
            .is_none();
        if !empty && !out.join("manifest.json").is_file() {
            return Err(format!(
                "{}: not empty and not an earlier output (no manifest.json); refusing to replace it",
                out.display()
            ));
        }
        std::fs::remove_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes one file and its smaller compressed copies; returns its manifest
/// entry.
fn write_file(
    out: &Path,
    logical: &str,
    url: &str,
    file: &str,
    bytes: &[u8],
    summary: &mut Summary,
) -> Result<Value, String> {
    let path = out.join(file);
    write(&path, bytes)?;
    let ext = file.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    let (mut br, mut gzip) = (None, None);
    if COMPRESSIBLE.contains(&ext) {
        let b = brotli(bytes)?;
        if b.len() < bytes.len() {
            write(&PathBuf::from(format!("{}.br", path.display())), &b)?;
            br = Some(b.len());
        }
        let g = gzip_best(bytes)?;
        if g.len() < bytes.len() {
            write(&PathBuf::from(format!("{}.gz", path.display())), &g)?;
            gzip = Some(g.len());
        }
    }
    summary.files += 1;
    summary.raw += bytes.len();
    summary.br += br.unwrap_or(bytes.len());
    summary.gzip += gzip.unwrap_or(bytes.len());
    Ok(json!({
        "logical": logical,
        "url": url,
        "file": file,
        "hash": hex(&Sha256::digest(bytes))[..16],
        "raw": bytes.len(),
        "br": br,
        "gzip": gzip,
    }))
}

fn brotli(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let params = brotli::enc::BrotliEncoderParams {
        quality: 11,
        lgwin: 22,
        ..Default::default()
    };
    let mut out = Vec::new();
    brotli::BrotliCompress(&mut &bytes[..], &mut out, &params).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Gzip at level 9 with a zero time stamp, so the output is reproducible.
fn gzip_best(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut w = flate2::GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), flate2::Compression::best());
    w.write_all(bytes).map_err(|e| e.to_string())?;
    w.finish().map_err(|e| e.to_string())
}

/// Logical name → URL, from a written manifest (used by the tests).
#[cfg(test)]
fn urls(out: &Path) -> std::collections::HashMap<String, String> {
    let text = std::fs::read_to_string(out.join("manifest.json")).unwrap();
    let manifest: Value = serde_json::from_str(&text).unwrap();
    manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["logical"].as_str().unwrap().to_owned(),
                f["url"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    /// A throw-away folder holding `web/` and `dist/`, removed on drop.
    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let root = std::env::temp_dir()
                .join(format!("qdash-xtask-assets-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            for (path, data) in files {
                write(&root.join("web").join(path), data.as_bytes()).unwrap();
            }
            Self(root)
        }
        fn web(&self) -> PathBuf {
            self.0.join("web")
        }
        fn out(&self) -> PathBuf {
            self.0.join("dist")
        }
        fn build(&self) -> Result<Summary, String> {
            build(&self.web(), &self.out())
        }
        fn read(&self, url: &str) -> String {
            let file = url.strip_prefix("/assets/").unwrap();
            std::fs::read_to_string(self.out().join(file)).unwrap()
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const BOOT: &str = "try{document.documentElement.dataset.theme=\"light\"}catch(e){}\n";

    fn site() -> Vec<(&'static str, &'static str)> {
        vec![
            ("js/boot.js", BOOT),
            ("css/order.txt", "# order\ntokens.css\nbase.css\n"),
            (
                "css/tokens.css",
                ":root{--bg:#fff}\n@font-face{src:url(\"../fonts/f.woff2#x\") format(\"woff2\")}",
            ),
            (
                "css/base.css",
                "body{background:url(\"/assets/icons/sun.svg\") no-repeat}\n\
                 .a{background:url(\"data:image/svg+xml,%3Csvg%3E\")}\n\
                 .b{background:url(\"/favicon.ico\")}\n",
            ),
            ("fonts/f.woff2", "wOF2"),
            ("fonts/OFL.txt", "licence"),
            ("fonts/README.md", "notes"),
            (
                "icons/sun.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
            ),
            (
                "js/main.js",
                "import { list } from \"./registry.js\";\nimport \"./core/dom.js\";\nconst s = \"from \\\"x\\\"\";\n",
            ),
            (
                "js/registry.js",
                "export const list = [\n  { id: \"theme\", when: \"boot\", load: () => import(\"./features/theme.js\") },\n];\n",
            ),
            ("js/core/dom.js", "export const dom = 1;\n"),
            (
                "js/features/theme.js",
                "import { dom } from \"../core/dom.js\";\nexport function init() { return dom; }\n",
            ),
            ("static/favicon.ico", "ico"),
            (
                "static/manifest.webmanifest",
                "{\"name\":\"QHome\",\"icons\":[]}",
            ),
            (
                "templates/base.html",
                "<html>{{ assets.url(\"css/app.css\") }}",
            ),
            (".hidden", "x"),
        ]
    }

    fn is_hashed(url: &str, dir_stem: &str, ext: &str) -> bool {
        let Some(rest) = url.strip_prefix(&format!("/assets/{dir_stem}.")) else {
            return false;
        };
        let Some(hash) = rest.strip_suffix(&format!(".{ext}")) else {
            return false;
        };
        hash.len() == 8 && hash.bytes().all(|b| b.is_ascii_hexdigit())
    }

    #[test]
    fn the_manifest_names_each_icon_with_its_content_hash() {
        let mut fixed = BTreeMap::from([
            ("favicon.ico".to_owned(), b"ico".to_vec()),
            (
                "manifest.webmanifest".to_owned(),
                b"{\"src\": \"/favicon.ico\"}".to_vec(),
            ),
        ]);
        stamp_manifest(&mut fixed).unwrap();
        let v = hex(&Sha256::digest(b"ico"));
        assert_eq!(
            fixed["manifest.webmanifest"],
            format!("{{\"src\": \"/favicon.ico?v={}\"}}", &v[..8]).into_bytes()
        );
    }

    #[test]
    fn names_carry_the_content_hash_and_references_are_rewritten() {
        let t = Temp::new("names", &site());
        let summary = t.build().unwrap();
        let urls = urls(&t.out());
        let mut keys: Vec<_> = urls.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "css/app.css",
                "favicon.ico",
                "fonts/f.woff2",
                "icons/sun.svg",
                "js/core/dom.js",
                "js/features/theme.js",
                "js/main.js",
                "js/registry.js",
                "manifest.webmanifest",
            ]
        );
        assert_eq!(summary.files, 9);
        assert!(is_hashed(&urls["css/app.css"], "css/app", "css"));
        assert!(is_hashed(&urls["fonts/f.woff2"], "fonts/f", "woff2"));
        assert!(is_hashed(&urls["js/main.js"], "js/main", "js"));
        assert_eq!(urls["favicon.ico"], "/favicon.ico");

        let base = |u: &str| u.rsplit('/').next().unwrap().to_owned();
        let css = t.read(&urls["css/app.css"]);
        assert!(css.starts_with(":root{--bg:#fff}\n@font-face"), "{css}");
        assert!(css.contains(&format!(
            "url(\"../fonts/{}#x\")",
            base(&urls["fonts/f.woff2"])
        )));
        assert!(css.contains(&format!("url(\"{}\")", urls["icons/sun.svg"])));
        assert!(css.contains("url(\"data:image/svg+xml,%3Csvg%3E\")"));
        assert!(css.contains("url(\"/favicon.ico\")"));

        let main = t.read(&urls["js/main.js"]);
        assert!(main.contains(&format!("from \"./{}\"", base(&urls["js/registry.js"]))));
        assert!(main.contains(&format!(
            "import \"./core/{}\"",
            base(&urls["js/core/dom.js"])
        )));
        assert!(main.contains("const s=\"from \\\"x\\\"\";"));
        let registry = t.read(&urls["js/registry.js"]);
        assert!(registry.contains(&format!(
            "import(\"./features/{}\")",
            base(&urls["js/features/theme.js"])
        )));
        let theme = t.read(&urls["js/features/theme.js"]);
        assert!(theme.contains(&format!(
            "from \"../core/{}\"",
            base(&urls["js/core/dom.js"])
        )));

        // Each name's hash is the hash of the bytes served under it.
        for (logical, url) in &urls {
            if let Some(file) = url.strip_prefix("/assets/") {
                let bytes = std::fs::read(t.out().join(file)).unwrap();
                let hash = &hex(&Sha256::digest(&bytes))[..8];
                assert!(url.contains(&format!(".{hash}")), "{logical} {url}");
            }
        }
        assert_eq!(
            std::fs::read_to_string(t.out().join("boot.js")).unwrap(),
            BOOT
        );
        assert!(!t.out().join("templates").exists());
    }

    #[test]
    fn compressed_copies_decode_to_the_file_and_manifest_has_sizes() {
        let t = Temp::new("compress", &site());
        t.build().unwrap();
        let text = std::fs::read_to_string(t.out().join("manifest.json")).unwrap();
        let manifest: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            manifest["boot"]["sha256"],
            hex(&Sha256::digest(BOOT.as_bytes()))
        );
        let css = "x{color:red}\n".repeat(200);
        let t2 = Temp::new(
            "compress-big",
            &[
                ("js/boot.js", BOOT),
                ("css/order.txt", "a.css\n"),
                ("css/a.css", &css),
                ("fonts/f.woff2", "wOF2"),
            ],
        );
        t2.build().unwrap();
        let text = std::fs::read_to_string(t2.out().join("manifest.json")).unwrap();
        let manifest: Value = serde_json::from_str(&text).unwrap();
        let files = manifest["files"].as_array().unwrap();
        let app = files
            .iter()
            .find(|f| f["logical"] == "css/app.css")
            .unwrap();
        let path = t2.out().join(app["file"].as_str().unwrap());
        let raw = std::fs::read(&path).unwrap();
        assert_eq!(app["raw"], raw.len());

        let br = std::fs::read(format!("{}.br", path.display())).unwrap();
        assert_eq!(app["br"], br.len());
        let mut decoded = Vec::new();
        brotli::Decompressor::new(&br[..], 4096)
            .read_to_end(&mut decoded)
            .unwrap();
        assert_eq!(decoded, raw);

        let gz = std::fs::read(format!("{}.gz", path.display())).unwrap();
        assert_eq!(app["gzip"], gz.len());
        let mut decoded = Vec::new();
        flate2::read::GzDecoder::new(&gz[..])
            .read_to_end(&mut decoded)
            .unwrap();
        assert_eq!(decoded, raw);

        // A font is never compressed again.
        let font = files
            .iter()
            .find(|f| f["logical"] == "fonts/f.woff2")
            .unwrap();
        assert!(font["br"].is_null() && font["gzip"].is_null());
    }

    #[test]
    fn output_is_reproducible_and_a_leaf_change_renames_its_parents() {
        let t = Temp::new("repro", &site());
        t.build().unwrap();
        let first = std::fs::read(t.out().join("manifest.json")).unwrap();
        t.build().unwrap();
        assert_eq!(std::fs::read(t.out().join("manifest.json")).unwrap(), first);
        let before = urls(&t.out());

        write(&t.web().join("js/core/dom.js"), b"export const dom = 2;\n").unwrap();
        t.build().unwrap();
        let after = urls(&t.out());
        for changed in [
            "js/core/dom.js",
            "js/features/theme.js",
            "js/registry.js",
            "js/main.js",
        ] {
            assert_ne!(before[changed], after[changed], "{changed}");
        }
        for same in ["css/app.css", "fonts/f.woff2", "icons/sun.svg"] {
            assert_eq!(before[same], after[same], "{same}");
        }
    }

    #[test]
    fn mistakes_are_reported() {
        type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);
        let cases: &[Case] = &[
            ("no-boot", &[("js/main.js", "")], "js/boot.js: missing"),
            (
                "cycle",
                &[
                    ("js/boot.js", BOOT),
                    ("js/a.js", "import \"./b.js\";\n"),
                    ("js/b.js", "import \"./a.js\";\n"),
                ],
                "reference cycle: js/a.js → js/b.js → js/a.js",
            ),
            (
                "missing",
                &[("js/boot.js", BOOT), ("js/a.js", "import \"./nope.js\";\n")],
                "js/a.js: references js/nope.js, which does not exist",
            ),
            (
                "single-quotes",
                &[
                    ("js/boot.js", BOOT),
                    ("js/a.js", "import x from './b.js';\n"),
                ],
                "js/a.js:1: write module paths in double quotes",
            ),
            (
                "dynamic",
                &[
                    ("js/boot.js", BOOT),
                    ("js/a.js", "const m = import(name);\n"),
                ],
                "js/a.js:1: import(…) needs a literal path",
            ),
            (
                "css-quotes",
                &[
                    ("js/boot.js", BOOT),
                    ("css/order.txt", "a.css\n"),
                    ("css/a.css", "a{b:url(x.svg)}"),
                ],
                "css/a.css:1: write url(\"…\") with double quotes",
            ),
            (
                "unlisted",
                &[
                    ("js/boot.js", BOOT),
                    ("css/order.txt", "a.css\n"),
                    ("css/a.css", ""),
                    ("css/b.css", ""),
                ],
                "css/b.css: not listed in css/order.txt",
            ),
            (
                "outside",
                &[
                    ("js/boot.js", BOOT),
                    ("css/order.txt", "a.css\n"),
                    ("css/a.css", "a{b:url(\"../../x.svg\")}"),
                ],
                "leaves web/",
            ),
            (
                "static",
                &[("js/boot.js", BOOT), ("static/robots.txt.gz", "")],
                "static/ holds only",
            ),
        ];
        for (name, files, expected) in cases {
            let t = Temp::new(name, files);
            let err = t.build().unwrap_err();
            assert!(err.contains(expected), "{name}: {err}");
        }
    }

    /// R2-06: the worker template gets the version and the first-load set.
    #[test]
    fn worker_gets_version_and_first_load_precache() {
        let template =
            "const VERSION = \"__QD_VERSION__\";\nconst PRECACHE = [\"__QD_PRECACHE__\"];\n";
        let mut files = site();
        files.retain(|(name, _)| *name != "js/registry.js");
        files.extend([
            ("sw.js", template),
            (
                "js/registry.js",
                "export const list = [\n  { id: \"theme\", when: \"boot\", load: () => import(\"./features/theme.js\") },\n  { id: \"late\", when: \"idle\", load: () => import(\"./features/late.js\") },\n  { id: \"stub\", when: \"boot\", stub: true, load: () => import(\"./features/stub.js\") },\n];\n",
            ),
            ("js/features/late.js", "export function init() {}\n"),
            ("js/features/stub.js", "export function init() {}\n"),
        ]);
        let t = Temp::new("worker", &files);
        t.build().unwrap();
        let u = urls(&t.out());
        assert!(
            !u.contains_key("sw.js") || u["sw.js"] == "/sw.js",
            "never hashed"
        );
        let text = std::fs::read_to_string(t.out().join("manifest.json")).unwrap();
        let manifest: Value = serde_json::from_str(&text).unwrap();
        let worker = &manifest["worker"];
        assert_eq!(worker["file"], "sw.js");
        assert_eq!(worker["url"], "/sw.js");
        let version = worker["version"].as_str().unwrap();
        assert_eq!(version.len(), 16);
        let precache: Vec<&str> = worker["precache"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let mut want: Vec<&str> = [
            "css/app.css",
            "fonts/f.woff2",
            "js/main.js",
            "js/registry.js",
            "js/core/dom.js",
            "js/features/theme.js",
        ]
        .iter()
        .map(|n| u[*n].as_str())
        .collect();
        want.sort_unstable();
        assert_eq!(
            precache, want,
            "lazy, stub and non-font CSS pictures stay out"
        );
        let script = std::fs::read_to_string(t.out().join("sw.js")).unwrap();
        assert!(script.starts_with(&format!("const VERSION=\"{version}\";\nconst PRECACHE=[\"")));
        assert!(!script.contains("__QD_"));
        assert!(t.out().join("sw.js.gz").is_file());

        // Same input, same worker; any asset change, a new version.
        t.build().unwrap();
        assert_eq!(
            std::fs::read_to_string(t.out().join("sw.js")).unwrap(),
            script
        );
        write(
            &t.web().join("js/features/late.js"),
            b"export function init() { return 1; }\n",
        )
        .unwrap();
        t.build().unwrap();
        let again = std::fs::read_to_string(t.out().join("sw.js")).unwrap();
        assert_ne!(again, script, "a lazy module's change gives a new version");

        // A template without its markers is refused.
        write(&t.web().join("sw.js"), b"const VERSION = 1;\n").unwrap();
        assert!(t.build().unwrap_err().contains("__QD_VERSION__"));
    }

    #[test]
    fn refuses_to_replace_a_folder_it_did_not_write() {
        let t = Temp::new("guard", &site());
        write(&t.out().join("keep.txt"), b"precious").unwrap();
        let err = t.build().unwrap_err();
        assert!(err.contains("refusing to replace"), "{err}");
        assert!(t.out().join("keep.txt").exists());
    }

    #[test]
    fn stylesheet_loses_comments_and_indentation_but_not_strings() {
        let css = "/* head */\n:root {\n  --a: 1px;  /* note */\n}\n\n\n.b::before {\n  content: \"/* kept */  x\";\n  font-family: 'A  B', sans-serif;\n}\n.c .d{margin:0 auto}\n";
        assert_eq!(
            strip_css(css).unwrap(),
            ":root {\n--a: 1px;\n}\n.b::before {\ncontent: \"/* kept */  x\";\nfont-family: 'A  B', sans-serif;\n}\n.c .d{margin:0 auto}\n"
        );
        assert!(
            strip_css("a{}/* open")
                .unwrap_err()
                .contains("comment not closed")
        );
        assert!(
            strip_css("a{content:\"x}")
                .unwrap_err()
                .contains("string not closed")
        );
        // Escaped quotes stay inside the string.
        assert_eq!(
            strip_css("a{content:\"\\\"/*\"}").unwrap(),
            "a{content:\"\\\"/*\"}\n"
        );
    }
}
