//! `icons/sprite.svg`: the icons listed in `web/icons/sprite.txt` in one
//! file, so that the front door's tiles cost one request instead of one
//! each (R2-01: first-load requests ≤ 30).
//!
//! Each icon gets a 100 × 100 cell, one under the other: a nested `<svg>`
//! with the icon's own `viewBox` (and its other root attributes but size,
//! `id`, `role` and `aria-*`), and a `<view id="<stem>">` that frames the
//! cell. `<img src="…/sprite.<hash>.svg#<stem>">` then draws the icon as
//! the file alone would (same `meet` letterboxing), and every tile shares
//! one download. Inside an icon, an `id` that something references
//! (`url(#x)`, `href="#x"`) becomes `<stem>-x`; one that nothing references
//! is dropped, so ids stay unique in the sprite. Prologs and comments go.
//!
//! `icons/logos.svg` is built the same way from `web/icons/logos.txt`: the
//! brokers' wordmarks, a third of the tile pictures' bytes, kept out of the
//! tile sprite so they cost nothing before the first paint (R2-L4: the page
//! asks for them after load).
//!
//! The icons stay in `dist/` as files too: disk mode serves those, and
//! `crates/qdash` reads the same lists to know which icons a sprite holds.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

/// Logical name of the tile sprite.
pub(crate) const SPRITE: &str = "icons/sprite.svg";
/// Logical name of the brokers' logos sprite.
pub(crate) const LOGOS: &str = "icons/logos.svg";
/// Each sprite and its list: one file name per line, relative to `icons/`,
/// `#` comments. An icon belongs to one list only.
pub(crate) const SHEETS: [(&str, &str); 2] =
    [(SPRITE, "icons/sprite.txt"), (LOGOS, "icons/logos.txt")];
/// Root attributes not carried to the icon's cell (an outermost `<svg>`
/// ignores `x` and `y`; the cell has its own).
const DROPPED: [&str; 8] = [
    "xmlns", "width", "height", "id", "version", "role", "x", "y",
];

/// Every sprite of [`SHEETS`] whose list `web/` has: (logical name, bytes).
/// An icon listed in two lists is an error.
pub(crate) fn build_all(web: &Path) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    let mut out = Vec::new();
    let mut owner: std::collections::BTreeMap<String, &str> = Default::default();
    for (sprite, list) in SHEETS {
        if let Some((bytes, names)) = build(web, list, sprite)? {
            for name in names {
                if let Some(first) = owner.insert(name.clone(), list) {
                    return Err(format!("{list}: {name} is in {first} too"));
                }
            }
            out.push((sprite, bytes));
        }
    }
    Ok(out)
}

/// A built sprite: its bytes and the file names its list holds.
type Sheet = (Vec<u8>, Vec<String>);

/// The sprite of one list, or `None` when `web/` has no such list.
fn build(web: &Path, list_name: &str, sprite: &str) -> Result<Option<Sheet>, String> {
    let list_path = web.join(list_name);
    if !list_path.exists() {
        return Ok(None);
    }
    if web.join(sprite).exists() {
        return Err(format!("{sprite}: built from {list_name}; remove the file"));
    }
    let list = std::fs::read_to_string(&list_path).map_err(|e| format!("{list_name}: {e}"))?;
    let mut names: Vec<String> = Vec::new();
    let mut stems: Vec<String> = Vec::new();
    let mut body = String::new();
    for (n, line) in list.lines().enumerate() {
        let name = line.trim();
        if name.is_empty() || name.starts_with('#') {
            continue;
        }
        let at = format!("{list_name}:{}: {name}", n + 1);
        if !name.ends_with(".svg") || name.starts_with('/') || name.split('/').any(|p| p == "..") {
            return Err(format!("{at}: not an .svg file under icons/"));
        }
        let rel = format!("icons/{name}");
        let text = std::fs::read_to_string(web.join(&rel)).map_err(|e| format!("{at}: {e}"))?;
        let stem = name
            .rsplit('/')
            .next()
            .unwrap_or(name)
            .trim_end_matches(".svg");
        if stems.iter().any(|s| s == stem) {
            return Err(format!("{at}: a second icon called {stem}"));
        }
        let (attrs, inner) = split(&rel, &text)?;
        let inner = prefix_ids(&rel, stem, &inner)?;
        let y = 100 * stems.len();
        let _ = writeln!(
            body,
            "<view id=\"{stem}\" viewBox=\"0 {y} 100 100\"/>\
             <svg y=\"{y}\" width=\"100\" height=\"100\"{attrs}>{inner}</svg>"
        );
        stems.push(stem.to_owned());
        names.push(name.to_owned());
    }
    if stems.is_empty() {
        return Err(format!("{list_name}: lists no icon"));
    }
    let mut seen = BTreeSet::new();
    for id in ids(&body) {
        if !seen.insert(id.clone()) {
            return Err(format!("{sprite}: id {id} would appear twice"));
        }
    }
    let xlink = if body.contains("xlink:") {
        " xmlns:xlink=\"http://www.w3.org/1999/xlink\""
    } else {
        ""
    };
    let height = 100 * stems.len();
    Ok(Some((
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\"{xlink} viewBox=\"0 0 100 {height}\">\n{body}</svg>\n"
        )
        .into_bytes(),
        names,
    )))
}

