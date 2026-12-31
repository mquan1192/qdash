//! Icons embedded with the assets (`web/icons/`, sources in
//! `web/icons/SOURCES.md`). Config names an icon by its name here or by a
//! full `https://` URL (whose origin then joins `img-src`).

use qplat_astro::canchi::Branch;
use qplat_web::assets::Assets;

/// The QHome mark: a tile with its own background, so one drawing serves
/// the light and the dark theme.
pub const BRAND: &str = "icons/qhome.svg";

/// Every embedded icon name and its file under `web/`.
pub const ICONS: &[(&str, &str)] = &[
    ("app", "icons/app.svg"),
    // the name before QStock (1.3.0): configs in use still say it
    ("chung-khoan", "icons/qstock.svg"),
    ("claude-ai", "icons/claude-ai.svg"),
    ("google-gemini", "icons/google-gemini.svg"),
    ("grok", "icons/grok.svg"),
    ("immich", "icons/immich.svg"),
    ("jellyfin", "icons/jellyfin.svg"),
    ("microsoft-copilot", "icons/microsoft-copilot.svg"),
    ("navidrome", "icons/navidrome.svg"),
    ("openai", "icons/openai.svg"),
    ("qhealth", "icons/qhealth.svg"),
    ("qkit", "icons/qkit.svg"),
    ("qlaw", "icons/qlaw.svg"),
    ("qmystic", "icons/qmystic.svg"),
    ("qstock", "icons/qstock.svg"),
    ("qtask", "icons/qtask.svg"),
    // the name of the dark tile before 1.8.1: configs in use still say it
    ("qtask-dark", "icons/qtask.svg"),
    ("sftpgo", "icons/sftpgo.svg"),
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
        .map(|(_, file)| file_url(assets, file))
}

/// The sprite that `cargo xtask assets` builds from [`SPRITE_LIST`].
pub const SPRITE: &str = "icons/sprite.svg";
/// The icons in [`SPRITE`], one file per line relative to `icons/`.
const SPRITE_LIST: &str = include_str!("../../../../web/icons/sprite.txt");
/// The brokers' wordmarks, in their own sprite: the page asks for it after
/// load (R2-L4), so the tile sprite stays small before the first paint.
pub const LOGOS: &str = "icons/logos.svg";
const LOGOS_LIST: &str = include_str!("../../../../web/icons/logos.txt");
const SHEETS: [(&str, &str); 2] = [(SPRITE, SPRITE_LIST), (LOGOS, LOGOS_LIST)];

/// The URL of an icon file under `web/`: its view in the sprite that holds
/// it (`sprite.<hash>.svg#<stem>`, `logos.<hash>.svg#<stem>`), so that all
/// tiles share one request (R2-01); the file itself otherwise and in disk
/// mode (which has no sprite).
pub fn file_url(assets: &Assets, file: &str) -> String {
    let sheet = file.strip_prefix("icons/").and_then(|name| {
        SHEETS
            .iter()
            .find(|(_, list)| list.lines().map(str::trim).any(|line| line == name))
            .map(|(sprite, _)| *sprite)
    });
    match (
        sheet,
        file.rsplit('/').next().and_then(|f| f.strip_suffix(".svg")),
    ) {
        (Some(sprite), Some(stem)) if assets.is_embedded() => {
            format!("{}#{stem}", assets.url(sprite))
        }
        _ => assets.url(file),
    }
}

/// Black monochrome marks that would vanish on the dark theme's surfaces.
const INVERT_IN_DARK: &[&str] = &["github", "grok", "openai"];

/// Wide wordmarks (the brokers' logos): drawn across the plate's width, on
/// the plate of every tile; the files stay as their owners drew them.
const WORDMARK: &[&str] = &["vpbs", "vcbs", "vps"];

/// Wordmarks with dark letters: lightened at night in CSS (`lift-dark`).
const LIFT_IN_DARK: &[&str] = &["vcbs", "vps"];

/// Marks whose colour is too light by day and too deep at night to reach
/// 3:1 on the plate: one step darker by day, one lighter at night (`tune`;
/// owner, 21/12/2026, Shortcut plates like the apps').
const TUNE: &[&str] = &["perplexity", "vpbs"];

