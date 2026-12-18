//! `cargo xtask fonts [--check]`: verifies the committed Be Vietnam Pro WOFF2
//! (ARCHITECTURE-D0 § 6, RQ-13).
//!
//! The fontTools script of RQ-13 was never committed, so the font is not
//! rebuilt here. The check instead proves that `web/fonts/` holds exactly the
//! pinned bytes (`xtask/fonts/pins.txt`) and that the font does what the page
//! relies on: under `tnum` every digit has the same advance width at every
//! weight of the 400-700 range, and without it the digits stay proportional.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use skrifa::raw::TableProvider;
use skrifa::raw::tables::gsub::{SingleSubst, SubstitutionLookup};
use skrifa::{FontRef, GlyphId, MetadataProvider, Tag, instance::Size};

const PINS: &str = include_str!("../fonts/pins.txt");
const WEIGHTS: [f32; 5] = [400.0, 450.0, 550.0, 600.0, 700.0];

pub fn run(args: &[String]) -> Result<(), String> {
    if let Some(other) = args.iter().find(|a| a.as_str() != "--check") {
        return Err(format!("unknown argument {other}; usage: fonts [--check]"));
    }
    let report = check(&workspace_root().join("web/fonts"))?;
    println!("{report}");
    Ok(())
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn pins() -> HashMap<&'static str, &'static str> {
    PINS.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn check(dir: &Path) -> Result<String, String> {
    let pins = pins();
    let pin = |key: &str| {
        pins.get(key)
            .copied()
            .ok_or(format!("pins.txt lacks {key}"))
    };
    let name = pin("font_file")?;
    let font = std::fs::read(dir.join(name)).map_err(|e| format!("read {name}: {e}"))?;
    let ofl = std::fs::read(dir.join("OFL.txt")).map_err(|e| format!("read OFL.txt: {e}"))?;

    let want_bytes: usize = pin("font_bytes")?
        .parse()
        .map_err(|e| format!("font_bytes: {e}"))?;
    if font.len() != want_bytes {
        return Err(format!("{name}: {} bytes, pinned {want_bytes}", font.len()));
    }
    let got = sha256_hex(&font);
    if got != pin("font_sha256")? {
        return Err(format!(
            "{name}: SHA-256 {got} differs from the pin; update pins.txt and README.md together if the change is intended"
        ));
    }
    let got = sha256_hex(&ofl);
    if got != pin("licence_sha256")? {
        return Err(format!("OFL.txt: SHA-256 {got} differs from the pin"));
    }
    let widths = check_tabular(&font)?;
    Ok(format!(
        "fonts: {name} {} B, SHA-256 {}; OFL.txt matches; tnum digits advance {widths} units at weight 400 (equal at 400-700)",
        font.len(),
        got_short(&font)
    ))
}

fn got_short(font: &[u8]) -> String {
    sha256_hex(font)[..16].to_string()
}

// ---------------------------------------------------------------- WOFF2

fn be16(d: &[u8], at: usize) -> Result<usize, String> {
    d.get(at..at + 2)
        .map(|b| usize::from(u16::from_be_bytes([b[0], b[1]])))
        .ok_or_else(|| "WOFF2 truncated".to_string())
}

fn be32(d: &[u8], at: usize) -> Result<usize, String> {
    d.get(at..at + 4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
        .ok_or_else(|| "WOFF2 truncated".to_string())
}

fn base128(d: &[u8], at: &mut usize) -> Result<usize, String> {
    let mut value = 0usize;
    for _ in 0..5 {
        let byte = *d.get(*at).ok_or("WOFF2 truncated")?;
        *at += 1;
        value = (value << 7) | usize::from(byte & 0x7f);
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    Err("bad UIntBase128".into())
}

const KNOWN_TAGS: [&str; 63] = [
    "cmap", "head", "hhea", "hmtx", "maxp", "name", "OS/2", "post", "cvt ", "fpgm", "glyf", "loca",
    "prep", "CFF ", "VORG", "EBDT", "EBLC", "gasp", "hdmx", "kern", "LTSH", "PCLT", "VDMX", "vhea",
    "vmtx", "BASE", "GDEF", "GPOS", "GSUB", "EBSC", "JSTF", "MATH", "CBDT", "CBLC", "COLR", "CPAL",
    "SVG ", "sbix", "acnt", "avar", "bdat", "bloc", "bsln", "cvar", "fdsc", "feat", "fmtx", "fvar",
    "gvar", "hsty", "just", "lcar", "mort", "morx", "opbd", "prop", "trak", "Zapf", "Silf", "Glat",
    "Gloc", "Feat", "Sill",
];

/// Unpacks a WOFF2 file into an sfnt that holds every table except the
/// transformed `glyf` and `loca`, which advance widths do not need.
fn woff2_to_sfnt(d: &[u8]) -> Result<Vec<u8>, String> {
    if d.get(..4) != Some(b"wOF2") {
        return Err("not a WOFF2 file".into());
    }
    let count = be16(d, 12)?;
    let compressed = be32(d, 20)?;
    let mut at = 48;
    let mut tables: Vec<([u8; 4], usize, bool)> = Vec::new();
    for _ in 0..count {
        let flags = *d.get(at).ok_or("WOFF2 truncated")?;
        at += 1;
        let index = usize::from(flags & 0x3f);
        let tag: [u8; 4] = if index == 63 {
            let t = d.get(at..at + 4).ok_or("WOFF2 truncated")?;
            at += 4;
            [t[0], t[1], t[2], t[3]]
        } else {
            let t = KNOWN_TAGS
                .get(index)
                .ok_or("bad table tag index")?
                .as_bytes();
            [t[0], t[1], t[2], t[3]]
        };
        let original = base128(d, &mut at)?;
        let is_glyf_or_loca = &tag == b"glyf" || &tag == b"loca";
        let transformed = if is_glyf_or_loca {
            flags >> 6 == 0
        } else {
            flags >> 6 != 0
        };
        let stored = if transformed {
            base128(d, &mut at)?
        } else {
            original
        };
        if transformed && !is_glyf_or_loca {
            return Err("unsupported transformed table".into());
        }
        tables.push((tag, stored, is_glyf_or_loca));
    }
    let mut raw = Vec::new();
    let mut input = d.get(at..at + compressed).ok_or("WOFF2 truncated")?;
    brotli::BrotliDecompress(&mut input, &mut raw).map_err(|e| format!("brotli: {e}"))?;

    let kept: Vec<_> = {
        let mut offset = 0;
        let mut out = Vec::new();
        for (tag, len, skip) in &tables {
            let data = raw.get(offset..offset + len).ok_or("table beyond data")?;
            offset += len;
            if !skip {
                out.push((*tag, data));
            }
        }
        out
    };
    let mut kept = kept;
    kept.sort_by_key(|(tag, _)| *tag);
    let mut sfnt = Vec::new();
    sfnt.extend_from_slice(&[0, 1, 0, 0]);
    sfnt.extend_from_slice(
        &u16::try_from(kept.len())
            .map_err(|e| e.to_string())?
            .to_be_bytes(),
    );
    sfnt.extend_from_slice(&[0; 6]);
    let mut offset = 12 + 16 * kept.len();
    for (tag, data) in &kept {
        sfnt.extend_from_slice(tag);
        sfnt.extend_from_slice(&[0; 4]);
        sfnt.extend_from_slice(
            &u32::try_from(offset)
                .map_err(|e| e.to_string())?
                .to_be_bytes(),
        );
        sfnt.extend_from_slice(
            &u32::try_from(data.len())
                .map_err(|e| e.to_string())?
                .to_be_bytes(),
        );
        offset += data.len().div_ceil(4) * 4;
    }
    for (_, data) in &kept {
        sfnt.extend_from_slice(data);
        sfnt.resize(sfnt.len().div_ceil(4) * 4, 0);
    }
    Ok(sfnt)
}

// ------------------------------------------------------- tabular digits

/// Glyphs the `tnum` feature substitutes, as (from, to).
fn tnum_map(font: &FontRef) -> Result<HashMap<GlyphId, GlyphId>, String> {
    let gsub = font.gsub().map_err(|e| format!("GSUB: {e}"))?;
    let features = gsub.feature_list().map_err(|e| format!("GSUB: {e}"))?;
    let lookups = gsub.lookup_list().map_err(|e| format!("GSUB: {e}"))?;
    let mut map = HashMap::new();
    let mut found = false;
    for record in features.feature_records() {
        if record.feature_tag() != Tag::new(b"tnum") {
            continue;
        }
        found = true;
        let feature = record
            .feature(features.offset_data())
            .map_err(|e| format!("GSUB feature: {e}"))?;
        for index in feature.lookup_list_indices() {
            let lookup = lookups
                .lookups()
                .get(usize::from(index.get()))
                .map_err(|e| format!("GSUB lookup: {e}"))?;
            let SubstitutionLookup::Single(single) = lookup else {
                return Err("tnum uses a lookup that is not a single substitution".into());
            };
            for subtable in single.subtables().iter() {
                let subtable = subtable.map_err(|e| format!("GSUB subtable: {e}"))?;
                match subtable {
                    SingleSubst::Format1(t) => {
                        let coverage = t.coverage().map_err(|e| format!("coverage: {e}"))?;
                        for from in coverage.iter() {
                            let id = u16::try_from(from.to_u32()).map_err(|e| e.to_string())?;
                            let to = id.wrapping_add_signed(t.delta_glyph_id());
                            map.insert(from, GlyphId::new(u32::from(to)));
                        }
                    }
                    SingleSubst::Format2(t) => {
                        let coverage = t.coverage().map_err(|e| format!("coverage: {e}"))?;
                        for (from, to) in coverage.iter().zip(t.substitute_glyph_ids()) {
                            map.insert(from, GlyphId::from(to.get()));
                        }
                    }
                    _ => return Err("tnum uses a variable single substitution".into()),
                }
            }
        }
    }
    if found {
        Ok(map)
    } else {
        Err("font has no tnum feature".into())
    }
}

/// Proves equal digit advances under `tnum` at several weights; returns the
/// common width at weight 400 for the report.
fn check_tabular(woff2: &[u8]) -> Result<f32, String> {
    let sfnt = woff2_to_sfnt(woff2)?;
    let font = FontRef::new(&sfnt).map_err(|e| format!("font tables: {e}"))?;
    let tnum = tnum_map(&font)?;
    let charmap = font.charmap();
    let mut first_width = 0.0;
    for weight in WEIGHTS {
        let location = font.axes().location([("wght", weight)]);
        let metrics = font.glyph_metrics(Size::unscaled(), &location);
        let mut tabular = Vec::new();
        let mut plain = Vec::new();
        for digit in '0'..='9' {
            let gid = charmap.map(digit).ok_or(format!("no glyph for {digit}"))?;
            let tabular_gid = *tnum
                .get(&gid)
                .ok_or(format!("tnum does not cover {digit}"))?;
            plain.push(metrics.advance_width(gid).ok_or("no advance")?);
            tabular.push(metrics.advance_width(tabular_gid).ok_or("no advance")?);
        }
        if tabular.iter().any(|w| (*w - tabular[0]).abs() > 0.5) {
            return Err(format!(
                "weight {weight}: tnum digit advances differ: {tabular:?}"
            ));
        }
        if plain.iter().all(|w| (*w - plain[0]).abs() <= 0.5) {
            return Err(format!(
                "weight {weight}: digits are already tabular without tnum"
            ));
        }
        if weight == WEIGHTS[0] {
            first_width = tabular[0];
        }
    }
    Ok(first_width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_font_matches_pins_and_has_tabular_digits() {
        let report = check(&workspace_root().join("web/fonts")).expect("fonts check");
        assert!(report.contains("OFL.txt matches"), "{report}");
    }

    #[test]
    fn changed_bytes_are_rejected() {
        let dir = std::env::temp_dir().join(format!("qdash-fonts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        for name in ["OFL.txt", "be-vietnam-pro-qdash-var.woff2"] {
            let mut bytes =
                std::fs::read(workspace_root().join("web/fonts").join(name)).expect("read");
            if name.ends_with("woff2") {
                bytes[100] ^= 1;
            }
            std::fs::write(dir.join(name), bytes).expect("write");
        }
        assert!(check(&dir).is_err_and(|e| e.contains("SHA-256")));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rejects_unknown_argument() {
        assert!(run(&["--rebuild".to_string()]).is_err());
    }
}
