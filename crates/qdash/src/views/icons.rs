//! Icons embedded with the assets (`web/icons/`, sources in
//! `web/icons/SOURCES.md`). Config names an icon by its name here or by a
//! full `https://` URL (whose origin then joins `img-src`).

use qplat_astro::canchi::Branch;
use qplat_web::assets::Assets;

/// QN mark drawn for light backgrounds (darker metal).
pub const BRAND_ON_LIGHT: &str = "icons/qn-mark-light.svg";
/// QN mark drawn for dark backgrounds.
pub const BRAND_ON_DARK: &str = "icons/qn-mark-dark.svg";

/// Every embedded icon name and its file under `web/`.
pub const ICONS: &[(&str, &str)] = &[
    ("chung-khoan", "icons/chung-khoan.svg"),
    ("claude-ai", "icons/claude-ai.svg"),
    ("google-gemini", "icons/google-gemini.svg"),
    ("grok", "icons/grok.svg"),
    ("immich", "icons/immich.svg"),
    ("jellyfin", "icons/jellyfin.svg"),
    ("microsoft-copilot", "icons/microsoft-copilot.svg"),
    ("navidrome", "icons/navidrome.svg"),
    ("openai", "icons/openai.svg"),
    ("qlaw", "icons/qlaw.svg"),
    ("qmystic", "icons/qmystic.svg"),
    ("qtask", "icons/qtask.svg"),
    ("sftpgo", "icons/sftpgo.png"),
    ("vaultwarden", "icons/vaultwarden.svg"),
    ("vcbs", "icons/vcbs.svg"),
    ("vpbs", "icons/vpbs.svg"),
    ("vps", "icons/vps.svg"),
    ("youtube", "icons/youtube.svg"),
];

/// The URL of an icon from config: a remote `https://` URL as is, an
/// embedded name through the asset table, then through the bookmark logos
/// ([`super::bookmarks::ICONS`], so a front-door link such as Perplexity
/// gets its logo too), `None` for an unknown name (the tile then shows the
/// name's first letter).
pub fn url(assets: &Assets, icon: &str) -> Option<String> {
    if icon.starts_with("https://") {
        return Some(icon.to_owned());
    }
    ICONS
        .iter()
        .chain(super::bookmarks::ICONS)
        .find(|(name, _)| *name == icon)
        .map(|(_, file)| assets.url(file))
}

/// Black monochrome marks that would vanish on the dark theme's surfaces.
const INVERT_IN_DARK: &[&str] = &["grok", "openai"];

/// CSS class of an icon's `<img>`: `invert-dark` for a black mark, else "".
pub fn class(icon: Option<&str>) -> &'static str {
    match icon {
        Some(name) if INVERT_IN_DARK.contains(&name) => "invert-dark",
        _ => "",
    }
}

/// The mascot of the zodiac year (owner's H1 v2 point 5): drawn so far for
/// Bính Ngọ (horse) and Đinh Mùi (goat); other years show none until drawn.
pub fn mascot(branch: Branch) -> Option<&'static str> {
    match branch {
        Branch::Ngo => Some("art/mascot-ngo.svg"),
        Branch::Mui => Some("art/mascot-mui.svg"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_names_and_bookmark_logos_resolve_unknown_names_do_not() {
        let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web");
        let assets = Assets::disk(web).expect("web/");
        assert_eq!(
            url(&assets, "openai").as_deref(),
            Some("/assets/icons/openai.svg")
        );
        // a bookmark logo on a front-door tile (owner, 18/12: real logos)
        assert_eq!(
            url(&assets, "perplexity").as_deref(),
            Some("/assets/icons/bookmarks/perplexity.svg")
        );
        assert_eq!(url(&assets, "no-such-logo"), None);
    }
}
