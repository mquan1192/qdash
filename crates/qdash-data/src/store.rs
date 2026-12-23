//! Disk copy of the last good value per source,
//! `<data_dir>/cache/<source>.json` (ARCHITECTURE-D0 § 4.1).
//!
//! Written as a temporary file, flushed, then renamed, so a crash leaves the
//! old copy or the new one, never half a file. Read once at start, so a
//! restart does not blank the page. Health is never written here (RQ-08).
//! An unwritable directory is logged once per file; qdash then runs in memory.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Format version of the cache files; a file with another number is ignored.
pub const CACHE_SCHEMA: u32 = 1;

/// One cache file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved<V> {
    pub schema: u32,
    pub id: String,
    pub as_of: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// When qdash accepted the value (for the operator; not used for age).
    pub saved_at: Timestamp,
    pub value: V,
}

/// The cache directory, or nothing (in-memory only).
#[derive(Debug)]
pub struct Store {
    dir: Option<PathBuf>,
    /// Ids whose last write failed.
    failing: Mutex<BTreeSet<String>>,
}

impl Store {
    /// Files under `<data_dir>/cache/`; the directory is made on first save.
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: Some(data_dir.join("cache")),
            failing: Mutex::default(),
        }
    }

    /// Keeps nothing on disk.
    pub fn in_memory() -> Self {
        Self {
            dir: None,
            failing: Mutex::default(),
        }
    }

    /// The file of a source; `None` in memory or for an id that is not a
    /// plain name.
    pub fn path(&self, id: &str) -> Option<PathBuf> {
        let plain = !id.is_empty()
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
        let dir = self.dir.as_ref()?;
        plain.then(|| dir.join(format!("{id}.json")))
    }

    /// The saved value of `id`, if there is a readable one of this schema.
    pub fn load<V: DeserializeOwned>(&self, id: &str) -> Option<Saved<V>> {
        let path = self.path(id)?;
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
            Err(e) => {
                log::warn!("cache {}: not read: {e}", path.display());
                return None;
            }
        };
        match serde_json::from_slice::<Saved<V>>(&bytes) {
            Ok(saved) if saved.schema == CACHE_SCHEMA && saved.id == id => Some(saved),
            Ok(_) => {
                log::warn!("cache {}: other schema or id, ignored", path.display());
                None
            }
            Err(e) => {
                log::warn!("cache {}: ignored: {e}", path.display());
                None
            }
        }
    }

    /// The last write of `id` went through (always so in memory).
    pub fn writes(&self, id: &str) -> bool {
        !self.failing().contains(id)
    }

    fn failing(&self) -> MutexGuard<'_, BTreeSet<String>> {
        self.failing.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Writes `saved` atomically. Returns `false` when the disk refuses; the
    /// value stays in memory either way. The log names each file when its
    /// trouble starts and when it ends.
    pub fn save<V: Serialize>(&self, saved: &Saved<V>) -> bool {
        let Some(path) = self.path(&saved.id) else {
            return false;
        };
        match write_atomic(&path, saved) {
            Ok(()) => {
                if self.failing().remove(&saved.id) {
                    log::info!("cache {}: written again", path.display());
                }
                true
            }
            Err(e) => {
                if self.failing().insert(saved.id.clone()) {
                    log::error!(
                        "cache {}: not written ({e}); continuing in memory",
                        path.display()
                    );
                }
                false
            }
        }
    }
}

fn write_atomic<V: Serialize>(path: &Path, saved: &Saved<V>) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(saved).map_err(std::io::Error::other)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let tmp = path.with_extension("json.tmp");
    let result = (|| {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
