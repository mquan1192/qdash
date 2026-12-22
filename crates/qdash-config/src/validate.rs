//! Pass 2: checks over the parsed model that serde cannot express. Every
//! problem is collected in one run, each pointing into the file through the
//! `Spanned` fields (RQ-02 decision 3).

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::ops::Range;

use toml::Spanned;

use crate::model::{
    App, Calendar, Config, DayOff, Effect, Health, Mode, MonthDay, Occasion, Text, YearDay,
};
use crate::{Location, Problem, Severity};

/// Paths qdash answers itself (ARCHITECTURE-D0 § 3.1), by first segment.
const OWN_ROUTES: &[&str] = &[
    "en",
    "api",
    "assets",
    "healthz",
    "version",
    "sw.js",
    "favicon.ico",
    "favicon.svg",
    "apple-touch-icon.png",
    "manifest.webmanifest",
    "og.png",
    "robots.txt",
];

/// Collects problems and turns byte ranges into file positions.
pub(crate) struct Report<'a> {
    source: &'a str,
    file: &'a str,
    problems: Vec<(usize, Problem)>,
}

impl<'a> Report<'a> {
    pub(crate) fn new(source: &'a str, file: &'a str) -> Self {
        Self {
            source,
            file,
            problems: Vec::new(),
        }
    }

    pub(crate) fn push(
        &mut self,
        severity: Severity,
        span: Option<Range<usize>>,
        message: impl Into<String>,
        help: Option<String>,
    ) {
        // Defaults carry the empty span 0..0: they have no place in the file.
        let span = span.filter(|s| !(s.start == 0 && s.end == 0));
        let order = span.as_ref().map_or(0, |s| s.start);
        let location = span.map(|s| self.locate(s));
        self.problems.push((
            order,
            Problem::located(severity, message.into(), location, help),
        ));
    }

    fn error(&mut self, span: Range<usize>, message: impl Into<String>, help: Option<&str>) {
        self.push(
            Severity::Error,
            Some(span),
            message,
            help.map(str::to_owned),
        );
    }

    fn locate(&self, span: Range<usize>) -> Location {
        let src = self.source;
        let start = floor_char_boundary(src, span.start.min(src.len()));
        let end = floor_char_boundary(src, span.end.min(src.len())).max(start);
        let line_start = src[..start].rfind('\n').map_or(0, |i| i + 1);
        let line_end = src[start..].find('\n').map_or(src.len(), |i| start + i);
        let source_line = src[line_start..line_end].trim_end_matches('\r').to_owned();
        let column = src[line_start..start].chars().count() + 1;
        let width = src[start..end.min(line_end)]
            .trim_end_matches('\r')
            .chars()
            .count()
            .max(1);
        Location {
            file: self.file.to_owned(),
            line: src[..start].matches('\n').count() + 1,
            column,
            source_line,
            width,
        }
    }

    /// Problems in file order (problems without a position first).
    pub(crate) fn finish(mut self) -> Vec<Problem> {
        self.problems.sort_by_key(|(order, _)| *order);
        self.problems.into_iter().map(|(_, p)| p).collect()
    }
}

