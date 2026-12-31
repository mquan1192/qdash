//! i18n facade over `fluent-bundle` (RQ-10, ARCHITECTURE-D0 § 6):
//! `I18n::new(&[(tag, ftl)], fallback)` with [`I18n::t`], [`I18n::t_args`]
//! and [`I18n::attr`].
//!
//! One concurrent bundle per language (`Send + Sync`, built once at start),
//! Unicode isolation marks off, `NUMBER()` on, and the numbers of
//! [`crate::fmt`] (vi `1.234,5`, en `1,234.5`). A key missing in the asked
//! language falls back to the fallback language; missing there too it prints
//! `⟦key⟧`. Each problem is logged once. The tests keep both from reaching a
//! release.
//!
//! The check functions ([`key_set`], [`compare_keys`], [`I18n::check_all`],
//! [`used_keys`]) are the four tests of ARCHITECTURE-D0 § 6, reusable by any
//! app over its own locale files.

use std::collections::{BTreeSet, HashSet};
use std::sync::Mutex;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use fluent_syntax::ast;
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::{FluentArgs, FluentValue};

use crate::Log;
use crate::fmt::{self as qfmt, Locale};

type Bundle = FluentBundle<FluentResource>;

/// At most this many distinct problems are remembered (and logged); keys come
/// from code, so the real number is small.
const MAX_REPORTED: usize = 1_024;

/// Every problem found while building an [`I18n`], one line each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct I18nError(pub Vec<String>);

impl std::fmt::Display for I18nError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("\n"))
    }
}

impl std::error::Error for I18nError {}

struct Language {
    tag: String,
    bundle: Bundle,
    /// Message ids, `id.attribute` and `-terms` of all files of the language.
    keys: BTreeSet<String>,
}

/// The UI strings of every language, ready to format from any thread.
pub struct I18n {
    langs: Vec<Language>,
    fallback: usize,
    log: Log,
    reported: Mutex<HashSet<String>>,
}

impl std::fmt::Debug for I18n {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("I18n")
            .field("languages", &self.languages().collect::<Vec<_>>())
            .field("fallback", &self.langs[self.fallback].tag)
            .finish_non_exhaustive()
    }
}

impl I18n {
    /// Builds one bundle per language from `(tag, ftl source)` pairs; a tag
    /// may appear once per file. `fallback` must be one of the tags. Fails
    /// with every problem at once: a bad tag, a syntax error (junk), an id
    /// defined twice, a missing fallback.
    pub fn new(files: &[(&str, &str)], fallback: &str) -> Result<Self, I18nError> {
        let mut langs: Vec<Language> = Vec::new();
        let mut problems = Vec::new();
        for (file_no, (tag, source)) in files.iter().enumerate() {
            let at = format!("{tag} (file {})", file_no + 1);
            let langid: LanguageIdentifier = match tag.parse() {
                Ok(id) => id,
                Err(_) => {
                    problems.push(format!("{at}: not a language tag"));
                    continue;
                }
            };
            if let Err(errors) = key_set(&[source]) {
                problems.extend(errors.into_iter().map(|e| format!("{at}: {e}")));
                continue;
            }
            let index = match langs.iter().position(|l| l.tag == *tag) {
                Some(i) => i,
                None => match new_bundle(langid) {
                    Ok(bundle) => {
                        langs.push(Language {
                            tag: (*tag).to_owned(),
                            bundle,
                            keys: BTreeSet::new(),
                        });
                        langs.len() - 1
                    }
                    Err(e) => {
                        problems.push(format!("{at}: {e}"));
                        continue;
                    }
                },
            };
            let resource = match FluentResource::try_new((*source).to_owned()) {
                Ok(r) => r,
                Err((_, errors)) => {
                    problems.extend(errors.iter().map(|e| format!("{at}: {e}")));
                    continue;
                }
            };
            let lang = &mut langs[index];
            // Already parsed above, so this cannot fail.
            if let Ok(keys) = key_set(&[source]) {
                lang.keys.extend(keys);
            }
            if let Err(errors) = lang.bundle.add_resource(resource) {
                problems.extend(errors.iter().map(|e| format!("{at}: {e}")));
            }
        }
        let fallback_index = langs.iter().position(|l| l.tag == fallback);
        if fallback_index.is_none() {
            problems.push(format!("fallback language {fallback:?} has no file"));
        }
        match fallback_index {
            Some(fallback) if problems.is_empty() => Ok(Self {
                langs,
                fallback,
                log: Log::default(),
                reported: Mutex::new(HashSet::new()),
            }),
            _ => Err(I18nError(problems)),
        }
    }

