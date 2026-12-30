//! Reload by modification-time poll (every 2 s) and `SIGHUP`; a bad file keeps
//! the last good config (RQ-02 decision 5, ARCHITECTURE-D0 § 5).
//!
//! [`Reloader`] is the synchronous core and is what the tests drive.
//! [`Reloader::spawn`] runs it on the Tokio runtime.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use crate::model::Config;
use crate::{Loaded, Problem};

/// How often the file's modification time is compared.
pub const POLL_INTERVAL: Duration = Duration::from_secs(2);

/// What identifies one version of the file on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stamp {
    modified: Option<SystemTime>,
    len: u64,
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = std::fs::metadata(path).ok()?;
    Some(Stamp {
        modified: meta.modified().ok(),
        len: meta.len(),
    })
}

/// Why a reload was tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// The file's modification time or size changed.
    Changed,
    /// `SIGHUP` (or an explicit call): read even if nothing changed.
    Signal,
}

/// The result of one reload attempt.
#[derive(Debug)]
pub enum Outcome {
    /// The file did not change; nothing was read.
    Unchanged,
    /// The new file is valid and is now the active config.
    Applied {
        config: Arc<Config>,
        warnings: Vec<Problem>,
        loaded_at: SystemTime,
        /// Keys whose new value only takes effect after a restart.
        needs_restart: Vec<&'static str>,
    },
    /// The new file is invalid; the last good config stays active.
    Rejected(Vec<Problem>),
}

/// Holds the active config and re-reads its file on demand.
#[derive(Debug)]
pub struct Reloader {
    path: PathBuf,
    stamp: Option<Stamp>,
    current: Arc<Config>,
    loaded_at: SystemTime,
}

impl Reloader {
    /// Loads the file for the first time. An `Err` means the process must not
    /// start (exit code 2).
    pub fn start(path: impl Into<PathBuf>) -> Result<(Self, Vec<Problem>), Vec<Problem>> {
        let path = path.into();
        let stamp = stamp(&path);
        let Loaded {
            config,
            warnings,
            loaded_at,
        } = crate::load(&path)?;
        let reloader = Self {
            path,
            stamp,
            current: Arc::new(config),
            loaded_at,
        };
        Ok((reloader, warnings))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The active (last good) config.
    pub fn current(&self) -> Arc<Config> {
        Arc::clone(&self.current)
    }

    /// When the active config was read.
    pub fn loaded_at(&self) -> SystemTime {
        self.loaded_at
    }

    /// Reloads if the file changed since the last attempt.
    pub fn poll(&mut self) -> Outcome {
        if stamp(&self.path) == self.stamp {
            return Outcome::Unchanged;
        }
        self.reload()
    }

    /// Reads the file now, whether or not it changed.
    pub fn reload(&mut self) -> Outcome {
        // Stamp first: a write that lands after this point changes the stamp
        // again, so the next poll reads the file once more.
        self.stamp = stamp(&self.path);
        match crate::load(&self.path) {
            Ok(Loaded {
                config,
                warnings,
                loaded_at,
            }) => {
                let needs_restart = needs_restart(&self.current, &config);
                self.current = Arc::new(config);
                self.loaded_at = loaded_at;
                Outcome::Applied {
                    config: Arc::clone(&self.current),
                    warnings,
                    loaded_at,
                    needs_restart,
                }
            }
            Err(problems) => Outcome::Rejected(problems),
        }
    }

    /// Runs the reloader on the current Tokio runtime: a poll every `interval`
    /// and a forced reload on `SIGHUP`. Every attempt except
    /// [`Outcome::Unchanged`] is passed to `on_event`, which swaps the config
    /// on `Applied` and logs `Rejected` in full.
    ///
    /// The `SIGHUP` handler is installed before this returns, so a signal sent
    /// afterwards is never lost. Must be called inside a runtime.
    pub fn spawn<F>(
        mut self,
        interval: Duration,
        mut on_event: F,
    ) -> std::io::Result<tokio::task::JoinHandle<()>>
    where
        F: FnMut(Trigger, Outcome) + Send + 'static,
    {
        let mut hangup = Hangup::new()?;
        Ok(tokio::spawn(async move {
            let mut tick = tokio::time::interval(interval);
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            tick.tick().await; // the first tick is immediate; the file was just read
            loop {
                let (trigger, outcome) = tokio::select! {
                    _ = tick.tick() => (Trigger::Changed, self.poll()),
                    () = hangup.recv() => (Trigger::Signal, self.reload()),
                };
                if !matches!(outcome, Outcome::Unchanged) {
                    on_event(trigger, outcome);
                }
            }
        }))
    }
}

/// Settings read once at start.
fn needs_restart(old: &Config, new: &Config) -> Vec<&'static str> {
    let mut keys = Vec::new();
    if old.listen.get_ref() != new.listen.get_ref() {
        keys.push("listen");
    }
    if old.data_dir != new.data_dir {
        keys.push("data_dir");
    }
    // The proxy list is attached to the router once (R0 security review m1).
    let proxies = |c: &Config| -> Vec<String> {
        c.trusted_proxies
            .iter()
            .map(|p| p.get_ref().clone())
            .collect()
    };
    if proxies(old) != proxies(new) {
        keys.push("trusted_proxies");
    }
    // Sign-in is wired into the router once.
    if old.account.enabled != new.account.enabled {
        keys.push("account.enabled");
    }
    keys
}

#[cfg(unix)]
struct Hangup(tokio::signal::unix::Signal);

#[cfg(unix)]
impl Hangup {
    fn new() -> std::io::Result<Self> {
        use tokio::signal::unix::{SignalKind, signal};
        signal(SignalKind::hangup()).map(Self)
    }

    async fn recv(&mut self) {
        if self.0.recv().await.is_none() {
            std::future::pending::<()>().await;
        }
    }
}

#[cfg(not(unix))]
struct Hangup;

#[cfg(not(unix))]
impl Hangup {
    fn new() -> std::io::Result<Self> {
        Ok(Self)
    }

    async fn recv(&mut self) {
        std::future::pending::<()>().await;
    }
}
