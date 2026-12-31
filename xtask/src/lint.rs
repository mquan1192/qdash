//! `cargo xtask lint [--web DIR]`: the page's static rules (ARCHITECTURE-D0
//! § 3.3, § 7), checked on `web/` without a browser:
//!
//! - **templates**: no `style` attribute or `<style>` element (CSP
//!   `style-src 'self'`), no `on…=` handler attribute, no inline script but
//!   the bootstrap and the JSON island in `base.html`, `|safe` only on `boot`
//!   and `island`;
//! - **registry parity**: the ids in `js/registry.js` equal the files in
//!   `js/features/`, each entry imports its own file, `when` is a known
//!   time; every `data-qd="…"` in the templates is a registered id, and every
//!   registered id has markup or is marked `headless` or `stub` (a feature
//!   whose task has not landed); a `stub` with markup is refused;
//! - **imports**: every `from "…"`, `import "…"` and `import("…")` in
//!   `js/` names an existing file with a double-quoted relative path;
//! - **Trusted Types**: no HTML or code sink (`innerHTML`, `outerHTML`,
//!   `insertAdjacentHTML`, `document.write`, `DOMParser`,
//!   `createContextualFragment`, `srcdoc`, `eval`, `new Function`, string
//!   timers) outside comments;
//! - **boot.js**: no `</script`, no `<!--`, no module syntax, no CR.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Times a feature may start at (`main.js`).
const WHEN: &[&str] = &["boot", "idle", "visible", "interaction", "late", "ahead"];
/// Template expressions allowed to bypass escaping.
const SAFE_ALLOWED: &[&str] = &["boot", "island"];
/// Sinks that take HTML or code as a string (RQ-06 D6).
const SINKS: &[&str] = &[
    "innerHTML",
    "outerHTML",
    "insertAdjacentHTML",
    "document.write",
    "DOMParser",
    "createContextualFragment",
    "srcdoc",
    "eval(",
    "new Function",
    "setTimeout(\"",
    "setTimeout('",
    "setTimeout(`",
    "setInterval(\"",
    "setInterval('",
    "setInterval(`",
];

pub fn run(args: &[String]) -> Result<(), String> {
    let mut web = PathBuf::from("web");
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--web" => web = PathBuf::from(args.next().ok_or("--web needs a folder")?),
            other => return Err(format!("unexpected argument: {other}")),
        }
    }
    let problems = check(&web)?;
    if problems.is_empty() {
        eprintln!("xtask lint: templates, registry, imports, Trusted Types and boot.js clean");
        Ok(())
    } else {
        for p in &problems {
            eprintln!("{p}");
        }
        Err(format!("{} problem(s)", problems.len()))
    }
}

/// Every rule over the tree at `web`; one line per problem.
pub fn check(web: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let templates = files(&web.join("templates"), "html")?;
    let mut data_qd = BTreeSet::new();
    for path in &templates {
        let text = read(path)?;
        let name = rel(web, path);
        problems.extend(template_problems(&name, &text));
        data_qd.extend(attr_values(&text, "data-qd"));
    }

    let registry = read(&web.join("js/registry.js"))?;
    let entries = match parse_registry(&registry) {
        Ok(e) => e,
        Err(e) => {
            problems.push(format!("js/registry.js: {e}"));
            Vec::new()
        }
    };
    let features: BTreeSet<String> = files(&web.join("js/features"), "js")?
        .iter()
        .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(str::to_owned))
        .collect();
    problems.extend(registry_problems(&entries, &features, &data_qd));

    for path in files(&web.join("js"), "js")? {
        let text = read(&path)?;
        let name = rel(web, &path);
        if name == "js/boot.js" {
            problems.extend(boot_problems(&text));
        } else {
            problems.extend(import_problems(&name, &path, &text));
        }
        problems.extend(sink_problems(&name, &text));
    }
    Ok(problems)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn rel(web: &Path, path: &Path) -> String {
    path.strip_prefix(web)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Files with extension `ext` under `dir`, recursively, sorted.
fn files(dir: &Path, ext: &str) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let entries = std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        for entry in entries {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The template text with `{# … #}` comments removed.
fn strip_template_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{#") {
        out.push_str(&rest[..start]);
        rest = match rest[start..].find("#}") {
            Some(end) => &rest[start + end + 2..],
            None => "",
        };
    }
    out.push_str(rest);
    out
}

/// Rules for one template (`name` is relative to `web/`).
pub fn template_problems(name: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let text = strip_template_comments(text);
    let lower = text.to_ascii_lowercase();
    for (i, line) in lower.lines().enumerate() {
        let at = format!("{name}:{}", i + 1);
        if has_attr(line, |a| a == "style") {
            problems.push(format!(
                "{at}: style attribute (CSP style-src 'self'; use a class)"
            ));
        }
        if has_attr(line, |a| {
            a.len() > 2 && a.starts_with("on") && a[2..].bytes().all(|b| b.is_ascii_lowercase())
        }) {
            problems.push(format!("{at}: on… handler attribute (CSP; use a module)"));
        }
        if line.contains("<style") {
            problems.push(format!("{at}: <style> element (CSP style-src 'self')"));
        }
    }
    // |safe only on the allow list
    let mut rest = text.as_str();
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        let close = after.find("}}").unwrap_or(after.len());
        let expr = &after[..close];
        if let Some(bar) = expr.find('|') {
            let filter = expr[bar + 1..].trim();
            let value = expr[..bar].trim();
            if filter.starts_with("safe") && !SAFE_ALLOWED.contains(&value) {
                problems.push(format!(
                    "{name}: |safe on `{value}` (allowed: {})",
                    SAFE_ALLOWED.join(", ")
                ));
            }
        }
        rest = &after[close..];
    }
    // inline scripts: only the bootstrap and the JSON island, in base.html
    let inline = count_inline_scripts(&lower);
    let allowed = if name == "templates/base.html" { 1 } else { 0 };
    if inline != allowed {
        problems.push(format!(
            "{name}: {inline} inline <script> (only base.html holds one: the bootstrap)"
        ));
    }
    problems
}

