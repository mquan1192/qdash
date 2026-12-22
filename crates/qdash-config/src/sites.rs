//! The host's site list and its environment (T-102, the web host's site
//! contract): merged into the apps of a loaded config.
//!
//! - The list is a JSON file named by `sites_file` (`version: 1`, `sites[]`
//!   with `id`, `name`, `description`, `icon`, `url`, `access`), written by
//!   the host's own tooling. It is read at start and on every config reload.
//! - `QHOME_URL_<ID>` and `QHOME_LOCAL_<ID>` come from the process
//!   environment (the unit's `EnvironmentFile`); `<ID>` is the site id in
//!   upper case with `-` as `_`.
//!
//! An app names its site with `site = "khk"`. Its link is
//! `QHOME_URL_<ID>`, else the list's `url`, else its own `href`; it keeps its
//! names, hints and icon. When the link comes from the list or the
//! environment, the health check asks that site's `/healthz` (every site on
//! the host answers it). A public site that no app names is added to the
//! own-apps group under its own name. With `QHOME_LOCAL_<ID>` set, the check
//! asks `<local>/healthz` instead: a [`LocalProbe`], which is never shown,
//! served, logged or put into the config.
//!
//! Everything here is fail-soft: a missing, unreadable or invalid file, an
//! unknown version, a bad entry or a bad variable is a warning, and the apps
//! of the config stay as they are. Only `https://` site addresses are used.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::path::Path;

use serde::Deserialize;
use toml::Spanned;

use crate::model::{App, AppKind, Check, Config, Listed, Text};
use crate::validate::https_origin;

/// The list format this build reads.
pub const VERSION: u64 = 1;
/// A larger file is not read (the real list is a few hundred bytes).
pub const MAX_BYTES: u64 = 256 * 1024;
/// Prefix of the public address variables.
pub const URL_PREFIX: &str = "QHOME_URL_";
/// Prefix of the local address variables.
pub const LOCAL_PREFIX: &str = "QHOME_LOCAL_";
/// Embedded icon of an added site whose `icon` has no drawing here.
pub const GENERIC_ICON: &str = "app";

/// One entry of the list, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub id: String,
    pub name: String,
    /// Vietnamese.
    pub description: String,
    pub icon: String,
    /// `https://` only.
    pub url: String,
    /// Behind a sign-in.
    pub access: bool,
    /// Drawn as a tile when no app names it.
    pub public: bool,
}

#[derive(Deserialize)]
struct RawSite {
    id: String,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    icon: String,
    url: String,
    #[serde(default)]
    access: bool,
    #[serde(default = "yes")]
    public: bool,
}

fn yes() -> bool {
    true
}

/// Reads the list at `path`: the sites and a warning per skipped entry.
/// `Err` is one warning for the file as a whole (missing, unreadable, too
/// large, not JSON, unknown version): the configured apps then stay.
pub fn read(path: &Path) -> Result<(Vec<Site>, Vec<String>), String> {
    let name = path.display().to_string();
    let whole = |why: String| format!("site list {name}: {why}; the configured apps stay");
    let meta = std::fs::metadata(path).map_err(|e| whole(format!("cannot read it ({e})")))?;
    if meta.len() > MAX_BYTES {
        return Err(whole(format!("larger than {MAX_BYTES} bytes")));
    }
    let text = std::fs::read_to_string(path).map_err(|e| whole(format!("cannot read it ({e})")))?;
    parse(&text, &name)
}

/// Parses the text of a list; `file` names it in warnings. Same answer as
/// [`read`].
pub fn parse(text: &str, file: &str) -> Result<(Vec<Site>, Vec<String>), String> {
    let whole = |why: String| format!("site list {file}: {why}; the configured apps stay");
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| whole(format!("not valid JSON ({e})")))?;
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(VERSION) => {}
        Some(v) => {
            return Err(whole(format!(
                "version {v} is not known (this build reads {VERSION})"
            )));
        }
        None => return Err(whole("no `version` number".to_owned())),
    }
    let Some(entries) = value.get("sites").and_then(serde_json::Value::as_array) else {
        return Err(whole("no `sites` list".to_owned()));
    };
    let mut sites: Vec<Site> = Vec::new();
    let mut warnings = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        let raw = match RawSite::deserialize(entry) {
            Ok(raw) => raw,
            Err(e) => {
                warnings.push(format!("site list {file}: entry {i} skipped ({e})"));
                continue;
            }
        };
        let what = format!("site list {file}: site {:?}", raw.id);
        if !valid_id(&raw.id) {
            warnings.push(format!(
                "{what} skipped: not an id (lower-case letters, digits, dashes)"
            ));
        } else if raw.name.trim().is_empty() {
            warnings.push(format!("{what} skipped: no name"));
        } else if https_origin(&raw.url).is_none() {
            warnings.push(format!(
                "{what} skipped: its url is not an https:// address"
            ));
        } else if sites.iter().any(|s| s.id == raw.id) {
            warnings.push(format!("{what} skipped: listed twice"));
        } else {
            sites.push(Site {
                id: raw.id,
                name: raw.name.trim().to_owned(),
                description: raw.description.trim().to_owned(),
                icon: raw.icon,
                url: raw.url,
                access: raw.access,
                public: raw.public,
            });
        }
    }
    Ok((sites, warnings))
}