fn floor_char_boundary(s: &str, mut i: usize) -> usize {
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Runs every pass-2 check.
pub(crate) fn validate(cfg: &Config, r: &mut Report<'_>) {
    let mut ids = Ids::default();

    if cfg.listen.get_ref().parse::<SocketAddr>().is_err() {
        r.error(
            cfg.listen.span(),
            format!(
                "`listen` is not an address and port: {:?}",
                cfg.listen.get_ref()
            ),
            Some("write an IP address and a port, like \"127.0.0.1:8080\""),
        );
    }
    check_public_origin(cfg, r);
    if parse_utc_offset(cfg.utc_offset.get_ref()).is_none() {
        r.error(
            cfg.utc_offset.span(),
            format!(
                "`utc_offset` is not a UTC offset: {:?}",
                cfg.utc_offset.get_ref()
            ),
            Some("write a sign, hours and minutes, like \"+07:00\""),
        );
    }
    for proxy in &cfg.trusted_proxies {
        if proxy.get_ref().parse::<IpAddr>().is_err() {
            r.error(
                proxy.span(),
                format!("trusted proxy {:?} is not an IP address", proxy.get_ref()),
                Some("write one address per entry, like \"127.0.0.1\""),
            );
        }
    }
    check_reserved_prefixes(cfg, r);

    check_text(r, "place.name", &cfg.place.name);
    let lat = *cfg.place.lat.get_ref();
    if !(-90.0..=90.0).contains(&lat) {
        r.error(
            cfg.place.lat.span(),
            format!("`place.lat` {lat} is outside -90..90"),
            None,
        );
    }
    let lon = *cfg.place.lon.get_ref();
    if !(-180.0..=180.0).contains(&lon) {
        r.error(
            cfg.place.lon.span(),
            format!("`place.lon` {lon} is outside -180..180"),
            None,
        );
    }

    check_health(r, "[health]", &cfg.health);

    if let Some(repo) = &cfg.site.repo {
        check_https(r, "`site.repo`", repo);
    }
    for engine in &cfg.site.search {
        ids.claim(r, &engine.id);
        let what = format!("search engine `{}`", engine.id.get_ref());
        check_text(r, &format!("{what}: `name`"), &engine.name);
        check_https(r, &format!("{what}: `action`"), &engine.action);
    }
    if let Some(donate) = &cfg.site.donate {
        check_https(r, "`site.donate.qr`", &donate.qr);
        if let Some(beer) = &donate.beer {
            check_https(r, "`site.donate.beer`", beer);
        }
    }

    for (id, source) in cfg.sources.iter() {
        let what = format!("source `{id}`");
        if *source.mode.get_ref() == Mode::Feed {
            r.error(
                source.mode.span(),
                format!("{what}: mode \"feed\" ended with qdash 1.4.0"),
                Some("qdash reads every source itself: use mode = \"native\" and see config/example/qdash.toml"),
            );
        } else {
            check_addresses(r, id, &what, source);
        }
        check_credits(r, id, &what, source);
        if let Some(refresh) = &source.refresh_s {
            check_positive(r, &format!("{what}: `refresh_s`"), refresh);
        }
        if let (Some(stale), Some(expire)) = (&source.stale_after_s, &source.expire_after_s)
            && stale.get_ref() >= expire.get_ref()
        {
            r.error(
                stale.span(),
                format!(
                    "{what}: `stale_after_s` ({}) must be shorter than `expire_after_s` ({})",
                    stale.get_ref(),
                    expire.get_ref()
                ),
                None,
            );
        }
    }

    if let Some(file) = &cfg.sites_file
        && !file.get_ref().starts_with('/')
    {
        r.error(
            file.span(),
            format!("`sites_file` is not an absolute path: {:?}", file.get_ref()),
            Some("write the full path, like \"/etc/qhome/sites.json\""),
        );
    }
    let mut sites: HashMap<&str, &str> = HashMap::new();
    for app in &cfg.apps {
        ids.claim(r, &app.id);
        check_app(r, &cfg.health, app);
        let Some(site) = &app.site else {
            continue;
        };
        if !crate::sites::valid_id(site.get_ref()) {
            r.error(
                site.span(),
                format!(
                    "app `{}`: site {:?} is not a site id",
                    app.id.get_ref(),
                    site.get_ref()
                ),
                Some("use the id of the site list, like \"khk\""),
            );
        } else if let Some(first) = sites.insert(site.get_ref(), app.id.get_ref()) {
            r.error(
                site.span(),
                format!(
                    "app `{}`: site `{}` is already named by app `{first}`",
                    app.id.get_ref(),
                    site.get_ref()
                ),
                Some("one app per site"),
            );
        }
    }

    for group in &cfg.bookmarks {
        ids.claim(r, &group.id);
        let what = format!("bookmark category `{}`", group.id.get_ref());
        check_text(r, &format!("{what}: `title`"), &group.title);
        if group.links.is_empty() {
            r.push(
                Severity::Warning,
                Some(group.id.span()),
                format!("{what} has no links and is not shown"),
                Some("add [[bookmarks.links]] entries below it, or remove it".to_owned()),
            );
        }
        for link in &group.links {
            ids.claim(r, &link.id);
            let what = format!("link `{}`", link.id.get_ref());
            check_text(r, &format!("{what}: `name`"), &link.name);
            check_https(r, &format!("{what}: `href`"), &link.href);
            if let Some(icon) = &link.icon {
                check_icon(r, &what, icon);
            }
            if let Some(about) = &link.about {
                check_text(r, &format!("{what}: `about`"), about);
            }
        }
    }

    if let Some(dd) = &cfg.dudinh {
        check_text(r, "[dudinh]: `name`", &dd.name);
        check_https(r, "[dudinh]: `href`", &dd.href);
        if let Some(icon) = &dd.icon {
            check_icon(r, "[dudinh]", icon);
        }
        if let Some(about) = &dd.about {
            check_text(r, "[dudinh]: `about`", about);
        }
    }

    let own_origin = canonical_origin(cfg.public_origin.get_ref());
    for embed in &cfg.embeds {
        ids.claim(r, &embed.id);
        let what = format!("embed `{}`", embed.id.get_ref());
        check_text(r, &format!("{what}: `title`"), &embed.title);
        if embed.below.len() > crate::model::EMBED_BELOW_MAX {
            r.error(
                embed.below[crate::model::EMBED_BELOW_MAX].span(),
                format!(
                    "{what}: `below` stacks at most {} frames",
                    crate::model::EMBED_BELOW_MAX
                ),
                None,
            );
        }
        for (i, src) in embed.frames().enumerate() {
            let key = if i == 0 { "`src`" } else { "`below`" };
            check_frame(r, &format!("{what}: {key}"), src, own_origin.as_deref());
        }
        check_https(r, &format!("{what}: `href`"), &embed.href);
        if let Some(about) = &embed.about {
            check_text(r, &format!("{what}: `about`"), about);
        }
    }

    for occasion in &cfg.occasions {
        ids.claim(r, &occasion.id);
        check_occasion(r, occasion);
    }
    for day in &cfg.days_off {
        check_day_off(r, day);
    }
    check_scene(r, &cfg.scene);
    let idle = *cfg.idle.after_min.get_ref();
    if idle > IDLE_MAX_MIN {
        r.error(
            cfg.idle.after_min.span(),
            format!("`idle.after_min` {idle} is more than {IDLE_MAX_MIN} minutes (a day)"),
            Some("write the minutes without input before the page rests; 0 never rests"),
        );
    }
}

/// Bounds of `[scene] life_gap_s`: the shortest gap keeps the animations
/// occasional, the longest is an hour.
pub const LIFE_GAP_MIN_S: u32 = 30;
pub const LIFE_GAP_MAX_S: u32 = 3600;
/// Longest `[idle] after_min`.
pub const IDLE_MAX_MIN: u32 = 1440;
/// Longest occasion greeting, in characters, per language.
pub const GREETING_MAX_CHARS: usize = 60;

fn check_scene(r: &mut Report<'_>, scene: &crate::model::Scene) {
    for (i, landmark) in scene.landmarks.iter().enumerate() {
        if scene.landmarks[..i]
            .iter()
            .any(|l| l.get_ref() == landmark.get_ref())
        {
            r.error(
                landmark.span(),
                format!(
                    "`scene.landmarks` lists `{}` twice",
                    landmark.get_ref().id()
                ),
                Some("each landmark is drawn once; remove the second one"),
            );
        }
    }
    let help = Some(
        "write the shortest and the longest gap, like [60, 180]; `life = false` turns the animations off",
    );
    match scene.life_gap_s.get_ref().as_slice() {
        &[low, high] => {
            if low < LIFE_GAP_MIN_S || high > LIFE_GAP_MAX_S || low > high {
                r.error(
                    scene.life_gap_s.span(),
                    format!("`scene.life_gap_s` [{low}, {high}] is not a range of seconds from {LIFE_GAP_MIN_S} to {LIFE_GAP_MAX_S}"),
                    help,
                );
            }
        }
        other => r.error(
            scene.life_gap_s.span(),
            format!(
                "`scene.life_gap_s` has {} numbers; it takes two, the shortest and the longest gap",
                other.len()
            ),
            help,
        ),
    }
}

/// Credits of one source: `https://` links, known parts, one entry per part.
fn check_credits(r: &mut Report<'_>, id: &str, what: &str, source: &crate::model::Source) {
    let parts = crate::model::Sources::parts(id);
    let mut seen: Vec<Option<&str>> = Vec::new();
    for credit in &source.credit {
        let part = credit.part.as_ref().map(|p| p.get_ref().as_str());
        let label = match part {
            Some(p) => format!("{what}: credit `{p}`"),
            None => format!("{what}: credit"),
        };
        check_text(r, &format!("{label}: `name`"), &credit.name);
        check_https(r, &format!("{label}: `href`"), &credit.href);
        if let Some(p) = &credit.part
            && !parts.contains(&p.get_ref().as_str())
        {
            let help = if parts.is_empty() {
                "this source has no parts; leave `part` out".to_owned()
            } else {
                format!("known parts: {}", parts.join(", "))
            };
            r.push(
                Severity::Error,
                Some(p.span()),
                format!("{label}: unknown part"),
                Some(help),
            );
        }
        if seen.contains(&part) {
            let span = credit
                .part
                .as_ref()
                .map_or_else(|| credit.name.span(), |p| p.span());
            r.error(span, format!("{label}: given twice"), None);
        }
        seen.push(part);
    }
}

/// `url`, `urls` and `user_agent` of one source.
fn check_addresses(r: &mut Report<'_>, id: &str, what: &str, source: &crate::model::Source) {
    let needs_url = matches!(id, "almanac" | "dudinh");
    let names = crate::model::Sources::upstreams(id);
    match &source.url {
        Some(url) if needs_url => check_https(r, &format!("{what}: `url`"), url),
        Some(url) => {
            let help = if names.is_empty() {
                "remove it: this source is computed and reads no address".to_owned()
            } else {
                format!(
                    "remove it; to replace a built-in address, write urls = {{ {} = \"https://…\" }}",
                    names[0]
                )
            };
            r.push(
                Severity::Error,
                Some(url.span()),
                format!("{what}: `url` is not used by this source"),
                Some(help),
            );
        }
        None if needs_url => r.error(
            source.mode.span(),
            format!("{what}: `url` is missing"),
            None,
        ),
        None => {}
    }
    for (name, url) in &source.urls {
        if names.contains(&name.as_str()) {
            check_https(r, &format!("{what}: `urls.{name}`"), url);
        } else {
            let help = if names.is_empty() {
                "this source has no named addresses".to_owned()
            } else {
                format!("known names: {}", names.join(", "))
            };
            r.push(
                Severity::Error,
                Some(url.span()),
                format!("{what}: `urls.{name}` is not an address of this source"),
                Some(help),
            );
        }
    }
    if let Some(agent) = &source.user_agent {
        let text = agent.get_ref();
        if text.trim().is_empty()
            || text.len() > 200
            || !text.bytes().all(|b| (0x20..0x7f).contains(&b))
        {
            r.error(
                agent.span(),
                format!("{what}: `user_agent` must be 1 to 200 plain ASCII characters"),
                None,
            );
        }
    }
}

/// `[[days_off]]`: real dates in order, at most 15 days, a name.
fn check_day_off(r: &mut Report<'_>, d: &DayOff) {
    check_text(r, "day off: `name`", &d.name);
    let Some((start, end)) = d.dates() else {
        r.error(
            d.start.span(),
            "day off: `start` or `end` is not a date".to_owned(),
            Some("write year, month and day, like \"2027-02-04\""),
        );
        return;
    };
    let days = day_number(end) - day_number(start) + 1;
    if !(1..=DayOff::MAX_DAYS).contains(&days) {
        r.error(
            d.end.as_ref().unwrap_or(&d.start).span(),
            format!(
                "day off: `end` must be `start` or later, at most {} days in all",
                DayOff::MAX_DAYS
            ),
            None,
        );
    }
}

/// Days since a fixed origin (proleptic Gregorian).
fn day_number((y, m, d): YearDay) -> i64 {
    let (y, m, d) = (i64::from(y), i64::from(m), i64::from(d));
    let (y, m) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
    365 * y + y / 4 - y / 100 + y / 400 + (153 * (m - 3) + 2) / 5 + d
}

/// Every id in one namespace: they become DOM ids, `/api/status` keys and
/// storage keys.
#[derive(Default)]
struct Ids {
    seen: HashMap<String, usize>,
}

impl Ids {
    fn claim(&mut self, r: &mut Report<'_>, id: &Spanned<String>) {
        let text = id.get_ref();
        let valid = !text.is_empty()
            && text.len() <= 40
            && text.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            && text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !valid {
            r.error(
                id.span(),
                format!("id {text:?} is not a valid id"),
                Some("use 1 to 40 lower-case letters, digits and dashes, like \"rain-map\""),
            );
            return;
        }
        if let Some(&first) = self.seen.get(text) {
            let line = r.locate(first..first + 1).line;
            r.push(
                Severity::Error,
                Some(id.span()),
                format!("duplicate id `{text}`"),
                Some(format!(
                    "first used on line {line}; ids must be unique in the whole file"
                )),
            );
        } else {
            self.seen.insert(text.clone(), id.span().start);
        }
    }
}

fn check_public_origin(cfg: &Config, r: &mut Report<'_>) {
    let value = cfg.public_origin.get_ref();
    if https_origin(value) != Some(value.as_str()) {
        r.error(
            cfg.public_origin.span(),
            format!("`public_origin` must be an https:// origin without a path: {value:?}"),
            Some("write only the scheme and the host, like \"https://qhome.cloud\""),
        );
    }
}

fn check_reserved_prefixes(cfg: &Config, r: &mut Report<'_>) {
    let mut seen: Vec<&str> = Vec::new();
    for prefix in &cfg.reserved_prefixes {
        let p = prefix.get_ref().as_str();
        let rest = p.strip_prefix('/').unwrap_or("");
        let valid = !rest.is_empty()
            && !rest.ends_with('/')
            && rest.split('/').all(|seg| {
                !seg.is_empty()
                    && seg
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-._~".contains(c))
            });
        if !p.starts_with('/') || !valid {
            r.error(
                prefix.span(),
                format!("reserved prefix {p:?} is not a path prefix"),
                Some("start with a slash and end without one, like \"/khk\""),
            );
            continue;
        }
        let first = rest.split('/').next().unwrap_or("");
        if OWN_ROUTES.contains(&first) {
            r.error(
                prefix.span(),
                format!("reserved prefix {p:?} covers qdash's own route `/{first}`"),
                Some("a reserved prefix may only name another app's path"),
            );
        }
        if seen.contains(&p) {
            r.error(
                prefix.span(),
                format!("reserved prefix {p:?} is listed twice"),
                None,
            );
        }
        seen.push(p);
    }
}

fn check_health(r: &mut Report<'_>, what: &str, h: &Health) {
    check_positive(r, &format!("{what}: `interval_s`"), &h.interval_s);
    check_positive(r, &format!("{what}: `timeout_ms`"), &h.timeout_ms);
    check_timing(
        r,
        what,
        (*h.interval_s.get_ref(), None),
        (*h.timeout_ms.get_ref(), h.timeout_ms.span()),
        (*h.slow_ms.get_ref(), h.slow_ms.span()),
    );
}

/// `timeout < interval` and `slow < timeout` (slow 0 = off). `interval` has a
/// span only when the value under check set it.
fn check_timing(
    r: &mut Report<'_>,
    what: &str,
    interval: (u32, Option<Range<usize>>),
    timeout: (u32, Range<usize>),
    slow: (u32, Range<usize>),
) {
    let interval_ms = u64::from(interval.0) * 1000;
    if interval.0 > 0 && u64::from(timeout.0) >= interval_ms {
        let span = interval
            .1
            .filter(|_| timeout.1 == (0..0))
            .unwrap_or(timeout.1);
        r.error(
            span,
            format!(
                "{what}: health timeout ({} ms) must be shorter than the interval ({} s)",
                timeout.0, interval.0
            ),
            Some("a check must end before the next one starts; the defaults are 5000 ms and 60 s"),
        );
    }
    if slow.0 > 0 && slow.0 >= timeout.0 {
        r.error(
            slow.1,
            format!(
                "{what}: `slow_ms` ({}) must be shorter than the timeout ({} ms)",
                slow.0, timeout.0
            ),
            Some("set `slow_ms = 0` to turn \"slow\" off"),
        );
    }
}

fn check_positive(r: &mut Report<'_>, what: &str, value: &Spanned<u32>) {
    if *value.get_ref() == 0 {
        r.error(value.span(), format!("{what} must be greater than 0"), None);
    }
}

fn check_app(r: &mut Report<'_>, defaults: &Health, app: &App) {
    let what = format!("app `{}`", app.id.get_ref());
    check_text(r, &format!("{what}: `name`"), &app.name);
    check_text(r, &format!("{what}: `subtitle`"), &app.subtitle);
    if let Some(hint) = &app.hint {
        check_text(r, &format!("{what}: `hint`"), hint);
    }
    if let Some(about) = &app.about {
        check_text(r, &format!("{what}: `about`"), about);
    }
    check_https(r, &format!("{what}: `href`"), &app.href);
    check_icon(r, &what, &app.icon);
    if let Some(tip) = &app.tip {
        check_tip(r, &what, tip);
    }
    let Some(check) = &app.check else {
        return;
    };
    if let Some(url) = &check.url {
        check_https(r, &format!("{what}: `check.url`"), url);
    }
    if let Some(expect) = &check.expect {
        if expect.get_ref().is_empty() {
            r.error(
                expect.span(),
                format!("{what}: `check.expect` is empty"),
                Some("list the status codes that mean \"up\", like [200]"),
            );
        }
        for code in expect.get_ref() {
            if !(100..=599).contains(code) {
                r.error(
                    expect.span(),
                    format!("{what}: `check.expect` has {code}, which is not an HTTP status"),
                    None,
                );
            }
        }
    }
    for value in [&check.interval_s, &check.timeout_ms].into_iter().flatten() {
        check_positive(r, &format!("{what}: check"), value);
    }
    let interval = check
        .interval_s
        .as_ref()
        .map_or((*defaults.interval_s.get_ref(), None), |v| {
            (*v.get_ref(), Some(v.span()))
        });
    let timeout = check.timeout_ms.as_ref().unwrap_or(&defaults.timeout_ms);
    let slow = check.slow_ms.as_ref().unwrap_or(&defaults.slow_ms);
    // Only report what this app changed; the defaults are checked once.
    if check.interval_s.is_some() || check.timeout_ms.is_some() || check.slow_ms.is_some() {
        check_timing(
            r,
            &what,
            interval,
            (*timeout.get_ref(), timeout.span()),
            (*slow.get_ref(), slow.span()),
        );
    }
}

/// Most items in a tooltip's list: more would not fit a screen.
pub const TIP_MAX_ITEMS: usize = 10;

/// `[apps.tip]`: every text like the others, each within its line's room.
fn check_tip(r: &mut Report<'_>, what: &str, tip: &crate::model::Tip) {
    let what = format!("{what}: `tip`");
    check_sized(r, &format!("{what}.title"), &tip.title, 80);
    if let Some(lede) = &tip.lede {
        check_sized(r, &format!("{what}.lede"), lede, 240);
    }
    for (i, item) in tip.items.iter().enumerate() {
        let n = i + 1;
        check_sized(r, &format!("{what}.items[{n}].label"), &item.label, 30);
        check_sized(r, &format!("{what}.items[{n}].text"), &item.text, 120);
    }
    if tip.items.len() > TIP_MAX_ITEMS {
        r.error(
            tip.items[TIP_MAX_ITEMS].label.span(),
            format!(
                "{what}: {} items, more than {TIP_MAX_ITEMS}",
                tip.items.len()
            ),
            Some("the tooltip must fit a phone screen; keep the main items"),
        );
    }
    if let Some(note) = &tip.note {
        check_sized(r, &format!("{what}.note"), note, 160);
    }
}

/// A text (`check_text`) of at most `max` characters in each language.
fn check_sized(r: &mut Report<'_>, what: &str, text: &Spanned<Text>, max: usize) {
    check_text(r, what, text);
    let t = text.get_ref();
    for (lang, value) in [("vi", Some(t.vi())), ("en", t.en())] {
        let Some(value) = value else { continue };
        let chars = value.chars().count();
        if chars > max {
            r.error(
                text.span(),
                format!("{what}: the `{lang}` text has {chars} characters, more than {max}"),
                Some("the tooltip is a short summary; shorten it"),
            );
        }
    }
}

fn check_icon(r: &mut Report<'_>, what: &str, icon: &Spanned<String>) {
    let name = icon.get_ref();
    if name.contains("://") {
        check_https(r, &format!("{what}: `icon`"), icon);
        return;
    }
    // shortcut: names are checked for shape only. Check them against the icons
    // embedded in the binary once web/icons/ exists (R0-07, R0-09).
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !valid {
        r.error(
            icon.span(),
            format!("{what}: icon {name:?} is neither an icon name nor an https:// URL"),
            Some("name an embedded icon, like \"vaultwarden\", or give a full https:// URL"),
        );
    }
}

fn check_occasion(r: &mut Report<'_>, o: &Occasion) {
    let what = format!("occasion `{}`", o.id.get_ref());
    check_text(r, &format!("{what}: `name`"), &o.name);
    if let Some(greeting) = &o.greeting {
        check_greeting(r, &format!("{what}: `greeting`"), greeting);
    }
    if o.effect_lasts && !o.effect.is_some_and(Effect::falls) {
        r.error(
            o.id.span(),
            format!("{what}: `effect_lasts` needs an effect that falls"),
            Some("use `effect = \"snow\"`, \"petal\" or \"mai\", or remove `effect_lasts`"),
        );
    }
    let (calendar, day) = match (&o.solar, &o.lunar) {
        (Some(d), None) => (Calendar::Solar, d),
        (None, Some(d)) => (Calendar::Lunar, d),
        (Some(_), Some(l)) => {
            r.error(
                l.span(),
                format!("{what}: give `solar` or `lunar`, not both"),
                None,
            );
            return;
        }
        (None, None) => {
            r.error(
                o.id.span(),
                format!("{what}: no date"),
                Some("add `solar = \"MM-DD\"` or `lunar = \"MM-DD\"`"),
            );
            return;
        }
    };
    for (key, value) in [
        ("date", Some(day)),
        ("from", o.from.as_ref()),
        ("to", o.to.as_ref()),
    ] {
        let Some(value) = value else { continue };
        if !valid_month_day(calendar, value.get_ref()) {
            let (cal, help) = match calendar {
                Calendar::Solar => ("solar", "write month and day, like \"12-25\""),
                Calendar::Lunar => (
                    "lunar",
                    "write lunar month and day, like \"01-01\"; a lunar month has at most 30 days",
                ),
            };
            r.error(
                value.span(),
                format!("{what}: {:?} is not a {cal} {key}", value.get_ref()),
                Some(help),
            );
        }
    }
}

fn check_greeting(r: &mut Report<'_>, what: &str, greeting: &Spanned<Text>) {
    check_text(r, what, greeting);
    let text = greeting.get_ref();
    for (lang, value) in [("vi", Some(text.vi())), ("en", text.en())] {
        let Some(value) = value else { continue };
        let chars = value.chars().count();
        if chars > GREETING_MAX_CHARS {
            r.error(
                greeting.span(),
                format!(
                    "{what}: the `{lang}` text has {chars} characters, more than {GREETING_MAX_CHARS}"
                ),
                Some("the mascot says one short line; shorten it"),
            );
        }
    }
}

fn valid_month_day(calendar: Calendar, s: &str) -> bool {
    let Some(MonthDay { month, day }) = MonthDay::parse(s) else {
        return false;
    };
    let max = match (calendar, month) {
        (_, 0) | (_, 13..) => return false,
        (Calendar::Lunar, _) => 30,
        (Calendar::Solar, 2) => 29,
        (Calendar::Solar, 4 | 6 | 9 | 11) => 30,
        (Calendar::Solar, _) => 31,
    };
    (1..=max).contains(&day)
}

/// Vietnamese text must be present; a missing English text is a warning.
fn check_text(r: &mut Report<'_>, what: &str, text: &Spanned<Text>) {
    let t = text.get_ref();
    if t.vi().trim().is_empty() {
        r.error(
            text.span(),
            format!("{what}: the `vi` text is empty"),
            Some("Vietnamese is the reference language; every text needs it"),
        );
    }
    match t.en() {
        None => r.push(
            Severity::Warning,
            Some(text.span()),
            format!("{what}: no `en` text; the English page shows the Vietnamese one"),
            Some("add en = \"...\" to the table".to_owned()),
        ),
        Some(en) if en.trim().is_empty() => r.error(
            text.span(),
            format!("{what}: the `en` text is empty"),
            Some("write the English text, or remove `en` to fall back to Vietnamese"),
        ),
        Some(_) => {}
    }
}

/// Where TradingView's world prices are framed from since 1.1.1 (the
/// sample config's `[[embeds]] ticker`), named when a config still has
/// qdash's old frame page.
const TRADINGVIEW_HINT: &str = "qdash no longer serves \"/embed/tv\" (release 1.1.1); frame TradingView's \
     own widget pages instead, as config/example/qdash.toml does: \
     src = 'https://www.tradingview-widget.com/embed-widget/market-overview/#{\"dateRange\":\"1M\",\"showChart\":true,\"isTransparent\":true,\"showSymbolLogo\":true,\"showFloatingTooltip\":true,\"width\":\"100%\",\"height\":\"100%\",\"tabs\":[{\"title\":\"QHome\",\"symbols\":[{\"s\":\"OANDA:XAUUSD\",\"d\":\"XAU/USD\"},{\"s\":\"TVC:USOIL\",\"d\":\"WTI\"},{\"s\":\"CAPITALCOM:DXY\",\"d\":\"DXY\"},{\"s\":\"BITSTAMP:BTCUSD\",\"d\":\"BTC/USD\"}]}]}'";

/// One frame address of an `[[embeds]]` entry: https, not the page's own
/// origin (the sandbox keeps same-origin access), and a TradingView widget
/// page carries its settings as a JSON object after `#`.
fn check_frame(r: &mut Report<'_>, what: &str, src: &Spanned<String>, own_origin: Option<&str>) {
    let value = src.get_ref();
    if value.starts_with('/') && !value.starts_with("//") {
        r.error(
            src.span(),
            format!("{what} is a path of this site, not an https:// URL: {value:?}"),
            Some(if value.starts_with("/embed/") {
                TRADINGVIEW_HINT
            } else {
                "a frame comes from another https:// host"
            }),
        );
        return;
    }
    check_https(r, what, src);
    if own_origin.is_some() && canonical_origin(value).as_deref() == own_origin {
        r.error(
            src.span(),
            format!("{what}: a frame may not have the page's own origin"),
            Some(
                "the sandbox allows scripts and same-origin access, so a frame from \
                 `public_origin` could act as the page; serve it from another host",
            ),
        );
    }
    if crate::tradingview::is_widget(value)
        && let Err(e) = crate::tradingview::settings(value)
    {
        r.error(
            src.span(),
            format!("{what}: a TradingView widget page: {e}"),
            Some(
                "write the widget's settings as one JSON object after `#`, like \
                 #{\"symbol\":\"OANDA:XAUUSD\",\"isTransparent\":true}; \
                 qdash sets colorTheme and locale itself",
            ),
        );
    }
}

fn check_https(r: &mut Report<'_>, what: &str, url: &Spanned<String>) {
    let value = url.get_ref();
    if https_origin(value).is_some() {
        return;
    }
    let message = if value.starts_with("http://") {
        format!("{what} must use https://, not http://")
    } else {
        format!("{what} is not an https:// URL: {value:?}")
    };
    r.error(
        url.span(),
        message,
        Some("write the full address, like \"https://luupass.qhome.cloud\""),
    );
}

/// `https://host[:port]` of a valid https URL, or `None`. The host must be
/// lower case (origins are compared as text).
pub fn https_origin(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };
    let host_ok = !host.is_empty()
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-'])
        && !host.contains("..")
        && host
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.');
    let port_ok =
        port.is_none_or(|p| !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()));
    (host_ok && port_ok).then(|| &url[.."https://".len() + end])
}

