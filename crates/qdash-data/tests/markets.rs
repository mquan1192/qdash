//! The markets adapter (R1-06) against the `markets` fixtures of
//! `tests/fixtures/upstream/`: decoding and ranges without a network, then
//! the whole adapter through the hub against a loopback server (three rows
//! with their own limits, a bad row beside good ones, `generatedAt` never a
//! row's time).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::date;
use qdash_config::Config;
use qdash_data::clock::{Clock, FakeClock, Zone};
use qdash_data::http::{ErrorKind, Http, HttpOptions};
use qdash_data::hub::{Hub, Part, SlotHandle};
use qdash_data::source::{State, parse_feed_file};
use qdash_data::sources::markets::{
    self, ChangeFrom, FUEL, Markets, Per, USD_GOLD, decode, is_empty,
};
use qdash_data::sources::{self, Overrides};
use qdash_data::store::Store;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const NOW: &str = "2026-12-17T03:12:00Z";

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(repo().join("tests/fixtures/upstream/markets").join(name)).unwrap()
}

fn json_of(name: &str) -> Value {
    parse_feed_file(&fixture(name), markets::GLOBAL).unwrap()
}

/// `ok.js` with `edit` applied, decoded at the test clock.
fn decoded(edit: impl FnOnce(&mut Value)) -> Result<Markets, ErrorKind> {
    let mut v = json_of("ok.js");
    edit(&mut v);
    decode(v, ts(NOW)).map(|f| f.value).map_err(|e| e.kind())
}

/// One row edited, the file still good: the row is dropped, nothing else.
fn row_dropped(row: &str, edit: impl FnOnce(&mut Value)) {
    let m = decoded(|v| edit(&mut v[row])).unwrap();
    assert_eq!(
        [m.usd.is_some(), m.gold.is_some(), m.fuel.is_some()],
        ["usd", "gold", "fuel"].map(|r| r != row),
        "row {row}"
    );
}

#[test]
fn ok_fixture_decodes_three_rows_with_their_own_times() {
    let f = decode(json_of("ok.js"), ts(NOW)).unwrap();
    let m = &f.value;
    let (usd, gold, fuel) = (
        m.usd.as_ref().unwrap(),
        m.gold.as_ref().unwrap(),
        m.fuel.as_ref().unwrap(),
    );
    // Microseconds and a numeric offset parsed; `generatedAt` (03:00:04) is
    // not any row's time. The bank's time stays apart from the row's.
    assert_eq!(usd.fetched_at, ts("2026-12-17T03:00:02.110934Z"));
    assert_eq!(usd.quoted_at, ts("2026-12-17T02:58:00Z"));
    assert_ne!(usd.quoted_at, usd.fetched_at);
    assert_eq!(gold.fetched_at, ts("2026-12-17T03:00:02.110934Z"));
    assert_eq!(fuel.fetched_at, ts("2026-12-17T01:30:01.902211Z"));
    assert_eq!(f.as_of, usd.fetched_at, "the slot follows the newest row");
    assert_eq!((usd.buy, usd.transfer, usd.sell), (25_880, 25_910, 26_290));
    assert_eq!(
        (usd.change, usd.change_from),
        (Some(30), Some(ChangeFrom::DayOpen))
    );
    assert_eq!(
        (gold.buy, gold.sell, gold.per),
        (131_500_000, 135_500_000, Per::Luong)
    );
    assert_eq!(gold.product.as_deref(), Some("Vàng miếng SJC 999.9"));
    assert_eq!(
        (gold.change, gold.change_from),
        (Some(500_000), Some(ChangeFrom::DayOpen))
    );
    // E10 RON 95-V: `ron95v`, against the price before the last adjustment.
    assert_eq!((fuel.price, fuel.per), (21_030, Per::Litre));
    assert_eq!(fuel.change, Some(-690));
    assert_eq!(fuel.changed_on, Some(date(2026, 12, 11)));
    assert!(!is_empty(m));
}