    /// Sends the "logged once" lines to `log` instead of stdout.
    pub fn with_log(mut self, log: Log) -> Self {
        self.log = log;
        self
    }

    /// The language tags, in the order of the files.
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.langs.iter().map(|l| l.tag.as_str())
    }

    /// Message ids, `id.attribute` and `-terms` of one language.
    pub fn keys(&self, lang: &str) -> Option<&BTreeSet<String>> {
        self.find(lang).map(|i| &self.langs[i].keys)
    }

    /// The message `id` in `lang`.
    pub fn t(&self, lang: &str, id: &str) -> String {
        self.lookup(lang, id, None, None)
    }

    /// The message `id` in `lang` with variables.
    pub fn t_args(&self, lang: &str, id: &str, args: &FluentArgs<'_>) -> String {
        self.lookup(lang, id, None, Some(args))
    }

    /// The attribute `attr` of message `id` (`.aria-label`, `.title`).
    pub fn attr(&self, lang: &str, id: &str, attr: &str) -> String {
        self.lookup(lang, id, Some(attr), None)
    }

    /// The attribute `attr` of message `id` with variables.
    pub fn attr_args(&self, lang: &str, id: &str, attr: &str, args: &FluentArgs<'_>) -> String {
        self.lookup(lang, id, Some(attr), Some(args))
    }

    /// Formats every message and attribute of every language with `args`
    /// (one table of every variable code may pass) and returns one line per
    /// problem: a Fluent error (unknown variable, missing reference, broken
    /// selector), an empty result, or a Unicode isolation mark in the output.
    pub fn check_all(&self, args: &FluentArgs<'_>) -> Vec<String> {
        let mut problems = Vec::new();
        for lang in &self.langs {
            for key in lang.keys.iter().filter(|k| !k.starts_with('-')) {
                let (id, attr) = match key.split_once('.') {
                    Some((id, attr)) => (id, Some(attr)),
                    None => (key.as_str(), None),
                };
                let Some(message) = lang.bundle.get_message(id) else {
                    problems.push(format!("{}: `{key}` cannot be found", lang.tag));
                    continue;
                };
                let pattern = match attr {
                    Some(a) => message.get_attribute(a).map(|a| a.value()),
                    None => message.value(),
                };
                // A message with attributes only has no value to format.
                let Some(pattern) = pattern else { continue };
                let mut errors = Vec::new();
                let out = lang.bundle.format_pattern(pattern, Some(args), &mut errors);
                if !errors.is_empty() {
                    problems.push(format!("{}: `{key}` -> {errors:?}", lang.tag));
                }
                if out.trim().is_empty() {
                    problems.push(format!("{}: `{key}` is empty", lang.tag));
                }
                if out.contains(['\u{2068}', '\u{2069}']) {
                    problems.push(format!("{}: `{key}` has isolation marks", lang.tag));
                }
            }
        }
        problems
    }

    fn find(&self, lang: &str) -> Option<usize> {
        self.langs
            .iter()
            .position(|l| l.tag.eq_ignore_ascii_case(lang))
            .or_else(|| {
                let primary = lang.split(['-', '_']).next().unwrap_or(lang);
                self.langs
                    .iter()
                    .position(|l| l.tag.eq_ignore_ascii_case(primary))
            })
    }

    fn lookup(
        &self,
        lang: &str,
        id: &str,
        attr: Option<&str>,
        args: Option<&FluentArgs<'_>>,
    ) -> String {
        let key = match attr {
            Some(a) => format!("{id}.{a}"),
            None => id.to_owned(),
        };
        let asked = self.find(lang);
        if asked.is_none() {
            self.report(
                format!("lang:{lang}"),
                format!(
                    "i18n: unknown language {lang:?}, using {}",
                    self.langs[self.fallback].tag
                ),
            );
        }
        let fallback = (asked != Some(self.fallback)).then_some(self.fallback);
        for (n, index) in asked.into_iter().chain(fallback).enumerate() {
            if let Some(out) = self.format(index, &key, id, attr, args) {
                if n > 0 && asked.is_some() {
                    self.report(
                        format!("missing:{lang}:{key}"),
                        format!(
                            "i18n: `{key}` is missing in {lang:?}, using {}",
                            self.langs[index].tag
                        ),
                    );
                }
                return out;
            }
        }
        self.report(
            format!("missing::{key}"),
            format!("i18n: `{key}` is missing in every language"),
        );
        format!("⟦{key}⟧")
    }

    fn format(
        &self,
        index: usize,
        key: &str,
        id: &str,
        attr: Option<&str>,
        args: Option<&FluentArgs<'_>>,
    ) -> Option<String> {
        let lang = &self.langs[index];
        let message = lang.bundle.get_message(id)?;
        let pattern = match attr {
            Some(a) => message.get_attribute(a)?.value(),
            None => message.value()?,
        };
        let mut errors = Vec::new();
        let out = lang
            .bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned();
        if !errors.is_empty() {
            self.report(
                format!("error:{}:{key}", lang.tag),
                format!("i18n: `{key}` in {}: {errors:?}", lang.tag),
            );
        }
        Some(out)
    }

    /// Logs `line` the first time `dedup` is seen.
    fn report(&self, dedup: String, line: String) {
        let mut seen = self.reported.lock().unwrap_or_else(|e| e.into_inner());
        if seen.len() < MAX_REPORTED && seen.insert(dedup) {
            drop(seen);
            self.log.write(&line);
        }
    }
}

