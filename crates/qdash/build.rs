//! Embeds `dist/` (hashed, pre-compressed assets) into the binary as a static
//! table (ARCHITECTURE-D0 § 3.2). Placeholder from task R0-01; filled by task
//! R0-07.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
}
