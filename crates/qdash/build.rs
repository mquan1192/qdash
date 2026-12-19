//! Compiles the asset set into the binary (ARCHITECTURE-D0 § 3.2).
//!
//! With `dist/manifest.json` (written by `cargo xtask assets`), generates a
//! static `qplat_web::assets::Embedded` table: every file, its `.br` and
//! `.gz` copies and the bootstrap, through `include_bytes!`. Without it, a
//! release build fails and a debug build gets **disk mode**: `load()` serves
//! `web/` from the source tree, so CSS and JS edits need no rebuild.
//!
//! Output: `$OUT_DIR/assets.rs`, included by `src/assets.rs`, defining
//! `EMBEDDED: bool`, `load() -> std::io::Result<Assets>` and `worker()`, the
//! service worker script: `dist/sw.js` compiled in, or `web/sw.js` read on
//! each call in disk mode (the template; `routes/sw.rs` fills it).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let manifest_dir = PathBuf::from(env("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|e| panic!("workspace root: {e}"));
    let dist = root.join("dist");
    // Watched while it exists: any change in it, or deleting it, reruns this
    // script. A missing path would rerun it (and recompile the crate) on
    // every build, so in disk mode nothing about `dist/` is watched.
    // shortcut: a debug build already in disk mode does not notice a new
    // `dist/`; `touch crates/qdash/build.rs` (or `cargo clean -p qdash`)
    // switches it. Release builds and CI start fresh, so they are not hit.
    if dist.is_dir() {
        println!("cargo::rerun-if-changed={}", dist.display());
    }

    let code = if dist.join("manifest.json").is_file() {
        embedded(&dist)
    } else if env("PROFILE") == "release" {
        panic!(
            "{}: missing. Release builds embed the assets: run `cargo xtask assets` first.",
            dist.join("manifest.json").display()
        );
    } else {
        disk(&root.join("web"))
    };
    let out = PathBuf::from(env("OUT_DIR")).join("assets.rs");
    std::fs::write(&out, code).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"))
}

fn disk(web: &Path) -> String {
    format!(
        "/// Disk mode: no `dist/` at build time (debug only).\n\
         pub const EMBEDDED: bool = false;\n\n\
         /// Serves `web/` from the source tree.\n\
         pub fn load() -> std::io::Result<qplat_web::assets::Assets> {{\n    \
             qplat_web::assets::Assets::disk({:?})\n\
         }}\n\n\
         /// The service worker template, read from `web/` on each call.\n\
         pub fn worker() -> Option<std::borrow::Cow<'static, str>> {{\n    \
             std::fs::read_to_string({:?}).ok().map(std::borrow::Cow::Owned)\n\
         }}\n",
        web.display().to_string(),
        web.join("sw.js").display().to_string()
    )
}

fn embedded(dist: &Path) -> String {
    let path = dist.join("manifest.json");
    let fail = |why: &str| -> ! { panic!("{}: {why}", path.display()) };
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| fail(&e.to_string()));
    let manifest: Value = serde_json::from_str(&text).unwrap_or_else(|e| fail(&e.to_string()));
    if manifest["version"] != 1 {
        fail("unknown version; rebuild with `cargo xtask assets`");
    }
    let text_field = |v: &Value, key: &str| -> String {
        v[key]
            .as_str()
            .unwrap_or_else(|| fail(&format!("`{key}` missing")))
            .to_owned()
    };
    let file_path = |rel: &str| -> String {
        let p = dist.join(rel);
        if !p.is_file() {
            fail(&format!("{} is missing", p.display()));
        }
        format!("{:?}", p.display().to_string())
    };

    let mut code = String::from(
        "/// Embedded mode: the table `cargo xtask assets` wrote to `dist/`.\n\
         pub const EMBEDDED: bool = true;\n\n\
         static TABLE: qplat_web::assets::Embedded = qplat_web::assets::Embedded {\n",
    );
    let boot = text_field(&manifest["boot"], "file");
    let _ = writeln!(code, "    boot_script: include_str!({}),", file_path(&boot));
    code.push_str("    files: &[\n");
    let files = manifest["files"]
        .as_array()
        .unwrap_or_else(|| fail("`files` missing"));
    for f in files {
        let file = text_field(f, "file");
        let copy = |key: &str, ext: &str| {
            if f[key].is_null() {
                "None".to_owned()
            } else {
                format!(
                    "Some(include_bytes!({}) as &[u8])",
                    file_path(&format!("{file}.{ext}"))
                )
            }
        };
        let _ = writeln!(
            code,
            "        qplat_web::assets::EmbeddedFile {{ logical: {:?}, url: {:?}, hash: {:?}, \
             raw: include_bytes!({}), br: {}, gzip: {} }},",
            text_field(f, "logical"),
            text_field(f, "url"),
            text_field(f, "hash"),
            file_path(&file),
            copy("br", "br"),
            copy("gzip", "gz"),
        );
    }
    code.push_str(
        "    ],\n};\n\n\
         /// Serves the compiled-in table.\n\
         pub fn load() -> std::io::Result<qplat_web::assets::Assets> {\n    \
             Ok(qplat_web::assets::Assets::embedded(&TABLE))\n\
         }\n",
    );
    let worker = &manifest["worker"];
    let body = if worker.is_null() {
        "None".to_owned()
    } else {
        format!(
            "Some(std::borrow::Cow::Borrowed(include_str!({})))",
            file_path(&text_field(worker, "file"))
        )
    };
    let _ = write!(
        code,
        "\n/// The service worker `cargo xtask assets` wrote (`None`: the web tree had\n\
         /// no `sw.js`).\n\
         pub fn worker() -> Option<std::borrow::Cow<'static, str>> {{\n    {body}\n}}\n"
    );
    code
}