/// Inline `<script>` elements that are code: no `src`, not a JSON island.
fn count_inline_scripts(lower: &str) -> usize {
    let mut n = 0;
    let mut rest = lower;
    while let Some(i) = rest.find("<script") {
        let tag_end = rest[i..].find('>').map_or(rest.len(), |e| i + e);
        let tag = &rest[i..tag_end];
        if !tag.contains(" src=") && !tag.contains("application/json") {
            n += 1;
        }
        rest = &rest[tag_end..];
    }
    n
}

/// Whether a line of markup has an attribute whose name passes `pred`:
/// a space before the name, `=` after it, inside a tag.
fn has_attr(line: &str, pred: impl Fn(&str) -> bool) -> bool {
    let bytes = line.as_bytes();
    let mut in_tag = false;
    let mut quote = 0u8;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if quote != 0 {
            if b == quote {
                quote = 0;
            }
        } else if b == b'<' {
            in_tag = true;
        } else if b == b'>' {
            in_tag = false;
        } else if in_tag && (b == b'"' || b == b'\'') {
            quote = b;
        } else if in_tag && b.is_ascii_whitespace() {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'-') {
                end += 1;
            }
            let mut eq = end;
            while eq < bytes.len() && bytes[eq] == b' ' {
                eq += 1;
            }
            if end > start && eq < bytes.len() && bytes[eq] == b'=' && pred(&line[start..end]) {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Values of `attr="…"` in a template (exact attribute name).
fn attr_values(text: &str, attr: &str) -> Vec<String> {
    let needle = format!(" {attr}=\"");
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(&needle) {
        let after = &rest[i + needle.len()..];
        let end = after.find('"').unwrap_or(after.len());
        out.push(after[..end].to_owned());
        rest = &after[end..];
    }
    out
}

#[derive(Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub when: String,
    pub headless: bool,
    /// `stub: true`: not built yet; `main.js` never starts it.
    pub stub: bool,
    pub import: String,
}

/// The entries of `registry.js`: one `{ id: "…", when: "…", … }` per line.
pub fn parse_registry(text: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if !line.starts_with("{ id:") {
            continue;
        }
        let field = |key: &str| -> Option<String> {
            let k = format!("{key}: \"");
            let start = line.find(&k)? + k.len();
            let end = line[start..].find('"')? + start;
            Some(line[start..end].to_owned())
        };
        let import = line
            .find("import(\"")
            .and_then(|s| {
                let s = s + "import(\"".len();
                line[s..].find('"').map(|e| line[s..s + e].to_owned())
            })
            .ok_or(format!("line {}: entry without import(\"…\")", i + 1))?;
        out.push(Entry {
            id: field("id").ok_or(format!("line {}: entry without id", i + 1))?,
            when: field("when").ok_or(format!("line {}: entry without when", i + 1))?,
            headless: line.contains("headless: true"),
            stub: line.contains("stub: true"),
            import,
        });
    }
    if out.is_empty() {
        return Err("no entries".to_owned());
    }
    Ok(out)
}