/// The id shape of the config file (`Ids::claim` in validation).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// `QHOME_URL_<ID>` and `QHOME_LOCAL_<ID>`, read once. `Debug` names the
/// variables only, never a value.
#[derive(Clone, Default)]
pub struct Env {
    vars: BTreeMap<String, String>,
}

impl fmt::Debug for Env {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.vars.keys()).finish()
    }
}

impl Env {
    /// The variables of this process.
    pub fn from_process() -> Self {
        Self::from_pairs(std::env::vars())
    }

    /// The variables among `pairs` (tests); other names are dropped.
    pub fn from_pairs<K: Into<String>, V: Into<String>>(
        pairs: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        let vars = pairs
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .filter(|(k, _)| k.starts_with(URL_PREFIX) || k.starts_with(LOCAL_PREFIX))
            .collect();
        Self { vars }
    }

    fn get(&self, prefix: &str, id: &str) -> Option<(String, &str)> {
        let key = format!("{prefix}{}", env_id(id));
        let value = self.vars.get(&key)?.trim();
        (!value.is_empty()).then_some((key, value))
    }
}

/// `<ID>` of the variables: upper case, `-` → `_`.
pub fn env_id(id: &str) -> String {
    id.to_ascii_uppercase().replace('-', "_")
}

/// The health check of one app goes to a local address. `Debug` hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct LocalProbe {
    /// The app id.
    pub app: String,
    url: String,
}

impl LocalProbe {
    /// `<local>/healthz`. Never put it into a page, an answer or a log line.
    pub fn url(&self) -> &str {
        &self.url
    }
}

impl fmt::Debug for LocalProbe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalProbe")
            .field("app", &self.app)
            .finish_non_exhaustive()
    }
}

/// A config with the site list merged in.
#[derive(Debug)]
pub struct Resolved {
    pub config: Config,
    /// Apps whose check asks a local address.
    pub probes: Vec<LocalProbe>,
    /// For the log; never names a local address.
    pub warnings: Vec<String>,
}