fn new_bundle(langid: LanguageIdentifier) -> Result<Bundle, String> {
    let vietnamese = Locale::from_tag(langid.language.as_str()) == Some(Locale::Vi);
    let mut bundle = Bundle::new_concurrent(vec![langid]);
    bundle.set_use_isolating(false);
    bundle.add_builtins().map_err(|e| e.to_string())?;
    // shortcut: only vi and en have number rules; any other language prints
    // numbers the English way. Add a Locale when a third language arrives.
    if vietnamese {
        bundle.set_formatter(Some(qfmt::fluent_vi));
    } else {
        bundle.set_formatter(Some(qfmt::fluent_en));
    }
    Ok(bundle)
}

/// Every message id, `id.attribute`, `-term` and `-term.attribute` of the
/// given files of one language. Fails on a syntax error (junk) and on an id
/// or attribute defined twice, also across files.
pub fn key_set(sources: &[&str]) -> Result<BTreeSet<String>, Vec<String>> {
    let mut keys = BTreeSet::new();
    let mut problems = Vec::new();
    for source in sources {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(r) => r,
            Err((r, errors)) => {
                problems.extend(errors.iter().map(|e| {
                    let line = source[..e.pos.start.min(source.len())]
                        .matches('\n')
                        .count()
                        + 1;
                    format!("line {line}: {e}")
                }));
                r
            }
        };
        for entry in &resource.body {
            let (id, attributes) = match entry {
                ast::Entry::Message(m) => (m.id.name.to_owned(), &m.attributes),
                ast::Entry::Term(t) => (format!("-{}", t.id.name), &t.attributes),
                ast::Entry::Junk { content } => {
                    let first = content.lines().next().unwrap_or("");
                    problems.push(format!("junk: {first:?}"));
                    continue;
                }
                _ => continue,
            };
            for attr in attributes {
                let key = format!("{id}.{}", attr.id.name);
                if !keys.insert(key.clone()) {
                    problems.push(format!("`{key}` is defined twice"));
                }
            }
            if !keys.insert(id.clone()) {
                problems.push(format!("`{id}` is defined twice"));
            }
        }
    }
    if problems.is_empty() {
        Ok(keys)
    } else {
        Err(problems)
    }
}

