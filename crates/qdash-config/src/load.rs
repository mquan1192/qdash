//! Loader: pass 1, `toml::from_str` into the model (syntax, types, unknown and
//! missing keys). Filled by task R0-02.

use std::path::Path;

use crate::{Loaded, Problem};

/// Placeholder until R0-02: every call fails with one problem.
pub(crate) fn load(path: &Path) -> Result<Loaded, Vec<Problem>> {
    Err(vec![Problem::new(format!(
        "{}: config loading is not implemented yet (task R0-02)",
        path.display()
    ))])
}
