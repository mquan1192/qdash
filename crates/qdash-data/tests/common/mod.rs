//! What the source tests share: fixtures, a loopback upstream that answers
//! by path, and one source run through the hub at the test clock.
#![allow(dead_code, reason = "each test file uses its own part")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use qdash_config::Config;
use qdash_data::clock::{Clock, FakeClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::{Hub, SlotHandle};
use qdash_data::sources::{self, Overrides, Slots};
use qdash_data::store::Store;
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// The fixtures' reference clock (10:12 at +07:00 on 2026-12-17).
pub const NOW: &str = "2026-12-17T03:12:00Z";

pub fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `tests/fixtures/<path>`.
pub fn fixture(path: &str) -> Vec<u8> {
    let path = repo().join("tests/fixtures").join(path);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub fn golden(name: &str) -> serde_json::Value {
    serde_json::from_slice(&fixture(&format!("golden/{name}.json"))).unwrap()
}

/// The example config with its `[sources]` replaced by `sources`.
pub fn config(sources: &str) -> Config {
    let example = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    let (head, rest) = example.split_once("[sources]").unwrap();
    let mark = "# Days off the Government sets";
    let tail = &rest[rest.find(mark).unwrap()..];
    let text = format!("{head}[sources]\n{sources}\n\n{tail}");
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

/// What the upstream answers on one path.
#[derive(Clone)]
pub struct Page {
    pub status: u16,
    pub body: Vec<u8>,
    /// Sent as `ETag`; a request that names it gets a 304.
    pub etag: Option<&'static str>,
}

impl Page {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            etag: None,
        }
    }

    pub fn status(status: u16) -> Self {
        Self {
            status,
            ..Self::ok("")
        }
    }
}

/// A loopback server: pages by path (404 without one) and the requests seen.
#[derive(Clone, Default)]
pub struct Upstream {
    pub pages: Arc<Mutex<BTreeMap<String, Page>>>,
    /// `"<path>"`, `"<path> 304"`, …, in order.
    pub seen: Arc<Mutex<Vec<String>>>,
    pub agents: Arc<Mutex<Vec<String>>>,
}

impl Upstream {
    pub fn set(&self, name: &str, page: Page) {
        self.pages.lock().unwrap().insert(format!("/{name}"), page);
    }

    pub fn seen(&self) -> Vec<String> {
        std::mem::take(&mut *self.seen.lock().unwrap())
    }

    /// Starts it; the base address, without a final slash.
    pub async fn start(&self) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let me = self.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    return;
                };
                let me = me.clone();
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 1024];
                    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        match sock.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buf.extend_from_slice(&chunk[..n]),
                        }
                    }
                    let head = String::from_utf8_lossy(&buf).into_owned();
                    let field = |name: &str| {
                        head.lines()
                            .filter_map(|l| l.split_once(": "))
                            .find(|(k, _)| k.eq_ignore_ascii_case(name))
                            .map(|(_, v)| v.to_owned())
                    };
                    let path = head.split(' ').nth(1).unwrap_or("/").to_owned();
                    let page = me.pages.lock().unwrap().get(&path).cloned();
                    let mut page = page.unwrap_or_else(|| Page::status(404));
                    if page.etag.is_some() && field("if-none-match").as_deref() == page.etag {
                        page = Page {
                            etag: page.etag,
                            ..Page::status(304)
                        };
                    }
                    me.agents
                        .lock()
                        .unwrap()
                        .push(field("user-agent").unwrap_or_default());
                    me.seen.lock().unwrap().push(match page.status {
                        200 => path,
                        s => format!("{path} {s}"),
                    });
                    let etag = page
                        .etag
                        .map(|e| format!("etag: {e}\r\n"))
                        .unwrap_or_default();
                    let head = format!(
                        "HTTP/1.1 {} X\r\n{etag}content-length: {}\r\nconnection: close\r\n\r\n",
                        page.status,
                        page.body.len()
                    );
                    let _ = sock.write_all(head.as_bytes()).await;
                    let _ = sock.write_all(&page.body).await;
                    let _ = sock.shutdown().await;
                });
            }
        });
        base
    }
}

/// One source run by the hub at the test clock.
pub struct Rig<V> {
    pub clock: Arc<FakeClock>,
    pub hub: Hub,
    pub slot: SlotHandle<V>,
}

/// A hub at `now` that may call loopback servers.
pub fn hub(now: &str, store: Store) -> (Arc<FakeClock>, Hub) {
    let clock = FakeClock::new(ts(now));
    let http = Http::with_roots(
        HttpOptions {
            allow_loopback_http: true,
            ..HttpOptions::default()
        },
        rustls::RootCertStore::empty(),
    );
    let hub = Hub::new(clock.clone(), http, store, Zone::VIETNAM);
    (clock, hub)
}

impl<V: Serialize> Rig<V> {
    /// `[sources]` is `<id> = { mode = "native" <more> }`, read from `base`.
    pub async fn start(
        (id, more): (&str, &str),
        base: String,
        store: Store,
        now: &str,
        slot: impl Fn(Slots) -> Option<SlotHandle<V>>,
    ) -> Self {
        let (clock, hub) = hub(now, store);
        let overrides = Overrides {
            urls: vec![(id.into(), base)],
            never: Vec::new(),
        };
        let config = config(&format!("{id} = {{ mode = \"native\"{more} }}"));
        let slot = slot(sources::apply(&hub, &config, &overrides)).unwrap();
        let rig = Self { clock, hub, slot };
        rig.asleep().await;
        rig
    }

    /// Waits until an attempt is over and the job sleeps until the next.
    async fn asleep(&self) {
        for _ in 0..2000 {
            let s = self.slot.snapshot();
            if (s.checked_at.is_some() || s.error.is_some()) && self.clock.sleepers() >= 1 {
                tokio::time::sleep(Duration::from_millis(10)).await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        panic!("the job did not finish an attempt");
    }

    /// Moves the clock and waits for the attempt that falls due.
    pub async fn pass(&self, minutes: u64) {
        self.clock.advance(Duration::from_secs(minutes * 60));
        let now = self.clock.now();
        for _ in 0..2000 {
            tokio::time::sleep(Duration::from_millis(2)).await;
            // A sleeper alone proves nothing: a running attempt's time limit
            // sleeps on the same clock.
            if self.slot.snapshot().checked_at == Some(now) && self.clock.sleepers() >= 1 {
                return;
            }
        }
        panic!("the job did not finish an attempt after {minutes} min");
    }

    /// Moves the clock by less than the pause: no attempt falls due.
    pub async fn rest(&self, minutes: u64) {
        let before = self.slot.snapshot().checked_at;
        self.clock.advance(Duration::from_secs(minutes * 60));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(self.slot.snapshot().checked_at, before, "an attempt ran");
    }

    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }
}