/// One line per key that exists in only one of the two languages.
pub fn compare_keys(a: (&str, &BTreeSet<String>), b: (&str, &BTreeSet<String>)) -> Vec<String> {
    let only = |x: (&str, &BTreeSet<String>), y: &BTreeSet<String>| {
        x.1.difference(y)
            .map(|k| format!("`{k}` exists in {} only", x.0))
            .collect::<Vec<_>>()
    };
    let mut out = only(a, b.1);
    out.extend(only(b, a.1));
    out
}

/// A message key found in code by [`used_keys`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyUse {
    /// `i18n.t(lang, "key")` → `key`; `i18n.attr(lang, "key", "title")` → `key.title`.
    Literal(String),
    /// A call whose key is not a string literal; keys must be literals so
    /// they can be scanned. The byte offset of the call.
    Dynamic(usize),
}

/// The message keys used in Rust or template source: every
/// `.t(lang, "key")`, `.t_args(lang, "key", …)`, `.attr(lang, "key", "attr")`
/// and `.attr_args(…)` call. Keys must be written as string literals in the
/// call itself.
pub fn used_keys(source: &str) -> Vec<KeyUse> {
    let mut found = Vec::new();
    for (call, is_attr) in [
        (".t(", false),
        (".t_args(", false),
        (".attr(", true),
        (".attr_args(", true),
    ] {
        let mut from = 0;
        while let Some(pos) = source[from..].find(call) {
            let start = from + pos;
            from = start + call.len();
            let args = call_args(&source[from..]);
            let id = args.get(1).and_then(|a| string_literal(a));
            let attr = if is_attr {
                args.get(2).and_then(|a| string_literal(a)).map(Some)
            } else {
                Some(None)
            };
            found.push(match (id, attr) {
                (Some(id), Some(None)) => KeyUse::Literal(id.to_owned()),
                (Some(id), Some(Some(attr))) => KeyUse::Literal(format!("{id}.{attr}")),
                _ => KeyUse::Dynamic(start),
            });
        }
    }
    found
}

/// Splits the text after an opening parenthesis into its top-level
/// arguments, up to the matching closing parenthesis.
fn call_args(rest: &str) -> Vec<&str> {
    let mut args = Vec::new();
    let mut depth = 0usize;
    let mut arg_start = 0;
    let mut in_string = false;
    let mut escaped = false;
    for (i, c) in rest.char_indices() {
        if in_string {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth > 0 => depth -= 1,
            ')' => {
                args.push(rest[arg_start..i].trim());
                return args;
            }
            ',' if depth == 0 => {
                args.push(rest[arg_start..i].trim());
                arg_start = i + 1;
            }
            _ => {}
        }
    }
    Vec::new()
}