#[test]
fn the_other_fixtures_decode_or_not_as_documented() {
    // `old.js`: valid, `dayOpen` has no prices, so no change is shown.
    let f = decode(json_of("old.js"), ts(NOW)).unwrap();
    let (usd, gold, fuel) = (
        f.value.usd.unwrap(),
        f.value.gold.unwrap(),
        f.value.fuel.unwrap(),
    );
    assert_eq!(f.as_of, ts("2026-12-16T18:00:03.551200Z"));
    assert_eq!((usd.change, usd.change_from), (None, None));
    assert_eq!((gold.change, gold.change_from), (None, None));
    assert_eq!(usd.quoted_at, ts("2026-12-16T09:45:00Z"));
    assert_eq!(fuel.fetched_at, ts("2026-12-08T02:00:05.300400Z"));
    // Fuel keeps its change: it has its own basis.
    assert_eq!(fuel.change, Some(-690));

    // `usd-old.js`: only the USD row is old; no USD open, so no USD change.
    let m = decode(json_of("usd-old.js"), ts(NOW)).unwrap().value;
    assert_eq!(m.usd.unwrap().change, None);
    assert_eq!(m.gold.unwrap().change, Some(500_000));
    assert!(decode(json_of("fuel-old.js"), ts(NOW)).is_ok());

    // `gold-bad.js`: buy above sell drops the gold row, the others stay.
    let m = decode(json_of("gold-bad.js"), ts(NOW)).unwrap().value;
    assert!(m.usd.is_some() && m.gold.is_none() && m.fuel.is_some());

    // `empty.js`: three null rows is not a value; `bad.js`: wrong name and
    // a cut body, rejected before decoding.
    assert_eq!(
        decode(json_of("empty.js"), ts(NOW)).unwrap_err().kind(),
        ErrorKind::Invalid
    );
    assert_eq!(
        parse_feed_file(&fixture("bad.js"), markets::GLOBAL)
            .unwrap_err()
            .kind(),
        ErrorKind::Parse
    );
    assert!(is_empty(&Markets {
        usd: None,
        gold: None,
        fuel: None
    }));
}

#[test]
fn usd_ranges_drop_only_the_usd_row() {
    for (key, value) in [
        ("buy", json!(9_999)),
        ("buy", json!(25_880.5)),
        ("buy", json!("25880")),
        ("buy", json!(25_911)),
        ("transfer", json!(25_879)),
        ("transfer", json!(26_291)),
        ("sell", json!(100_001)),
        ("sell", json!(null)),
        ("fetchedAt", json!("2026-12-17T10:17:01+07:00")),
        ("fetchedAt", json!("this morning")),
        ("quotedAt", json!("2026-12-10T10:00:00+07:00")),
        ("quotedAt", json!("2026-12-17T10:06:00+07:00")),
        ("quotedAt", json!(5)),
    ] {
        row_dropped("usd", |r| r[key] = value.clone());
    }
    row_dropped("usd", |r| {
        r.as_object_mut().unwrap().remove("quotedAt");
    });
    // The bounds themselves are fine; a weekend quote may be days old.
    let m = decoded(|v| {
        v["usd"]["buy"] = json!(10_000);
        v["usd"]["transfer"] = json!(10_000);
        v["usd"]["sell"] = json!(100_000);
        v["usd"]["quotedAt"] = json!("2026-12-10T10:17:00+07:00");
        v["usd"]["fetchedAt"] = json!("2026-12-17T10:17:00+07:00");
    })
    .unwrap();
    assert_eq!(m.usd.unwrap().sell, 100_000);
}

#[test]
fn gold_ranges_drop_only_the_gold_row() {
    for (key, value) in [
        ("buy", json!(9_999_999)),
        ("buy", json!(135_500_001)),
        ("sell", json!(1_000_000_001)),
        ("sell", json!(131_499_999)),
        ("sell", json!(135.5)),
        ("buy", json!("131500000")),
        ("fetchedAt", json!("2026-12-17T12:00:00+07:00")),
    ] {
        row_dropped("gold", |r| r[key] = value.clone());
    }
    // `product` is optional text of up to 80 characters; else it is left out.
    let g = |p: Value| {
        decoded(|v| v["gold"]["product"] = p)
            .unwrap()
            .gold
            .unwrap()
            .product
    };
    assert_eq!(g(json!("x".repeat(80))), Some("x".repeat(80)));
    assert_eq!(g(json!("x".repeat(81))), None);
    assert_eq!(g(json!(7)), None);
    assert_eq!(g(json!(null)), None);
    let m = decoded(|v| {
        v["gold"]["buy"] = json!(10_000_000);
        v["gold"]["sell"] = json!(1_000_000_000);
    })
    .unwrap();
    assert_eq!(m.gold.unwrap().sell, 1_000_000_000);
}