/// Registry against the feature files and the templates' `data-qd` ids.
pub fn registry_problems(
    entries: &[Entry],
    features: &BTreeSet<String>,
    data_qd: &BTreeSet<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut ids = BTreeSet::new();
    for e in entries {
        if !ids.insert(e.id.clone()) {
            problems.push(format!("js/registry.js: id {:?} listed twice", e.id));
        }
        if !WHEN.contains(&e.when.as_str()) {
            problems.push(format!(
                "js/registry.js: {}: unknown when {:?}",
                e.id, e.when
            ));
        }
        if e.import != format!("./features/{}.js", e.id) {
            problems.push(format!(
                "js/registry.js: {}: imports {:?}, expected \"./features/{}.js\"",
                e.id, e.import, e.id
            ));
        }
        if e.stub && data_qd.contains(&e.id) {
            problems.push(format!(
                "js/registry.js: {}: marked stub but data-qd=\"{}\" exists; drop the flag",
                e.id, e.id
            ));
        }
        if !e.headless && !e.stub && !data_qd.contains(&e.id) {
            problems.push(format!(
                "js/registry.js: {}: no data-qd=\"{}\" in the templates and not headless",
                e.id, e.id
            ));
        }
    }
    for f in features.difference(&ids) {
        problems.push(format!("js/features/{f}.js: not in registry.js"));
    }
    for id in ids.difference(features) {
        problems.push(format!("js/registry.js: {id}: no js/features/{id}.js"));
    }
    for id in data_qd.difference(&ids) {
        problems.push(format!(
            "templates: data-qd=\"{id}\" is not a registered feature"
        ));
    }
    problems
}

/// Imports of one module: double-quoted relative paths to existing files.
fn import_problems(name: &str, path: &Path, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let dir = path.parent().unwrap_or(Path::new("."));
    let code = strip_js_comments(text);
    for (i, line) in code.lines().enumerate() {
        let t = line.trim_start();
        let is_static =
            t.starts_with("import ") || (t.starts_with("export ") && t.contains(" from "));
        for (marker, found) in [
            ("from ", is_static && t.contains(" from ")),
            (
                "import ",
                t.starts_with("import \"") || t.starts_with("import '"),
            ),
            ("import(", line.contains("import(")),
        ] {
            if !found {
                continue;
            }
            let Some(at) = line.find(marker) else {
                continue;
            };
            let after = line[at + marker.len()..].trim_start();
            let at_line = format!("{name}:{}", i + 1);
            let Some(spec) = after.strip_prefix('"').and_then(|s| s.split('"').next()) else {
                problems.push(format!(
                    "{at_line}: import needs a double-quoted literal path"
                ));
                continue;
            };
            // the sign-in library's own route (vendor/qid-client), not a file
            if name.ends_with("features/account.js") && spec == "/auth/qid.js" {
                continue;
            }
            if !(spec.starts_with("./") || spec.starts_with("../")) {
                problems.push(format!("{at_line}: import {spec:?} is not a relative path"));
            } else if !dir.join(spec).is_file() {
                problems.push(format!("{at_line}: import {spec:?} names no file"));
            }
        }
    }
    problems
}

/// HTML and code sinks outside comments.
pub fn sink_problems(name: &str, text: &str) -> Vec<String> {
    let code = strip_js_comments(text);
    let mut problems = Vec::new();
    for (i, line) in code.lines().enumerate() {
        for sink in SINKS {
            if line.contains(sink) {
                problems.push(format!(
                    "{name}:{}: {} (Trusted Types: text and attributes only)",
                    i + 1,
                    sink.trim_end_matches(['(', '"', '\'', '`'])
                ));
            }
        }
    }
    problems
}

/// The bootstrap is printed inside `<script>…</script>` byte for byte.
pub fn boot_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let lower = text.to_ascii_lowercase();
    if lower.contains("</script") {
        problems.push("js/boot.js: contains </script".to_owned());
    }
    if text.contains("<!--") {
        problems.push("js/boot.js: contains <!--".to_owned());
    }
    if text.contains('\r') {
        problems.push("js/boot.js: contains a carriage return".to_owned());
    }
    let code = strip_js_comments(text);
    if code.lines().any(|l| {
        let t = l.trim_start();
        t.starts_with("import ") || t.starts_with("export ")
    }) || code.contains("import(")
    {
        problems.push("js/boot.js: module syntax (it is a classic inline script)".to_owned());
    }
    problems
}