/// CSS classes of an icon's `<img>`: `invert-dark` for a black mark,
/// `wordmark` (with `lift-dark` or `tune`) for a broker's logo, `tune` for
/// a mark to tune, else "". Every other icon, the dark Kế Hoạch tile
/// included, sits on the same plate at the same size (owner, 19/12/2026:
/// the QTask icon as large as the others, with the same frame).
pub fn class(icon: Option<&str>) -> &'static str {
    let Some(name) = icon else { return "" };
    match (
        INVERT_IN_DARK.contains(&name),
        WORDMARK.contains(&name),
        LIFT_IN_DARK.contains(&name),
        TUNE.contains(&name),
    ) {
        (true, ..) => "invert-dark",
        (_, true, true, _) => "wordmark lift-dark",
        (_, true, _, true) => "wordmark tune",
        (_, true, ..) => "wordmark",
        (.., true) => "tune",
        _ => "",
    }
}

/// The mascot of the zodiac year (owner's H1 v2 point 5): drawn so far for
/// Bính Ngọ (horse) and Đinh Mùi (goat); other years show none until drawn.
/// A new drawing also needs its line in `components/mascot.html`, which
/// includes the file inline.
pub fn mascot(branch: Branch) -> Option<&'static str> {
    match branch {
        Branch::Ngo => Some("art/mascot-ngo.svg"),
        Branch::Mui => Some("art/mascot-mui.svg"),
        _ => None,
    }
}

/// The drawing of a signed-in visitor's pet, by `Branch::key`; `None` for an
/// unknown key. Loaded by the browser for its owner only, never inlined.
pub fn pet(sign: &str) -> Option<&'static str> {
    Some(match sign {
        "ty" => "art/mascot-ty.svg",
        "suu" => "art/mascot-suu.svg",
        "dan" => "art/mascot-dan.svg",
        "mao" => "art/mascot-mao.svg",
        "thin" => "art/mascot-thin.svg",
        "ti" => "art/mascot-ti.svg",
        "ngo" => "art/mascot-ngo.svg",
        "mui" => "art/mascot-mui.svg",
        "than" => "art/mascot-than.svg",
        "dau" => "art/mascot-dau.svg",
        "tuat" => "art/mascot-tuat.svg",
        "hoi" => "art/mascot-hoi.svg",
        _ => return None,
    })
}

/// A file's stem: `art/mascot-ngo.svg` → `mascot-ngo`.
pub fn stem(path: &'static str) -> &'static str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.split('.').next().unwrap_or(name)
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

    #[test]
    fn the_sprite_lists_every_svg_icon_of_the_tables() {
        let mut tables: Vec<&str> = ICONS
            .iter()
            .chain(super::super::bookmarks::ICONS)
            .map(|(_, file)| file.trim_start_matches("icons/"))
            .filter(|file| file.ends_with(".svg"))
            .collect();
        tables.sort_unstable();
        // two names may share a file (an old name kept for configs in use)
        tables.dedup();
        let mut listed: Vec<&str> = SPRITE_LIST
            .lines()
            .chain(LOGOS_LIST.lines())
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        listed.sort_unstable();
        assert_eq!(
            listed, tables,
            "web/icons/sprite.txt + logos.txt = the .svg icons, each once"
        );
        // every wordmark is in the logos sprite, and only those
        let mut logos: Vec<&str> = LOGOS_LIST
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| l.trim_end_matches(".svg"))
            .collect();
        logos.sort_unstable();
        let mut marks = WORDMARK.to_vec();
        marks.sort_unstable();
        assert_eq!(logos, marks, "web/icons/logos.txt = the wordmarks");
    }

    #[test]
    fn embedded_icons_point_into_the_sprite() {
        let assets = crate::assets::load().expect("assets");
        let openai = url(&assets, "openai").unwrap();
        let perplexity = url(&assets, "perplexity").unwrap();
        let sftpgo = url(&assets, "sftpgo").unwrap();
        if !crate::assets::EMBEDDED {
            // disk mode has no sprite
            assert_eq!(openai, "/assets/icons/openai.svg");
            assert_eq!(sftpgo, "/assets/icons/sftpgo.svg");
            return;
        }
        let sprite = assets.url(SPRITE);
        assert!(sprite.starts_with("/assets/icons/sprite."), "{sprite}");
        assert_eq!(openai, format!("{sprite}#openai"));
        assert_eq!(perplexity, format!("{sprite}#perplexity"));
        let logos = assets.url(LOGOS);
        assert!(logos.starts_with("/assets/icons/logos."), "{logos}");
        assert_eq!(url(&assets, "vps").unwrap(), format!("{logos}#vps"));
        // a raster picture inside an SVG: in the sprite too (R2-20b)
        assert_eq!(sftpgo, format!("{sprite}#sftpgo"));
    }
}