#[test]
fn fuel_ranges_drop_only_the_fuel_row() {
    for (key, value) in [
        ("ron95v", json!(9_999)),
        ("ron95v", json!(60_001)),
        ("ron95v", json!("21030")),
        ("ron95v", json!(null)),
        ("ron95", json!(60_001)),
        ("e5ron92", json!(9_999)),
        ("zone", json!(2)),
        ("zone", json!("1")),
        ("fetchedAt", json!("2026-12-17T12:00:00+07:00")),
    ] {
        row_dropped("fuel", |r| r[key] = value.clone());
    }
    // The older shape, without `ron95v`, is an invalid row.
    row_dropped("fuel", |r| {
        r.as_object_mut().unwrap().remove("ron95v");
    });
    row_dropped("fuel", |r| {
        r.as_object_mut().unwrap().remove("zone");
    });
    // `ron95` and `e5ron92` are optional.
    let m = decoded(|v| {
        let f = v["fuel"].as_object_mut().unwrap();
        f.remove("ron95");
        f.remove("e5ron92");
    })
    .unwrap();
    assert_eq!(m.fuel.unwrap().price, 21_030);
}

#[test]
fn a_null_missing_or_odd_row_is_just_no_row() {
    for edit in [
        (|v: &mut Value| v["gold"] = json!(null)) as fn(&mut Value),
        |v| {
            v.as_object_mut().unwrap().remove("gold");
        },
        |v| v["gold"] = json!("PNJ"),
        |v| v["gold"] = json!([]),
    ] {
        let m = decoded(edit).unwrap();
        assert!(m.usd.is_some() && m.gold.is_none() && m.fuel.is_some());
    }
    // Every row bad is a failed read; so is a file that is not an object.
    let all = decoded(|v| {
        v["usd"] = json!(null);
        v["gold"]["buy"] = json!(1);
        v["fuel"]["zone"] = json!(3);
    });
    assert_eq!(all.unwrap_err(), ErrorKind::Invalid);
    assert!(decode(json!([]), ts(NOW)).is_err());
}

#[test]
fn generated_at_is_checked_but_is_no_rows_time() {
    // Up to 5 min ahead is clock skew; more rejects the whole file.
    assert!(decoded(|v| v["generatedAt"] = json!("2026-12-17T03:17:00.000000+00:00")).is_ok());
    for bad in [
        json!("2026-12-17T03:17:01.000000+00:00"),
        json!("soon"),
        json!(null),
    ] {
        assert_eq!(
            decoded(|v| v["generatedAt"] = bad.clone()).unwrap_err(),
            ErrorKind::Invalid
        );
    }
    // With every row old, `generatedAt` stays fresh and `as_of` stays old.
    let f = decode(json_of("old.js"), ts(NOW)).unwrap();
    assert_eq!(f.as_of, ts("2026-12-16T18:00:03.551200Z"));
    assert_ne!(f.as_of, ts("2026-12-17T03:00:04.218765Z"));
}

#[test]
fn changes_need_todays_open_and_a_usable_basis() {
    let usd = |edit: fn(&mut Value)| decoded(edit).unwrap().usd.unwrap().change;
    assert_eq!(usd(|_| {}), Some(30));
    assert_eq!(usd(|v| v["dayOpen"]["date"] = json!("2026-12-16")), None);
    assert_eq!(usd(|v| v["dayOpen"]["date"] = json!("17/12")), None);
    assert_eq!(usd(|v| v["dayOpen"]["usdSell"] = json!(9_000)), None);
    assert_eq!(usd(|v| v["dayOpen"]["usdSell"] = json!("26260")), None);
    assert_eq!(usd(|v| v["dayOpen"] = json!(null)), None);
    assert_eq!(usd(|v| v["dayOpen"]["usdSell"] = json!(26_300)), Some(-10));
    // Gold has its own open; a missing one hides only the gold change.
    let m = decoded(|v| {
        v["dayOpen"].as_object_mut().unwrap().remove("goldSell");
    })
    .unwrap();
    assert_eq!(m.gold.unwrap().change, None);
    assert_eq!(m.usd.unwrap().change, Some(30));
    // Fuel: the previous adjustment, never dated in the future.
    let fuel = |edit: fn(&mut Value)| {
        let f = decoded(edit).unwrap().fuel.unwrap();
        (f.change, f.changed_on)
    };
    assert_eq!(fuel(|_| {}), (Some(-690), Some(date(2026, 12, 11))));
    assert_eq!(
        fuel(|v| v["fuelPrevious"]["changedOn"] = json!("2026-12-18")),
        (None, None)
    );
    assert_eq!(
        fuel(|v| v["fuelPrevious"]["ron95v"] = json!(900)),
        (None, None)
    );
    assert_eq!(fuel(|v| v["fuelPrevious"] = json!(null)), (None, None));
    assert_eq!(
        fuel(|v| {
            v.as_object_mut().unwrap().remove("fuelPrevious");
        }),
        (None, None)
    );
    assert_eq!(
        fuel(|v| v["fuelPrevious"]["ron95v"] = json!(21_030)),
        (Some(0), Some(date(2026, 12, 11)))
    );
}

