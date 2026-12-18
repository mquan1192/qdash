//! The asset set (ARCHITECTURE-D0 § 3.2): the table `build.rs` compiled in
//! from `dist/`, or `web/` from disk in a debug build without `dist/`.
//!
//! `load()` gives the `qplat_web::assets::Assets` that templates ask for
//! URLs (`assets.url("css/app.css")`), that serves `/assets/*` and the
//! fixed-name files, and whose `boot_script()` the page inlines and the CSP
//! hashes. `EMBEDDED` says which mode this build has.

include!(concat!(env!("OUT_DIR"), "/assets.rs"));
