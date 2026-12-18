//! Reload keeps the last good config: driven by hand, by the poll loop and by
//! `SIGHUP`, on a temporary file.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use qdash_config::reload::{Outcome, Reloader, Trigger};

const GOOD: &str = r#"public_origin = "https://qhome.cloud"
place = { name = { vi = "TP.HCM", en = "Ho Chi Minh City" }, lat = 10.7769, lon = 106.7009 }
"#;

/// A file in a fresh temporary directory, removed on drop.
struct TempConfig {
    dir: PathBuf,
    path: PathBuf,
}

impl TempConfig {
    fn new(content: &str) -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "qdash-config-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("qdash.toml");
        let t = Self { dir, path };
        t.write(content);
        t
    }

    /// Replaces the file the way editors and installers do: write, then rename.
    fn write(&self, content: &str) {
        let tmp = self.dir.join("qdash.toml.new");
        std::fs::write(&tmp, content).unwrap();
        std::fs::rename(&tmp, &self.path).unwrap();
    }
}

impl Drop for TempConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn with_listen(port: u16) -> String {
    format!("listen = \"127.0.0.1:{port}\"\n{GOOD}")
}

fn port(r: &Reloader) -> u16 {
    r.current().listen_addr().port()
}

#[test]
fn bad_file_keeps_the_last_good_config() {
    let file = TempConfig::new(&with_listen(8080));
    let (mut r, warnings) = Reloader::start(&file.path).unwrap();
    assert!(warnings.is_empty());
    assert!(matches!(r.poll(), Outcome::Unchanged));

    // Invalid: rejected, the old config stays, and it is reported only once.
    file.write("public_origin = \"http://qhome.cloud\"\n");
    match r.poll() {
        Outcome::Rejected(problems) => assert!(!problems.is_empty()),
        other => panic!("expected Rejected, got {other:?}"),
    }
    assert_eq!(port(&r), 8080);
    assert!(matches!(r.poll(), Outcome::Unchanged));

    // Missing (mid-replace): rejected, old config stays.
    std::fs::remove_file(&file.path).unwrap();
    assert!(matches!(r.poll(), Outcome::Rejected(_)));
    assert_eq!(port(&r), 8080);

    // Valid again: applied, and the listen change is flagged.
    file.write(&with_listen(9090));
    match r.poll() {
        Outcome::Applied {
            config,
            needs_restart,
            ..
        } => {
            assert_eq!(config.listen_addr().port(), 9090);
            assert_eq!(needs_restart, ["listen"]);
        }
        other => panic!("expected Applied, got {other:?}"),
    }
    assert_eq!(port(&r), 9090);
}

#[test]
fn a_trusted_proxy_change_needs_a_restart() {
    let file = TempConfig::new(&format!("trusted_proxies = [\"127.0.0.1\"]\n{GOOD}"));
    let (mut r, _) = Reloader::start(&file.path).unwrap();
    file.write(&format!("trusted_proxies = [\"::1\"]\n{GOOD}"));
    match r.poll() {
        Outcome::Applied { needs_restart, .. } => assert_eq!(needs_restart, ["trusted_proxies"]),
        other => panic!("expected Applied, got {other:?}"),
    }
}

#[test]
fn forced_reload_reads_an_unchanged_file() {
    let file = TempConfig::new(GOOD);
    let (mut r, _) = Reloader::start(&file.path).unwrap();
    match r.reload() {
        Outcome::Applied { needs_restart, .. } => assert!(needs_restart.is_empty()),
        other => panic!("expected Applied, got {other:?}"),
    }
}

#[test]
fn invalid_file_at_start_is_an_error() {
    let file = TempConfig::new("listen = 8080\n");
    let problems = Reloader::start(&file.path).unwrap_err();
    assert!(
        problems[0].message().contains("invalid type"),
        "{}",
        problems[0]
    );
}

#[tokio::test(flavor = "current_thread")]
async fn spawned_reloader_follows_the_file_and_sighup() {
    let file = TempConfig::new(&with_listen(8080));
    let (r, _) = Reloader::start(&file.path).unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let task = r
        .spawn(Duration::from_millis(20), move |trigger, outcome| {
            let port = match &outcome {
                Outcome::Applied { config, .. } => Some(config.listen_addr().port()),
                _ => None,
            };
            tx.send((trigger, port)).unwrap();
        })
        .unwrap();
    let next = async |rx: &mut tokio::sync::mpsc::UnboundedReceiver<_>| {
        tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("an event within 5 s")
            .unwrap()
    };

    file.write("this is not toml\n");
    assert_eq!(next(&mut rx).await, (Trigger::Changed, None));
    file.write(&with_listen(9090));
    assert_eq!(next(&mut rx).await, (Trigger::Changed, Some(9090)));

    // SIGHUP reads the file even though it did not change.
    #[cfg(unix)]
    {
        let status = std::process::Command::new("kill")
            .args(["-HUP", &std::process::id().to_string()])
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(next(&mut rx).await, (Trigger::Signal, Some(9090)));
    }
    task.abort();
}
