//! `qdash serve`: load the config, start the `Hub`, bind the listener, drain on
//! `SIGTERM` within 5 s (ARCHITECTURE-D0 § 3, § 10). Filled by task R0-09.

use std::path::Path;

/// Placeholder until R0-09: refuses to start.
pub fn run(config: &Path) -> Result<(), String> {
    Err(format!(
        "serve is not implemented yet (task R0-09); config would be {}",
        config.display()
    ))
}