/// [`https_origin`] in the form a browser compares (scheme, host,
/// effective port): a port that is https's default (`:443`, `:0443`) is
/// dropped, so `https://qhome.cloud:443/x` and `https://qhome.cloud` give
/// the same origin (R1-21 m3). Used for the "no frame on the page's own
/// origin" rule and for the origin lists of the CSP.
pub fn canonical_origin(url: &str) -> Option<String> {
    let origin = https_origin(url)?;
    let authority = origin.strip_prefix("https://")?;
    match authority.rsplit_once(':') {
        Some((host, port)) if port.parse::<u32>() == Ok(443) => Some(format!("https://{host}")),
        _ => Some(origin.to_owned()),
    }
}

/// `±HH:MM` → minutes east of UTC, for offsets up to ±14:00.
pub fn parse_utc_offset(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    if b.len() != 6 || b[3] != b':' {
        return None;
    }
    let sign = match b[0] {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let two = |i: usize| -> Option<i32> {
        let (a, c) = (b[i], b[i + 1]);
        (a.is_ascii_digit() && c.is_ascii_digit())
            .then(|| i32::from(a - b'0') * 10 + i32::from(c - b'0'))
    };
    let (h, m) = (two(1)?, two(4)?);
    (m < 60 && h * 60 + m <= 14 * 60).then_some(sign * (h * 60 + m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_origin_accepts_only_https() {
        assert_eq!(
            https_origin("https://qhome.cloud/khk/"),
            Some("https://qhome.cloud")
        );
        assert_eq!(
            https_origin("https://embed.windy.com/embed2.html?lat=1"),
            Some("https://embed.windy.com")
        );
        assert_eq!(https_origin("https://a.b:8443"), Some("https://a.b:8443"));
        for bad in [
            "http://qhome.cloud",
            "https://",
            "https:///x",
            "https://Qhome.cloud",
            "https://a b",
            "https://user@host",
            "https://host:",
            "https://host:abc",
            "ftp://host",
            "qhome.cloud",
        ] {
            assert_eq!(https_origin(bad), None, "{bad}");
        }
    }

    #[test]
    fn canonical_origins_drop_the_default_port() {
        for (url, origin) in [
            ("https://qhome.cloud/x", "https://qhome.cloud"),
            ("https://qhome.cloud:443/x", "https://qhome.cloud"),
            ("https://qhome.cloud:0443", "https://qhome.cloud"),
            ("https://qhome.cloud:8443/x", "https://qhome.cloud:8443"),
            ("https://qhome.cloud:80/x", "https://qhome.cloud:80"),
        ] {
            assert_eq!(canonical_origin(url).as_deref(), Some(origin), "{url}");
        }
        assert_eq!(canonical_origin("http://qhome.cloud:443/"), None);
    }

    #[test]
    fn utc_offsets() {
        assert_eq!(parse_utc_offset("+07:00"), Some(420));
        assert_eq!(parse_utc_offset("-03:30"), Some(-210));
        assert_eq!(parse_utc_offset("+14:00"), Some(840));
        for bad in ["07:00", "+7:00", "+07:60", "+15:00", "+07-00", "+0700"] {
            assert_eq!(parse_utc_offset(bad), None, "{bad}");
        }
    }

    #[test]
    fn month_days() {
        assert!(valid_month_day(Calendar::Solar, "02-29"));
        assert!(valid_month_day(Calendar::Solar, "1-1"));
        assert!(!valid_month_day(Calendar::Solar, "04-31"));
        assert!(valid_month_day(Calendar::Lunar, "12-30"));
        assert!(!valid_month_day(Calendar::Lunar, "01-31"));
        assert!(!valid_month_day(Calendar::Lunar, "13-01"));
        assert!(!valid_month_day(Calendar::Lunar, "001-01"));
    }
}
