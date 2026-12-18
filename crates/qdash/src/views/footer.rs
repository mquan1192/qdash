//! Footer (A9; owner task R1-17): brand, maintainer, source link, version
//! and, from R1-17, the donate popover. Template: `components/footer.html`;
//! strings: `footer.ftl`.

use qdash_config::Lang;

use super::{Inputs, Text, args, tag};

pub struct Footer {
    pub repo: Option<String>,
    pub maintained: Option<String>,
    pub version: &'static str,
    pub version_label: String,
}

/// The footer of every page.
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Footer {
    let l = tag(lang);
    let i18n = inp.i18n;
    let version = env!("CARGO_PKG_VERSION");
    Footer {
        repo: inp.config.site.repo.as_ref().map(|r| r.get_ref().clone()),
        maintained: inp
            .config
            .site
            .maintainer
            .as_ref()
            .map(|name| i18n.t_args(l, "footer-maintained", &args(&[("name", Text(name))]))),
        version,
        version_label: i18n.t_args(l, "footer-version", &args(&[("version", Text(version))])),
    }
}