// ---------------------------------------------------------------------------
// The whole adapter through the hub, against a loopback server.
// ---------------------------------------------------------------------------

/// Serves whatever `body` holds, as a 200.
async fn serve(body: Arc<Mutex<Vec<u8>>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!(
        "http://{}/qhome-vn-markets.js",
        listener.local_addr().unwrap()
    );
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let body = body.lock().unwrap().clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match sock.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                let head = format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(&body).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    url
}

fn config() -> Config {
    let example = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    let head = &example[..example.find("[sources]").unwrap()];
    let apps =
        "# ---------------------------------------------------------------------------\n# Apps";
    let tail = &example[example.find(apps).unwrap()..];
    let sources =
        r#"markets = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-vn-markets.js" }"#;
    let text = format!("{head}[sources]\n{sources}\n{tail}");
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

fn feed(json: &Value) -> Vec<u8> {
    format!("globalThis.{}={json};\n", markets::GLOBAL).into_bytes()
}

struct Rig {
    clock: Arc<FakeClock>,
    _hub: Hub,
    slot: SlotHandle<Markets>,
    body: Arc<Mutex<Vec<u8>>>,
}

impl Rig {
    async fn start(first: &str) -> Self {
        Self::start_with(fixture(first)).await
    }

    async fn start_with(first: Vec<u8>) -> Self {
        let body = Arc::new(Mutex::new(first));
        let url = serve(body.clone()).await;
        let clock = FakeClock::new(ts(NOW));
        let http = Http::with_roots(
            HttpOptions {
                allow_loopback_http: true,
                ..HttpOptions::default()
            },
            rustls::RootCertStore::empty(),
        );
        let hub = Hub::new(clock.clone(), http, Store::in_memory(), Zone::VIETNAM);
        let overrides = Overrides {
            urls: vec![("markets".into(), url)],
            never: Vec::new(),
        };
        let slots = sources::apply(&hub, &config(), &overrides);
        let slot = slots.markets.unwrap();
        let rig = Self {
            clock,
            _hub: hub,
            slot,
            body,
        };
        rig.settle(None).await;
        rig
    }

    /// Waits until an attempt at `at` (default: the first one) finished and
    /// the job is asleep until its next one.
    async fn settle(&self, at: Option<Timestamp>) {
        for _ in 0..2000 {
            let s = self.slot.snapshot();
            let done = match at {
                Some(t) => s.checked_at == Some(t),
                None => s.checked_at.is_some() || s.error.is_some(),
            };
            if done && self.clock.sleepers() >= 1 {
                tokio::time::sleep(Duration::from_millis(10)).await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("the markets job did not finish its attempt");
    }

    /// Serves `next`, lets the refresh interval pass and waits for the read.
    async fn read_again(&self, next: Vec<u8>) {
        *self.body.lock().unwrap() = next;
        self.clock.advance(Duration::from_secs(11 * 60));
        self.settle(Some(self.clock.now())).await;
    }

    fn states_at(&self, now: Timestamp) -> [State; 3] {
        let s = self.slot.snapshot_at(now);
        [
            s.part(now, USD_GOLD, |m: &Markets| {
                m.usd.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
            })
            .state,
            s.part(now, USD_GOLD, |m: &Markets| {
                m.gold.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
            })
            .state,
            s.part(now, FUEL, |m: &Markets| {
                m.fuel.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
            })
            .state,
        ]
    }

    fn states(&self) -> [State; 3] {
        self.states_at(self.clock.now())
    }

    fn held(&self) -> Markets {
        self.slot.snapshot().value.unwrap().value.clone()
    }
}

use State::{Expired, Fresh, Stale};

#[tokio::test]
async fn each_row_ages_on_its_own_clock() {
    let r = Rig::start("ok.js").await;
    assert_eq!(r.states(), [Fresh, Fresh, Fresh]);
    let now = r.clock.now();
    let env = r.slot.snapshot_at(now).part(now, USD_GOLD, |m: &Markets| {
        m.usd.as_ref().map(|u| Part::of(u, Some(u.fetched_at)))
    });
    assert_eq!(env.as_of.as_deref(), Some("2026-12-17T03:00:02Z"));
    assert_eq!(
        (env.stale_after_s, env.expire_after_s),
        (Some(6 * 3600), Some(72 * 3600))
    );
    let value = env.value.unwrap();
    assert_eq!(value["sell"], 26_290);
    assert_eq!(value["quoted_at"], "2026-12-17T02:58:00Z");
    assert_eq!(value["fetched_at"], "2026-12-17T03:00:02.110934Z");
    let fuel = r.slot.snapshot_at(now).part(now, FUEL, |m: &Markets| {
        m.fuel.as_ref().map(|f| Part::of(f, Some(f.fetched_at)))
    });
    assert_eq!(fuel.as_of.as_deref(), Some("2026-12-17T01:30:01Z"));
    assert_eq!(
        (fuel.stale_after_s, fuel.expire_after_s),
        (Some(8 * 86_400), Some(30 * 86_400))
    );

    // `old.js`: USD and gold 9 h old, petrol 9 days: all stale, none
    // expired, values still shown. The slot's `as_of` is the newest row's,
    // not `generatedAt`.
    let r = Rig::start("old.js").await;
    assert_eq!(r.states(), [Stale, Stale, Stale]);
    let s = r.slot.snapshot();
    assert_eq!(s.as_of, Some(ts("2026-12-16T18:00:03.551200Z")));
    assert!(s.value.is_some());

    // One old row does not age the others.
    let r = Rig::start("usd-old.js").await;
    assert_eq!(r.states(), [Stale, Fresh, Fresh]);
    let r = Rig::start("fuel-old.js").await;
    assert_eq!(r.states(), [Fresh, Fresh, Stale]);
}

#[tokio::test]
async fn limits_are_6_and_72_hours_and_8_and_30_days() {
    let r = Rig::start("ok.js").await;
    let at = |t: &str| r.states_at(ts(t));
    // USD and gold from 03:00:02.11 (whole seconds): stale after 6 h.
    assert_eq!(at("2026-12-17T09:00:02Z")[..2], [Fresh, Fresh]);
    assert_eq!(at("2026-12-17T09:00:05Z")[..2], [Stale, Stale]);
    // Expired after 72 h, and then the rows are withheld.
    assert_eq!(at("2026-12-20T03:00:02Z")[..2], [Stale, Stale]);
    assert_eq!(at("2026-12-20T03:00:05Z")[..2], [Expired, Expired]);
    let now = ts("2026-12-20T03:00:05Z");
    let usd = r.slot.snapshot_at(now).part(now, USD_GOLD, |m: &Markets| {
        m.usd.as_ref().map(|u| Part::of(u, Some(u.fetched_at)))
    });
    assert!(usd.value.is_none());
    // Petrol from 01:30:01.90: stale after 8 days, expired after 30; at the
    // 72 h mark it is still fresh.
    assert_eq!(at("2026-12-20T03:00:05Z")[2], Fresh);
    assert_eq!(at("2026-12-25T01:30:01Z")[2], Fresh);
    assert_eq!(at("2026-12-25T01:30:05Z")[2], Stale);
    assert_eq!(at("2027-01-16T01:30:01Z")[2], Stale);
    assert_eq!(at("2027-01-16T01:30:05Z")[2], Expired);
}

#[tokio::test]
async fn a_row_that_never_had_a_value_is_empty_and_the_rest_is_shown() {
    let r = Rig::start("gold-bad.js").await;
    let now = r.clock.now();
    let gold = r.slot.snapshot_at(now).part(now, USD_GOLD, |m: &Markets| {
        m.gold.as_ref().map(|g| Part::of(g, Some(g.fetched_at)))
    });
    assert_eq!(gold.state, State::Empty);
    assert!(gold.value.is_none());
    assert_eq!(r.states()[0], Fresh);
    assert_eq!(r.states()[2], Fresh);
    assert_eq!(r.slot.snapshot().state, Fresh);
}

#[tokio::test]
async fn an_unusable_first_file_is_empty() {
    // Three null rows: nothing to show, an `invalid` read.
    let r = Rig::start("empty.js").await;
    let s = r.slot.snapshot();
    assert!(s.value.is_none());
    assert_eq!(s.state, State::Empty);
    assert_eq!(s.error, Some(ErrorKind::Invalid));
    // Wrong global name and a cut body.
    let r = Rig::start("bad.js").await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Empty, Some(ErrorKind::Parse)));
}

/// `ok.js` with the USD row newer and priced differently.
fn newer_usd() -> Value {
    let mut v = json_of("ok.js");
    v["generatedAt"] = json!("2026-12-17T03:20:04.000000+00:00");
    v["usd"]["sell"] = json!(26_300);
    v["usd"]["transfer"] = json!(26_300);
    v["usd"]["fetchedAt"] = json!("2026-12-17T10:20:00.500000+07:00");
    v
}

#[tokio::test]
async fn one_bad_row_keeps_its_old_value_and_leaves_the_others_alone() {
    let r = Rig::start("ok.js").await;
    let first = r.held();

    // New USD; gold invalid (buy above sell); fuel `null`.
    let mut v = newer_usd();
    v["gold"]["buy"] = json!(999_000_000);
    v["fuel"] = json!(null);
    r.read_again(feed(&v)).await;
    let s = r.slot.snapshot();
    assert_eq!(s.error, None, "the file was good");
    let held = r.held();
    let usd = held.usd.as_ref().unwrap();
    assert_eq!((usd.sell, usd.change), (26_300, Some(40)));
    assert_eq!(usd.fetched_at, ts("2026-12-17T03:20:00.500Z"));
    assert_eq!(held.gold, first.gold, "the bad gold row kept its value");
    assert_eq!(held.fuel, first.fuel, "the null fuel row kept its value");
    assert_eq!(s.as_of, Some(usd.fetched_at));
    // USD is newer, gold and fuel keep their old times and age on them.
    assert_eq!(r.states(), [Fresh, Fresh, Fresh]);
    let late = ts("2026-12-17T09:30:00Z");
    assert_eq!(r.states_at(late), [Stale, Stale, Fresh]);

    // A row older than the held one never replaces it.
    let mut v = newer_usd();
    v["usd"]["sell"] = json!(27_000);
    v["usd"]["transfer"] = json!(27_000);
    v["usd"]["fetchedAt"] = json!("2026-12-17T10:10:00+07:00");
    v["gold"]["sell"] = json!(136_000_000);
    v["gold"]["fetchedAt"] = json!("2026-12-17T10:21:00+07:00");
    r.read_again(feed(&v)).await;
    let held = r.held();
    assert_eq!(held.usd.as_ref().unwrap().sell, 26_300);
    assert_eq!(held.gold.as_ref().unwrap().sell, 136_000_000);

    // A whole bad file keeps everything.
    let before = r.slot.snapshot().value.unwrap().json.clone();
    r.read_again(fixture("bad.js")).await;
    let s = r.slot.snapshot();
    assert_eq!(s.error, Some(ErrorKind::Parse));
    assert_eq!(s.value.unwrap().json, before);

    // A file with every row bad is a failed read; the held rows stay.
    let mut v = newer_usd();
    v["usd"] = json!(null);
    v["gold"]["buy"] = json!(1);
    v["fuel"]["zone"] = json!(9);
    r.read_again(feed(&v)).await;
    let s = r.slot.snapshot();
    assert_eq!(s.error, Some(ErrorKind::Invalid));
    assert_eq!(s.value.unwrap().json, before);
}

#[tokio::test]
async fn a_fresh_generated_at_does_not_freshen_old_rows() {
    // `generatedAt` is 03:00:04 and the clock 03:12, but both rows of the
    // old file were fetched 9 h ago: they stay stale, and a later read with
    // a newer `generatedAt` and the same rows changes nothing.
    let r = Rig::start("old.js").await;
    assert_eq!(r.states(), [Stale, Stale, Stale]);
    let mut v = json_of("old.js");
    v["generatedAt"] = json!("2026-12-17T03:21:00+00:00");
    r.read_again(feed(&v)).await;
    assert_eq!(r.states(), [Stale, Stale, Stale]);
    assert_eq!(
        r.slot.snapshot().as_of,
        Some(ts("2026-12-16T18:00:03.551200Z"))
    );
}