/// The root's kept attributes (each with its leading space) and the
/// content between `<svg …>` and `</svg>`, comments removed.
fn split(rel: &str, text: &str) -> Result<(String, String), String> {
    let mut rest = text.trim_start_matches('\u{feff}');
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("<?") {
            rest = after
                .split_once("?>")
                .ok_or(format!("{rel}: prolog not closed"))?
                .1;
        } else if let Some(after) = rest.strip_prefix("<!--") {
            rest = after
                .split_once("-->")
                .ok_or(format!("{rel}: comment not closed"))?
                .1;
        } else if let Some(after) = rest.strip_prefix("<!DOCTYPE") {
            let (decl, after) = after
                .split_once('>')
                .ok_or(format!("{rel}: DOCTYPE not closed"))?;
            if decl.contains('[') {
                return Err(format!("{rel}: a DOCTYPE with entities is not supported"));
            }
            rest = after;
        } else {
            break;
        }
    }
    let tag = rest
        .strip_prefix("<svg")
        .filter(|r| r.starts_with(|c: char| c.is_whitespace() || c == '>'))
        .ok_or(format!("{rel}: does not start with <svg"))?;
    let end = tag_end(tag).ok_or(format!("{rel}: <svg …> not closed"))?;
    let (open, after) = (&tag[..end], &tag[end + 1..]);
    if open.ends_with('/') {
        return Err(format!("{rel}: the icon is empty"));
    }
    let close = after.rfind("</svg>").ok_or(format!("{rel}: no </svg>"))?;
    if !strip_comments(rel, &after[close + "</svg>".len()..])?
        .trim()
        .is_empty()
    {
        return Err(format!("{rel}: something follows </svg>"));
    }
    let inner = strip_comments(rel, &after[..close])?;
    if inner.contains("<script") || inner.contains("<![CDATA[") {
        return Err(format!("{rel}: scripts and CDATA are not supported"));
    }
    let mut attrs = String::new();
    let mut view_box = false;
    for (name, value) in attributes(rel, open)? {
        view_box |= name == "viewBox";
        if DROPPED.contains(&name) || name.starts_with("xmlns:") || name.starts_with("aria-") {
            continue;
        }
        let _ = write!(attrs, " {name}=\"{value}\"");
    }
    if !view_box {
        return Err(format!("{rel}: the root needs a viewBox"));
    }
    Ok((attrs, inner))
}

/// Index of the `>` that ends a tag, quotes respected.
fn tag_end(tag: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in tag.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

/// `name="value"` pairs of an open tag (single quotes allowed); values are
/// returned as written, so they never hold a double quote.
fn attributes<'a>(rel: &str, open: &'a str) -> Result<Vec<(&'a str, &'a str)>, String> {
    let mut out = Vec::new();
    let mut rest = open.trim();
    while !rest.is_empty() {
        let (name, after) = rest
            .split_once('=')
            .ok_or(format!("{rel}: attribute without a value in <svg …>"))?;
        let name = name.trim();
        let after = after.trim_start();
        let quote = after
            .chars()
            .next()
            .filter(|c| matches!(c, '"' | '\''))
            .ok_or(format!("{rel}: {name}: value not quoted"))?;
        let (value, after) = after[1..]
            .split_once(quote)
            .ok_or(format!("{rel}: {name}: value not closed"))?;
        if value.contains('"') {
            return Err(format!("{rel}: {name}: value holds a double quote"));
        }
        out.push((name, value));
        rest = after.trim_start();
    }
    Ok(out)
}

fn strip_comments(rel: &str, text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("-->")
            .ok_or(format!("{rel}: comment not closed"))?;
        rest = &rest[start + end + 3..];
    }
    out.push_str(rest);
    Ok(out)
}