/// JS with `//` and `/* */` comments replaced by spaces (line breaks kept),
/// string and template literals left alone.
fn strip_js_comments(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            q @ (b'"' | b'\'' | b'`') => {
                out.push(q);
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' && i + 1 < b.len() {
                        out.push(b[i]);
                        i += 1;
                    }
                    if b[i] == b'\n' && q != b'`' {
                        break;
                    }
                    out.push(b[i]);
                    i += 1;
                }
                if i < b.len() {
                    out.push(b[i]);
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                    if b[i] == b'\n' {
                        out.push(b'\n');
                    }
                    i += 1;
                }
                i += 2;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../web")
    }

    #[test]
    fn the_real_web_tree_is_clean() {
        let problems = check(&web()).expect("web/ readable");
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn templates_reject_inline_style_handlers_and_unsafe() {
        let t = "<div style=\"color:red\">\n<a href=\"#\" onclick=\"x()\">\n<style>a{}</style>\n{{ name|safe }}\n<script>alert(1)</script>";
        let p = template_problems("templates/x.html", t);
        assert_eq!(p.len(), 5, "{p:#?}");
        // comments, attribute values and allowed names pass
        let ok = "{# style=\"x\" onclick= #}<p data-style=\"a\" title=\"a onclick=b\">{{ boot|safe }}</p>";
        assert!(template_problems("templates/y.html", ok).is_empty());
        let island = "<script type=\"application/json\" id=\"i\">{{ island|safe }}</script><script type=\"module\" src=\"m.js\"></script>";
        assert!(template_problems("templates/z.html", island).is_empty());
    }

    #[test]
    fn registry_parity_finds_every_mismatch() {
        let text = r#"
  { id: "theme", when: "boot", load: () => import("./features/theme.js") },
  { id: "clock", when: "soon", load: () => import("./features/other.js") },
  { id: "idle", when: "idle", headless: true, load: () => import("./features/idle.js") },
  { id: "news", when: "visible", stub: true, load: () => import("./features/news.js") },
  { id: "rain", when: "visible", stub: true, load: () => import("./features/rain.js") },
"#;
        let entries = parse_registry(text).unwrap();
        assert_eq!(entries.len(), 5);
        assert!(entries[2].headless);
        assert!(entries[3].stub && !entries[0].stub);
        let features: BTreeSet<String> = ["theme", "idle", "extra", "news", "rain"]
            .map(String::from)
            .into();
        let data_qd: BTreeSet<String> = ["theme", "ghost", "rain"].map(String::from).into();
        let p = registry_problems(&entries, &features, &data_qd);
        let joined = p.join("\n");
        for want in [
            "unknown when",
            "expected \"./features/clock.js\"",
            "clock: no data-qd",
            "extra.js: not in registry",
            "no js/features/clock.js",
            "data-qd=\"ghost\"",
            "rain: marked stub but data-qd=\"rain\" exists",
        ] {
            assert!(joined.contains(want), "missing {want:?} in {joined}");
        }
        assert_eq!(p.len(), 7, "{joined}");
    }

    #[test]
    fn sinks_are_found_in_code_not_in_comments_or_strings_of_comments() {
        let js = "// never innerHTML\n/* outerHTML */\nel.innerHTML = x;\nsetTimeout(\"go()\", 5);\nsetTimeout(go, 5);\nconst s = \"a // b\"; eval(s);";
        let p = sink_problems("js/x.js", js);
        assert_eq!(p.len(), 3, "{p:#?}");
        assert!(p[0].starts_with("js/x.js:3: innerHTML"));
    }

    #[test]
    fn boot_rejects_script_end_comment_open_and_modules() {
        assert!(boot_problems("(function(){})();\n").is_empty());
        assert_eq!(boot_problems("var a='</SCRIPT>';").len(), 1);
        assert_eq!(boot_problems("var a='<!--';").len(), 1);
        assert_eq!(boot_problems("import x from \"./a.js\";").len(), 1);
    }

    #[test]
    fn imports_must_resolve() {
        let dir = web().join("js");
        let ok = "import { root } from \"./core/dom.js\";\nconst m = () => import(\"./features/theme.js\");";
        assert!(import_problems("js/a.js", &dir.join("a.js"), ok).is_empty());
        let bad = "import { x } from \"./core/nope.js\";\nimport { y } from 'single.js';\nimport \"lib\";";
        assert_eq!(import_problems("js/a.js", &dir.join("a.js"), bad).len(), 3);
    }
}