fn string_literal(arg: &str) -> Option<&str> {
    let inner = arg.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains(['"', '\\']) && !inner.is_empty()).then_some(inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    const VI: &str = "\
-brand = QHome
hello = Chào { $name }!
apps-count = { $count } ứng dụng
button = Nút
    .aria-label = Nhấn nút
amount = { NUMBER($amount, style: \"currency\", currency: \"VND\") }
only-vi = Chỉ có tiếng Việt
";
    const EN: &str = "\
-brand = QHome
hello = Hello { $name }!
apps-count = { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
button = Button
    .aria-label = Press the button
amount = { NUMBER($amount, style: \"currency\", currency: \"VND\") }
";

    fn sample() -> (I18n, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&lines);
        let log = Log::new(move |l| sink.lock().unwrap().push(l.to_owned()));
        let i18n = I18n::new(&[("vi", VI), ("en", EN)], "vi")
            .unwrap()
            .with_log(log);
        (i18n, lines)
    }

    #[test]
    fn facade_formats_with_our_numbers_and_plurals() {
        let (i18n, _) = sample();
        let mut args = FluentArgs::new();
        args.set("count", 1234.5);
        assert_eq!(i18n.t_args("vi", "apps-count", &args), "1.234,5 ứng dụng");
        assert_eq!(i18n.t_args("en", "apps-count", &args), "1,234.5 apps");
        args.set("count", 1);
        assert_eq!(i18n.t_args("en", "apps-count", &args), "1 app");
        args.set("name", "Mây");
        // No isolation marks around placeables.
        assert_eq!(i18n.t_args("vi", "hello", &args), "Chào Mây!");
        assert_eq!(i18n.attr("en", "button", "aria-label"), "Press the button");
        let mut money = FluentArgs::new();
        money.set("amount", 1234.5);
        assert_eq!(i18n.t_args("vi", "amount", &money), "1.234,5 ₫");
        assert_eq!(i18n.t_args("en", "amount", &money), "1,234.5 VND");
    }

    #[test]
    fn missing_keys_fall_back_and_log_once() {
        let (i18n, lines) = sample();
        assert_eq!(i18n.t("en", "only-vi"), "Chỉ có tiếng Việt");
        assert_eq!(i18n.t("en", "only-vi"), "Chỉ có tiếng Việt");
        assert_eq!(i18n.t("en", "nope"), "⟦nope⟧");
        assert_eq!(i18n.t("vi", "nope"), "⟦nope⟧");
        assert_eq!(i18n.attr("vi", "button", "title"), "⟦button.title⟧");
        assert_eq!(i18n.t("fr", "button"), "Nút");
        assert_eq!(i18n.t("en-GB", "button"), "Button");
        let mut args = FluentArgs::new();
        args.set("other", 1);
        assert_eq!(i18n.t_args("vi", "hello", &args), "Chào {$name}!");
        assert_eq!(i18n.t_args("vi", "hello", &args), "Chào {$name}!");
        let lines = lines.lock().unwrap();
        assert_eq!(
            *lines,
            [
                "i18n: `only-vi` is missing in \"en\", using vi",
                "i18n: `nope` is missing in every language",
                "i18n: `button.title` is missing in every language",
                "i18n: unknown language \"fr\", using vi",
                "i18n: `hello` in vi: [ResolverError(Reference(Variable { id: \"name\" }))]",
            ]
        );
    }

    #[test]
    fn construction_reports_every_problem() {
        let err = I18n::new(
            &[
                ("vi", "a = A\nb = B\n"),
                ("vi", "a = again\n"),
                ("en", "a = A\nb B\n"),
                ("not a tag", "a = A\n"),
            ],
            "de",
        )
        .unwrap_err();
        assert_eq!(
            err.0,
            [
                "vi (file 2): Attempt to override an existing message: \"a\".",
                "en (file 3): line 2: Expected a token starting with \"=\"",
                "en (file 3): junk: \"b B\"",
                "not a tag (file 4): not a language tag",
                "fallback language \"de\" has no file",
            ]
        );
    }

    #[test]
    fn key_checks_catch_drift_junk_and_duplicates() {
        let vi = key_set(&[VI]).unwrap();
        let en = key_set(&[EN]).unwrap();
        assert!(vi.contains("button.aria-label") && vi.contains("-brand"));
        assert_eq!(
            compare_keys(("vi", &vi), ("en", &en)),
            ["`only-vi` exists in vi only"]
        );
        let problems =
            key_set(&["a = A\n", "a = B\nb = B\n    .x = 1\n    .x = 2\nbroken\n"]).unwrap_err();
        assert_eq!(
            problems,
            [
                "line 5: Expected a token starting with \"=\"",
                "`a` is defined twice",
                "`b.x` is defined twice",
                "junk: \"broken\"",
            ]
        );
    }

    #[test]
    fn check_all_finds_bad_references() {
        let (i18n, _) = sample();
        let mut args = FluentArgs::new();
        args.set("name", "Mây");
        args.set("count", 2);
        args.set("amount", 5);
        assert!(i18n.check_all(&args).is_empty());
        let broken = I18n::new(&[("vi", "a = { $nme }\nb = { c }\nd = { \"\" }\n")], "vi").unwrap();
        assert_eq!(
            broken.check_all(&args),
            [
                "vi: `a` -> [ResolverError(Reference(Variable { id: \"nme\" }))]",
                "vi: `b` -> [ResolverError(Reference(Message { id: \"c\", attribute: None }))]",
                "vi: `d` is empty",
            ]
        );
    }

    #[test]
    fn scanner_finds_literal_and_dynamic_keys() {
        let code = r#"
            let a = i18n.t(lang, "site-title");
            let b = ctx.i18n.t_args(page.lang, "apps-count", &args(&[("n", f(1, 2))]));
            let c = i18n.attr(lang, "lang-switch", "aria-label");
            let d = i18n.t(lang, key);
            {{ i18n.t(lang, "group-apps") }}
            fn t(&self, lang: &str, id: &str) {}
        "#;
        let uses = used_keys(code);
        assert_eq!(
            uses[..3],
            [
                KeyUse::Literal("site-title".into()),
                KeyUse::Dynamic(code.find(".t(lang, key)").unwrap()),
                KeyUse::Literal("group-apps".into()),
            ]
        );
        assert_eq!(uses[3], KeyUse::Literal("apps-count".into()));
        assert_eq!(uses[4], KeyUse::Literal("lang-switch.aria-label".into()));
        assert_eq!(uses.len(), 5);
    }

    // The tests below run the § 6 checks on this repository's own locale
    // files. They live here because `qplat-web` owns the checks.
    // shortcut: move them to `crates/qdash/tests` once qdash embeds the files
    // (R0-09); the checks above stay here.

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap()
    }

    /// `(tag, [(file name, source)])` for each folder in `locales/`.
    fn locale_files() -> Vec<(String, Vec<(String, String)>)> {
        let mut langs = Vec::new();
        let mut dirs: Vec<_> = std::fs::read_dir(repo().join("locales"))
            .expect("locales/ exists")
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            let mut files: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.extension().is_some_and(|x| x == "ftl"))
                .collect();
            files.sort();
            let tag = dir.file_name().unwrap().to_string_lossy().into_owned();
            let sources = files
                .iter()
                .map(|f| {
                    let name = f.file_name().unwrap().to_string_lossy().into_owned();
                    (name, std::fs::read_to_string(f).unwrap())
                })
                .collect();
            langs.push((tag, sources));
        }
        langs
    }

    fn repo_i18n() -> I18n {
        let langs = locale_files();
        let files: Vec<(&str, &str)> = langs
            .iter()
            .flat_map(|(tag, files)| {
                files
                    .iter()
                    .map(move |(_, src)| (tag.as_str(), src.as_str()))
            })
            .collect();
        I18n::new(&files, "vi").unwrap_or_else(|e| panic!("locale files do not load:\n{e}"))
    }

    /// Every variable code may pass, with values that reach every plural
    /// and selector branch. Index `k` of each list forms the k-th argument set.
    fn variable_table() -> Vec<FluentArgs<'static>> {
        let numbers: [f64; 6] = [0.0, 1.0, 2.0, 21.0, 1_234.5, 152_500_000.0];
        let agos = [
            "0 giây trước",
            "1 minute ago",
            "8 ngày trước",
            "8 days ago",
            "in 3 hours",
            "x",
        ];
        // Selector keys (`period`, `prefix`, `leap`) cycle through every
        // branch; ready strings (`time`, `names`, …) are passed as text.
        let periods = ["morning", "noon", "afternoon", "evening", "x", "morning"];
        let prefixes = ["mung", "ngay", "mung", "ngay", "x", "ngay"];
        let leaps = ["no", "yes", "no", "yes", "x", "no"];
        let texts = ["Phim", "Ảnh, Nhạc", "17:34", "Bính Ngọ", "{names}", "x"];
        (0..numbers.len())
            .map(|k| {
                let mut args = FluentArgs::new();
                args.set("count", numbers[k]);
                args.set("amount", numbers[k]);
                args.set("ago", agos[k]);
                for key in ["up", "total", "n", "ms", "s", "day", "month"] {
                    args.set(key, numbers[k]);
                }
                for key in [
                    "time", "hh", "names", "year", "label", "name", "version", "first", "second",
                    "place", "down", "slow", "date", "from", "to", "high", "low", "sign",
                ] {
                    args.set(key, texts[k]);
                }
                args.set("period", periods[k]);
                args.set("prefix", prefixes[k]);
                args.set("leap", leaps[k]);
                args
            })
            .collect()
    }

    #[test]
    fn vi_and_en_have_the_same_keys() {
        let langs = locale_files();
        let mut sets = Vec::new();
        let mut problems = Vec::new();
        for (tag, files) in &langs {
            assert!(!files.is_empty(), "locales/{tag}/ has no .ftl file");
            let sources: Vec<&str> = files.iter().map(|(_, s)| s.as_str()).collect();
            match key_set(&sources) {
                Ok(keys) => sets.push((tag.as_str(), keys)),
                Err(e) => problems.extend(e.into_iter().map(|p| format!("{tag}: {p}"))),
            }
        }
        let tags: Vec<&str> = langs.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(
            tags,
            ["en", "vi"],
            "expected exactly locales/en and locales/vi"
        );
        if let [(a, ka), (b, kb)] = &sets[..] {
            problems.extend(compare_keys((a, ka), (b, kb)));
        }
        assert!(
            problems.is_empty(),
            "locale files differ:\n  {}",
            problems.join("\n  ")
        );
    }

    #[test]
    fn every_message_formats_in_both_languages() {
        let i18n = repo_i18n();
        let mut problems = Vec::new();
        for args in variable_table() {
            problems.extend(i18n.check_all(&args));
        }
        problems.dedup();
        assert!(
            problems.is_empty(),
            "messages with errors:\n  {}",
            problems.join("\n  ")
        );
    }

    fn collect(dir: &Path, ext: &str, skip: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path == skip || path.ends_with("target") {
                continue;
            }
            if path.is_dir() {
                collect(&path, ext, skip, out);
            } else if path.extension().is_some_and(|x| x == ext) {
                out.push(path);
            }
        }
    }

    #[test]
    fn every_used_key_exists_in_vi() {
        let root = repo();
        let mut files = Vec::new();
        // The facade's own crate is skipped: its tests use made-up keys.
        let own = Path::new(env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap();
        collect(&root.join("crates"), "rs", &own, &mut files);
        collect(&root.join("web/templates"), "html", &own, &mut files);
        let i18n = repo_i18n();
        let vi = i18n.keys("vi").unwrap();
        let mut used = BTreeSet::new();
        let mut problems = Vec::new();
        for file in &files {
            let source = std::fs::read_to_string(file).unwrap();
            for key in used_keys(&source) {
                match key {
                    KeyUse::Literal(k) if vi.contains(&k) => {
                        used.insert(k);
                    }
                    KeyUse::Literal(k) => {
                        problems.push(format!("{}: `{k}` is not in vi", file.display()))
                    }
                    KeyUse::Dynamic(at) => problems.push(format!(
                        "{} byte {at}: key is not a string literal",
                        file.display()
                    )),
                }
            }
        }
        assert!(
            problems.is_empty(),
            "keys used in code:\n  {}",
            problems.join("\n  ")
        );
        let unused: Vec<_> = vi
            .iter()
            .filter(|k| !k.starts_with('-') && !used.contains(*k))
            .collect();
        // Reported, not failed: R0-09 wires the first keys into pages.
        if !unused.is_empty() {
            eprintln!(
                "note: {} keys not used in code yet: {unused:?}",
                unused.len()
            );
        }
    }

    #[test]
    fn no_output_contains_isolation_marks() {
        let i18n = repo_i18n();
        for args in variable_table() {
            for lang in ["vi", "en"] {
                for key in i18n
                    .keys(lang)
                    .unwrap()
                    .iter()
                    .filter(|k| !k.starts_with('-'))
                {
                    let out = match key.split_once('.') {
                        Some((id, attr)) => i18n.attr_args(lang, id, attr, &args),
                        None => i18n.t_args(lang, key, &args),
                    };
                    assert!(
                        !out.contains(['\u{2068}', '\u{2069}']),
                        "{lang} `{key}`: {out:?}"
                    );
                    assert!(!out.contains('⟦'), "{lang} `{key}`: {out:?}");
                }
            }
        }
        // The second half of § 6 test 4 (both pages show every card name of
        // the example config) lives in `crates/qdash/tests/pages.rs`.
    }
}