/// The value of every `id="…"` attribute in `text`.
fn ids(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find(" id=\"") {
        let start = from + at + " id=\"".len();
        let end = text[start..].find('"').map_or(text.len(), |e| start + e);
        out.push(text[start..end].to_owned());
        from = end;
    }
    // `id` may follow a newline or a tab instead of a space.
    for sep in ["\n", "\t", "\r"] {
        let mut from = 0;
        let pat = format!("{sep}id=\"");
        while let Some(at) = text[from..].find(&pat) {
            let start = from + at + pat.len();
            let end = text[start..].find('"').map_or(text.len(), |e| start + e);
            out.push(text[start..end].to_owned());
            from = end;
        }
    }
    out
}

/// Referenced ids become `<stem>-<id>` (and their references with them);
/// ids nothing references are dropped.
fn prefix_ids(rel: &str, stem: &str, inner: &str) -> Result<String, String> {
    if inner.contains("url('#") || inner.contains("url(\"#") {
        return Err(format!("{rel}: write url(#…) without quotes"));
    }
    let mut refs = BTreeSet::new();
    for open in ["url(#", "href=\"#"] {
        let close = if open == "url(#" { ')' } else { '"' };
        let mut from = 0;
        while let Some(at) = inner[from..].find(open) {
            let start = from + at + open.len();
            let end = inner[start..]
                .find(close)
                .map(|e| start + e)
                .ok_or(format!("{rel}: reference not closed"))?;
            refs.insert(&inner[start..end]);
            from = end;
        }
    }
    let defined = ids(inner);
    for r in &refs {
        if !defined.iter().any(|d| d == r) {
            return Err(format!("{rel}: #{r} is referenced but not defined"));
        }
        if defined.iter().filter(|d| d == r).count() > 1 {
            return Err(format!("{rel}: id {r} is defined twice"));
        }
    }
    // Rewrite in one pass: an id attribute (after white space) or a
    // reference.
    let mut out = String::with_capacity(inner.len());
    let mut i = 0;
    let bytes = inner.as_bytes();
    while i < inner.len() {
        let rest = &inner[i..];
        if bytes[i].is_ascii_whitespace() && rest[1..].starts_with("id=\"") {
            let start = i + 1 + "id=\"".len();
            let end = start + inner[start..].find('"').unwrap_or(inner.len() - start);
            let id = &inner[start..end];
            if refs.contains(id) {
                let _ = write!(out, "{}id=\"{stem}-{id}\"", &rest[..1]);
            }
            i = end + 1;
            continue;
        }
        let mut matched = false;
        for open in ["url(#", "href=\"#"] {
            if rest.starts_with(open) {
                out.push_str(open);
                out.push_str(stem);
                out.push('-');
                i += open.len();
                matched = true;
                break;
            }
        }
        if !matched {
            let c = rest.chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(std::path::PathBuf);

    impl Temp {
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let root = std::env::temp_dir()
                .join(format!("qdash-xtask-sprite-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            for (path, data) in files {
                let path = root.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, data).unwrap();
            }
            Self(root)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sprite(name: &str, files: &[(&str, &str)]) -> Result<Option<String>, String> {
        let t = Temp::new(name, files);
        build_all(&t.0).map(|all| {
            all.into_iter()
                .find(|(s, _)| *s == SPRITE)
                .map(|(_, b)| String::from_utf8(b).unwrap())
        })
    }

    #[test]
    fn icons_get_a_cell_and_a_view_each_with_their_ids_prefixed() {
        let out = sprite(
            "cells",
            &[
                ("icons/sprite.txt", "# icons\na.svg\n\nsub/b.svg\n"),
                (
                    "icons/a.svg",
                    "<?xml version=\"1.0\"?>\n<!-- made by hand -->\n<svg xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"64\" height=\"64\" viewBox=\"0 0 64 64\" fill=\"none\" role=\"img\" aria-label=\"A\">\n<defs><linearGradient id=\"g\"/></defs><path id=\"p\" fill=\"url(#g)\" d=\"M0 0\"/><!-- x --><use href=\"#g\"/></svg>\n",
                ),
                (
                    "icons/sub/b.svg",
                    "<svg viewBox='0 0 10 20' xmlns=\"http://www.w3.org/2000/svg\"><rect fill=\"#B8C3D0\" width=\"1\"/></svg>",
                ),
            ],
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            out,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 200\">\n\
             <view id=\"a\" viewBox=\"0 0 100 100\"/><svg y=\"0\" width=\"100\" height=\"100\" viewBox=\"0 0 64 64\" fill=\"none\">\n\
             <defs><linearGradient id=\"a-g\"/></defs><path fill=\"url(#a-g)\" d=\"M0 0\"/><use href=\"#a-g\"/></svg>\n\
             <view id=\"b\" viewBox=\"0 100 100 100\"/><svg y=\"100\" width=\"100\" height=\"100\" viewBox=\"0 0 10 20\"><rect fill=\"#B8C3D0\" width=\"1\"/></svg>\n\
             </svg>\n"
        );
        assert_eq!(sprite("none", &[("icons/a.svg", "<svg/>")]).unwrap(), None);
    }

    #[test]
    fn mistakes_are_reported() {
        let ok = "<svg viewBox=\"0 0 1 1\"><path/></svg>";
        type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);
        let cases: &[Case] = &[
            (
                "empty",
                &[("icons/sprite.txt", "# none\n")],
                "lists no icon",
            ),
            (
                "png",
                &[("icons/sprite.txt", "a.png\n")],
                "not an .svg file under icons/",
            ),
            (
                "up",
                &[("icons/sprite.txt", "../a.svg\n")],
                "not an .svg file under icons/",
            ),
            ("missing", &[("icons/sprite.txt", "a.svg\n")], "a.svg:"),
            (
                "twice",
                &[
                    ("icons/sprite.txt", "a.svg\nb/a.svg\n"),
                    ("icons/a.svg", ok),
                    ("icons/b/a.svg", ok),
                ],
                "a second icon called a",
            ),
            (
                "real-file",
                &[
                    ("icons/sprite.txt", "a.svg\n"),
                    ("icons/a.svg", ok),
                    ("icons/sprite.svg", ok),
                ],
                "remove the file",
            ),
            (
                "no-viewbox",
                &[
                    ("icons/sprite.txt", "a.svg\n"),
                    ("icons/a.svg", "<svg width=\"1\"><path/></svg>"),
                ],
                "needs a viewBox",
            ),
            (
                "dangling",
                &[
                    ("icons/sprite.txt", "a.svg\n"),
                    (
                        "icons/a.svg",
                        "<svg viewBox=\"0 0 1 1\"><path fill=\"url(#nope)\"/></svg>",
                    ),
                ],
                "#nope is referenced but not defined",
            ),
            (
                "script",
                &[
                    ("icons/sprite.txt", "a.svg\n"),
                    (
                        "icons/a.svg",
                        "<svg viewBox=\"0 0 1 1\"><script>x</script></svg>",
                    ),
                ],
                "scripts and CDATA",
            ),
            (
                "clash",
                &[
                    ("icons/sprite.txt", "a.svg\na-b.svg\n"),
                    (
                        "icons/a.svg",
                        "<svg viewBox=\"0 0 1 1\"><g id=\"b-c\"/><use href=\"#b-c\"/></svg>",
                    ),
                    (
                        "icons/a-b.svg",
                        "<svg viewBox=\"0 0 1 1\"><g id=\"c\"/><use href=\"#c\"/></svg>",
                    ),
                ],
                "id a-b-c would appear twice",
            ),
            (
                "two-lists",
                &[
                    ("icons/sprite.txt", "a.svg\n"),
                    ("icons/logos.txt", "a.svg\n"),
                    ("icons/a.svg", ok),
                ],
                "icons/logos.txt: a.svg is in icons/sprite.txt too",
            ),
        ];
        for (name, files, expected) in cases {
            let err = sprite(name, files).unwrap_err();
            assert!(err.contains(expected), "{name}: {err}");
        }
    }

    #[test]
    fn the_repository_sprite_builds() {
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web");
        let all = build_all(&web).unwrap();
        let names: Vec<&str> = all.iter().map(|(s, _)| *s).collect();
        assert_eq!(names, [SPRITE, LOGOS]);
        let out = String::from_utf8(all[0].1.clone()).unwrap();
        assert!(out.contains("<view id=\"openai\" "), "{out}");
        assert!(out.contains("<view id=\"perplexity\" "), "{out}");
        assert!(
            !out.contains("<view id=\"vps\" "),
            "the logos have their own sprite"
        );
        let logos = String::from_utf8(all[1].1.clone()).unwrap();
        for id in ["vcbs", "vpbs", "vps"] {
            assert!(logos.contains(&format!("<view id=\"{id}\" ")), "{id}");
        }
    }
}
