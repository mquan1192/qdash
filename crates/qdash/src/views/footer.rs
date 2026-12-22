//! Footer (A9; task R1-17, layout v3): "QHome Dashboard" (the owner removed
//! the maintainer line on 18/12/2026 and the build line on 22/12/2026), the
//! GitHub mark that links to the source, the version linking to the README (owner,
//! 18/12/2026) and the donate popover, whose QR image loads only when it
//! opens (`loading="lazy"` inside a closed popover). Also the section links
//! of the 404 page, which shares this frame. Template:
//! `components/footer.html`, `404.html`; strings: `footer.ftl`.

use qdash_config::Lang;

use super::{Inputs, Text, args, home, tag};

pub struct Footer {
    /// "QHome Dashboard".
    pub brand: String,
    /// The source repository (`site.repo`).
    pub repo: Option<String>,
    /// `<repo>#readme`, the version's link.
    pub readme: Option<String>,
    pub version: &'static str,
    /// Tooltip of the version link.
    pub version_label: String,
    pub donate: Option<Donate>,
    /// The 404 page's ways back: one link per group of the home page.
    pub sections: Vec<SectionLink>,
}

/// The donate popover (A9): the QR code alone (owner, 21/12/2026: the beer
/// picture is gone; the config key `beer` is read and ignored).
pub struct Donate {
    pub qr: String,
}

pub struct SectionLink {
    pub href: String,
    pub label: String,
    pub glyph: &'static str,
}

/// The footer of every page.
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Footer {
    let l = tag(lang);
    let i18n = inp.i18n;
    let version = env!("CARGO_PKG_VERSION");
    let repo = inp
        .config
        .site
        .repo
        .as_ref()
        .map(|r| r.get_ref().trim_end_matches('/').to_owned());
    Footer {
        brand: i18n.t(l, "footer-brand"),
        readme: repo.as_ref().map(|r| format!("{r}#readme")),
        repo,
        version,
        version_label: i18n.t_args(l, "footer-version", &args(&[("version", Text(version))])),
        donate: inp.config.site.donate.as_ref().map(|d| Donate {
            qr: d.qr.get_ref().clone(),
        }),
        sections: sections(inp, lang),
    }
}

/// One link per page of the home page (layout v3), in page order (owner,
/// 19/12/2026: the calendar before the markets); news
/// only when the config reads news.
fn sections(inp: &Inputs<'_>, lang: Lang) -> Vec<SectionLink> {
    let l = tag(lang);
    let home = home(lang);
    let i18n = inp.i18n;
    let news = inp.sources.news.is_some();
    [
        ("overview", i18n.t(l, "nav-overview"), "home"),
        ("calendar", i18n.t(l, "nav-calendar"), "calendar"),
        ("markets", i18n.t(l, "nav-markets"), "chart"),
        ("news", i18n.t(l, "nav-news"), "news"),
    ]
    .into_iter()
    .filter(|(id, ..)| *id != "news" || news)
    .map(|(id, label, glyph)| SectionLink {
        href: format!("{home}#{id}"),
        label,
        glyph,
    })
    .collect()
}