/// Merges the list (`None`: no `sites_file`, or it could not be read) and
/// the environment into a copy of `config`.
pub fn resolve(config: &Config, list: Option<&[Site]>, env: &Env) -> Resolved {
    let mut out = config.clone();
    let mut probes = Vec::new();
    let mut warnings = Vec::new();
    let sites = list.unwrap_or(&[]);
    let find = |id: &str| sites.iter().find(|s| s.id == id);

    for app in &mut out.apps {
        let Some(site) = app.site.as_ref().map(|s| s.get_ref().clone()) else {
            continue;
        };
        let entry = find(&site);
        if list.is_some() && entry.is_none() && env.get(URL_PREFIX, &site).is_none() {
            warnings.push(format!(
                "app `{}` names site `{site}`, which the site list does not have; it keeps its own link",
                app.id.get_ref()
            ));
        }
        if let Some(link) = link(env, &site, entry, &mut warnings) {
            app.href = Spanned::new(0..0, link.clone());
            app.check.get_or_insert_with(Check::default).url =
                Some(Spanned::new(0..0, healthz(&link)));
        }
        app.listed.access = entry.is_some_and(|e| e.access);
        if let Some(url) = local(env, &site, &mut warnings) {
            probes.push(LocalProbe {
                app: app.id.get_ref().clone(),
                url,
            });
        }
    }

    let named: HashSet<String> = config
        .apps
        .iter()
        .filter_map(|a| a.site.as_ref().map(|s| s.get_ref().clone()))
        .collect();
    let mut taken = ids(config);
    let own = crate::validate::canonical_origin(config.public_origin.get_ref());
    let mut added = Vec::new();
    for site in sites.iter().filter(|s| s.public && !named.contains(&s.id)) {
        let Some(link) = link(env, &site.id, Some(site), &mut warnings) else {
            continue;
        };
        if own.is_some() && crate::validate::canonical_origin(&link) == own {
            continue; // this page itself
        }
        if !taken.insert(site.id.clone()) {
            warnings.push(format!(
                "site `{}` of the site list is not shown: the config already uses that id",
                site.id
            ));
            continue;
        }
        let address = address(&link);
        let about = if site.description.is_empty() {
            address.clone()
        } else {
            site.description.clone()
        };
        let app = App {
            id: Spanned::new(0..0, site.id.clone()),
            kind: AppKind::Own,
            name: Spanned::new(0..0, Text::new(site.name.clone(), Some(site.name.clone()))),
            subtitle: Spanned::new(0..0, Text::new(about, Some(address))),
            hint: None,
            about: None,
            href: Spanned::new(0..0, link.clone()),
            icon: Spanned::new(0..0, icon(&site.icon).to_owned()),
            check: Some(Check {
                url: Some(Spanned::new(0..0, healthz(&link))),
                ..Check::default()
            }),
            tip: None,
            site: Some(Spanned::new(0..0, site.id.clone())),
            listed: Listed {
                access: site.access,
                added: true,
            },
        };
        if let Some(url) = local(env, &site.id, &mut warnings) {
            probes.push(LocalProbe {
                app: site.id.clone(),
                url,
            });
        }
        added.push(app);
    }
    // After the last own app, so the about box lists the groups in order.
    let at = out
        .apps
        .iter()
        .rposition(|a| a.kind == AppKind::Own)
        .map_or(0, |i| i + 1);
    out.apps.splice(at..at, added);

    Resolved {
        config: out,
        probes,
        warnings,
    }
}

/// The public link: `QHOME_URL_<ID>`, else the list's `url`.
fn link(env: &Env, id: &str, entry: Option<&Site>, warnings: &mut Vec<String>) -> Option<String> {
    if let Some((key, value)) = env.get(URL_PREFIX, id) {
        if https_origin(value).is_some() {
            return Some(value.to_owned());
        }
        warnings.push(format!("{key} is not an https:// address; ignored"));
    }
    entry.map(|e| e.url.clone())
}

/// `<QHOME_LOCAL_<ID>>/healthz`, when the variable is a plain address.
fn local(env: &Env, id: &str, warnings: &mut Vec<String>) -> Option<String> {
    let (key, value) = env.get(LOCAL_PREFIX, id)?;
    let rest = value
        .strip_prefix("http://")
        .or_else(|| value.strip_prefix("https://"));
    let ok = rest.is_some_and(|r| {
        let authority = r.split('/').next().unwrap_or("");
        !authority.is_empty()
            && !authority.contains('@')
            && !value.chars().any(|c| c.is_whitespace() || c.is_control())
            && !value.contains(['?', '#'])
    });
    if !ok {
        warnings.push(format!(
            "{key} is not an http:// or https:// address; the check uses the public address"
        ));
        return None;
    }
    Some(healthz(value))
}

fn healthz(base: &str) -> String {
    format!("{}/healthz", base.trim_end_matches('/'))
}

/// `qlaw.qhome.cloud` of `https://qlaw.qhome.cloud/`.
fn address(url: &str) -> String {
    url.trim_start_matches("https://")
        .trim_end_matches('/')
        .to_owned()
}

/// The embedded icon for a list `icon` name.
pub fn icon(name: &str) -> &'static str {
    match name {
        "scale" => "qlaw",
        "yin-yang" => "qmystic",
        "chart" => "qstock",
        "heart" => "qhealth",
        _ => GENERIC_ICON,
    }
}

/// Every id the config uses (page element ids are built from them).
fn ids(config: &Config) -> HashSet<String> {
    let mut ids: HashSet<String> = HashSet::new();
    ids.extend(config.apps.iter().map(|a| a.id.get_ref().clone()));
    ids.extend(config.site.search.iter().map(|s| s.id.get_ref().clone()));
    for group in &config.bookmarks {
        ids.insert(group.id.get_ref().clone());
        ids.extend(group.links.iter().map(|l| l.id.get_ref().clone()));
    }
    ids.extend(config.embeds.iter().map(|e| e.id.get_ref().clone()));
    ids.extend(config.occasions.iter().map(|o| o.id.get_ref().clone()));
    ids
}
