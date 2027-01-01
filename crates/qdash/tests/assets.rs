//! The asset set this build carries (R0-07): disk mode in a debug build
//! without `dist/`, the embedded table after `cargo xtask assets`.

use std::io::Read;

use qplat_web::security::{Policy, Sources};
use sha2::{Digest, Sha256};

fn hex16(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn assets_load_in_this_build_mode() {
    let assets = qdash::assets::load().expect("assets load");
    assert_eq!(assets.is_embedded(), qdash::assets::EMBEDDED);
    if !qdash::assets::EMBEDDED {
        assert!(assets.files().is_empty());
        let on_disk = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/js/boot.js"),
        )
        .unwrap();
        assert_eq!(assets.boot_script(), on_disk);
    }
}

#[test]
fn the_csp_hash_is_the_hash_of_the_inlined_bootstrap() {
    let assets = qdash::assets::load().unwrap();
    let policy = Policy::new(assets.boot_script(), &Sources::default()).unwrap();
    assert_eq!(assets.boot_hash(), policy.script_hash());
    assert!(
        policy
            .page_csp()
            .contains(&format!("script-src 'self' '{}'", assets.boot_hash()))
    );
}

#[test]
fn every_embedded_file_matches_its_name_and_its_copies() {
    let assets = qdash::assets::load().unwrap();
    for file in assets.files() {
        assert_eq!(hex16(file.raw), file.hash, "{}", file.logical);
        if let Some(path) = file.url.strip_prefix("/assets/") {
            assert!(
                // the name carries the first half of the hash (xtask assets)
                path.contains(&format!(".{}.", &file.hash[..8])),
                "{} is served without its hash: {}",
                file.logical,
                file.url
            );
        } else {
            assert_eq!(file.url, format!("/{}", file.logical));
        }
        assert_eq!(assets.url(file.logical), file.url);
        if let Some(br) = file.br {
            let mut out = Vec::new();
            brotli::Decompressor::new(br, 4096)
                .read_to_end(&mut out)
                .unwrap();
            assert_eq!(out, file.raw, "{}.br", file.logical);
        }
        if let Some(gz) = file.gzip {
            let mut out = Vec::new();
            flate2::read::GzDecoder::new(gz)
                .read_to_end(&mut out)
                .unwrap();
            assert_eq!(out, file.raw, "{}.gz", file.logical);
        }
    }
}

/// The shared header of the QHome sites is copied as it is
/// (vendor/qhome-header/NGUON.txt): the bootstrap starts with the shared
/// choice's reader, and the served menu is the vendored file.
#[test]
fn the_shared_header_files_are_unchanged_copies() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    assert!(read("web/js/boot.js").starts_with(&read("vendor/qhome-header/qhome-ui.js")));
    assert_eq!(
        read("web/js/vendor/menu.js"),
        read("vendor/qhome-header/menu.js")
    );
}
