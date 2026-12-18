//! The weather and air adapter (R1-05) against the `weather` fixtures of
//! `tests/fixtures/upstream/`: decoding and ranges without a network, then
//! the whole adapter through the hub against a loopback server (fresh,
//! stale, air with its own age, kept-old, empty).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use qdash_config::Config;
use qdash_data::clock::{Clock, FakeClock, Zone};
use qdash_data::http::{ErrorKind, Http, HttpOptions};
use qdash_data::hub::{Hub, Part, SlotHandle};
use qdash_data::source::{State, parse_feed_file};
use qdash_data::sources::weather::{self, AIR, AqiCategory, Outlook, Sky, WeatherFile, decode};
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
    std::fs::read(repo().join("tests/fixtures/upstream/weather").join(name)).unwrap()
}

fn json_of(name: &str) -> Value {
    parse_feed_file(&fixture(name), weather::GLOBAL).unwrap()
}

/// `ok.js` with `edit` applied, decoded at the test clock.
fn decoded(edit: impl FnOnce(&mut Value)) -> Result<WeatherFile, ErrorKind> {
    let mut v = json_of("ok.js");
    edit(&mut v);
    decode(v, ts(NOW)).map(|f| f.value).map_err(|e| e.kind())
}

fn rejected(edit: impl FnOnce(&mut Value)) {
    assert_eq!(decoded(edit).unwrap_err(), ErrorKind::Invalid);
}

#[test]
fn ok_fixture_decodes_with_every_block() {
    let f = decode(json_of("ok.js"), ts(NOW)).unwrap();
    // `as_of` is `generatedAt` (microseconds and a numeric offset parsed).
    assert_eq!(f.as_of, ts("2026-12-17T03:05:12.483920Z"));
    let w = &f.value.weather;
    assert_eq!(w.observed_at, Some(ts("2026-12-17T03:00:00Z")));
    assert_eq!(
        (w.now.temp_c, w.now.feels_c, w.now.humidity),
        (29.4, 32.1, 66)
    );
    assert_eq!((w.now.code, w.now.sky), (2, Sky::PartlyCloudy));
    assert_eq!(w.rain.next.len(), 6);
    assert_eq!(w.rain.next_6h, Outlook::Possible);
    assert_eq!(w.rain.hourly.as_ref().map(Vec::len), Some(12));
    let days = w.days.as_ref().unwrap();
    assert_eq!(days.len(), 3);
    assert_eq!((days[2].code, days[2].sky), (61, Sky::Rain));
    assert_eq!((days[0].high_c, days[0].low_c), (32, 24));
    let sun = w.sun.unwrap();
    assert_eq!(sun.sunrise, ts("2026-12-16T23:05:00Z"));
    assert_eq!(sun.sunset, ts("2026-12-17T10:34:00Z"));
    let air = f.value.air.as_ref().unwrap();
    assert_eq!(air.generated_at, ts("2026-12-17T03:05:14.120374Z"));
    assert_eq!((air.aqi, air.category), (74, AqiCategory::Moderate));
    assert_eq!(air.uv_max, Some(9.1));
    assert!(!weather::is_empty(&f.value));
}

#[test]
fn the_other_fixtures_decode_or_not_as_documented() {
    // `old.js` and `air-old.js` are valid: age is the state's business.
    assert!(decode(json_of("old.js"), ts(NOW)).is_ok());
    let f = decode(json_of("air-old.js"), ts(NOW)).unwrap();
    assert_eq!(f.as_of, ts("2026-12-17T03:05:12.483920Z"));
    assert_eq!(
        f.value.air.unwrap().generated_at,
        ts("2026-12-17T00:35:02.660811Z")
    );
    // `bad.js`: a string temperature, humidity 140, five rain hours and a
    // time 78 min ahead; `empty.js`: nothing at all.
    assert_eq!(
        decode(json_of("bad.js"), ts(NOW)).unwrap_err().kind(),
        ErrorKind::Invalid
    );
    assert_eq!(
        decode(json_of("empty.js"), ts(NOW)).unwrap_err().kind(),
        ErrorKind::Invalid
    );
}

#[test]
fn numbers_out_of_range_reject_the_file() {
    for (key, value) in [
        ("humidityPct", json!(101)),
        ("humidityPct", json!(-1)),
        ("humidityPct", json!(66.5)),
        ("temperatureC", json!(60.1)),
        ("temperatureC", json!(-20.1)),
        ("temperatureC", json!("29.4")),
        ("temperatureC", json!(null)),
        ("apparentTemperatureC", json!(75)),
        ("windKmh", json!(301)),
        ("windKmh", json!(-0.1)),
        ("precipitationMm", json!(500.1)),
        ("precipitationMm", json!(-1)),
        ("code", json!(100)),
        ("code", json!(-1)),
        ("timezone", json!("UTC")),
        ("generatedAt", json!("yesterday")),
        ("observedAt", json!("noon")),
    ] {
        rejected(|v| v[key] = value.clone());
    }
    // The bounds themselves are fine.
    let f = decoded(|v| {
        v["humidityPct"] = json!(100);
        v["temperatureC"] = json!(-20);
        v["windKmh"] = json!(300);
        v["precipitationMm"] = json!(500);
        v["code"] = json!(99);
    })
    .unwrap();
    assert_eq!(
        (f.weather.now.humidity, f.weather.now.sky),
        (100, Sky::Thunder)
    );
}

#[test]
fn rain_forecast_hours_are_six_hourly_checked_rows() {
    rejected(|v| {
        v["rainForecastHours"].as_array_mut().unwrap().pop();
    });
    rejected(|v| {
        let a = v["rainForecastHours"].as_array_mut().unwrap();
        a.push(a[0].clone());
    });
    rejected(|v| v["rainForecastHours"][2]["time"] = json!("2026-12-17T14:30:00+07:00"));
    rejected(|v| v["rainForecastHours"][0]["probabilityPct"] = json!(101));
    rejected(|v| v["rainForecastHours"][0]["precipitationMm"] = json!(-0.1));
    rejected(|v| v["rainForecastHours"][0]["code"] = json!(100));
    rejected(|v| v["rainForecastHours"] = json!("none"));
    // The first hour may not precede the observation hour.
    rejected(|v| v["observedAt"] = json!("2026-12-17T10:59:00+07:00"));
    // With no observation time there is nothing to compare.
    let f = decoded(|v| v["observedAt"] = json!("")).unwrap();
    assert_eq!(f.weather.observed_at, None);
    assert_eq!(f.weather.rain.next.len(), 6);
    // The sentence follows the highest probability.
    let pct = |p: u64| {
        decoded(|v| {
            for h in v["rainForecastHours"].as_array_mut().unwrap() {
                h["probabilityPct"] = json!(p);
            }
        })
        .unwrap()
        .weather
        .rain
        .next_6h
    };
    assert_eq!(
        [pct(0), pct(19), pct(20), pct(49), pct(50)].map(|o| o as u8),
        [
            Outlook::Unlikely as u8,
            Outlook::Unlikely as u8,
            Outlook::Possible as u8,
            Outlook::Possible as u8,
            Outlook::Likely as u8,
        ]
    );
}

#[test]
fn timestamps_ahead_are_rejected_and_observed_at_has_a_window() {
    // `generatedAt` up to 5 min ahead is clock skew; more is rejected.
    assert!(decoded(|v| v["generatedAt"] = json!("2026-12-17T03:17:00.000000+00:00")).is_ok());
    rejected(|v| v["generatedAt"] = json!("2026-12-17T03:17:01.000000+00:00"));
    rejected(|v| v["generatedAt"] = json!("2026-12-17T10:30:00.000000+07:00"));
    // `observedAt`: not more than 15 min after, not more than 3 h before.
    // (generatedAt 10:05:12 local.)
    assert!(decoded(|v| v["observedAt"] = json!("2026-12-17T10:20:00+07:00")).is_ok());
    rejected(|v| v["observedAt"] = json!("2026-12-17T10:21:00+07:00"));
    rejected(|v| v["observedAt"] = json!("2026-12-17T06:59:00+07:00"));
    assert!(decoded(|v| v["observedAt"] = json!("2026-12-17T07:10:00+07:00")).is_ok());
}

#[test]
fn unlisted_wmo_codes_are_unknown_not_rejected() {
    let f = decoded(|v| v["code"] = json!(77)).unwrap();
    assert_eq!((f.weather.now.code, f.weather.now.sky), (77, Sky::Unknown));
    for (code, sky) in [
        (0, Sky::Clear),
        (1, Sky::Clear),
        (3, Sky::Cloudy),
        (45, Sky::Fog),
        (53, Sky::Drizzle),
        (65, Sky::Rain),
        (81, Sky::Showers),
        (95, Sky::Thunder),
        (71, Sky::Unknown),
    ] {
        assert_eq!(weather::sky(code), sky, "code {code}");
    }
}

#[test]
fn each_optional_block_is_validated_on_its_own() {
    // Break one block at a time: only that block disappears.
    type Break = fn(&mut Value);
    let cases: [(&str, Break); 14] = [
        ("days: missing", |v| {
            v.as_object_mut().unwrap().remove("dailyForecast");
        }),
        ("days: two", |v| {
            v["dailyForecast"].as_array_mut().unwrap().pop();
        }),
        ("days: min above max", |v| {
            v["dailyForecast"][1]["minC"] = json!(40)
        }),
        ("days: pct", |v| {
            v["dailyForecast"][0]["rainPct"] = json!(101)
        }),
        ("days: not from today", |v| {
            v["dailyForecast"][0]["date"] = json!("2026-12-16")
        }),
        ("days: code", |v| v["dailyForecast"][2]["code"] = json!(100)),
        ("hourly: eleven", |v| {
            v["rainChartHours"].as_array_mut().unwrap().pop();
        }),
        ("hourly: gap", |v| {
            v["rainChartHours"][5]["time"] = json!("2026-12-17T16:00:00+07:00")
        }),
        ("hourly: string", |v| v["rainChartHours"] = json!("x")),
        ("sun: three days short", |v| v["solarDays"] = json!([])),
        ("sun: sunset 21:00", |v| {
            v["solarDays"][1]["sunset"] = json!("2026-12-17T21:00:00+07:00")
        }),
        // R1-21 M1 (d): a time at the end of jiff's range used to panic.
        ("sun: sunrise in 9999", |v| {
            v["solarDays"][1]["sunrise"] = json!("9999-12-30T21:00:00Z")
        }),
        ("sun: sunset at the range start", |v| {
            v["solarDays"][1]["sunset"] = json!("-009999-01-02T01:59:59Z")
        }),
        ("sun: no entry for today", |v| {
            for d in v["solarDays"].as_array_mut().unwrap() {
                d["date"] = json!("2026-12-01");
            }
        }),
    ];
    for (name, break_it) in cases {
        let f = decoded(break_it).unwrap_or_else(|e| panic!("{name}: file rejected {e:?}"));
        let w = &f.weather;
        let held = (w.days.is_some(), w.rain.hourly.is_some(), w.sun.is_some());
        let expect = match &name[..3] {
            "day" => (false, true, true),
            "hou" => (true, false, true),
            _ => (true, true, false),
        };
        assert_eq!(held, expect, "{name}");
        assert!(f.air.is_some(), "{name}: air untouched");
        assert_eq!(f.weather.rain.next.len(), 6, "{name}: core untouched");
    }
    // Everything optional broken at once: the core still stands.
    let f = decoded(|v| {
        let o = v.as_object_mut().unwrap();
        for k in [
            "dailyForecast",
            "rainChartHours",
            "solarDays",
            "air",
            "calendarDays",
        ] {
            o.remove(k);
        }
    })
    .unwrap();
    assert_eq!(f.weather.now.humidity, 66);
    assert!(f.weather.days.is_none() && f.weather.sun.is_none() && f.air.is_none());
    assert!(f.weather.rain.hourly.is_none());
}

#[test]
fn a_bad_air_block_drops_air_alone() {
    type Break = fn(&mut Value);
    let cases: [(&str, Break); 10] = [
        ("aqi 1000", |v| v["air"]["usAqi"] = json!(1000)),
        ("aqi negative", |v| v["air"]["usAqi"] = json!(-1)),
        ("aqi float", |v| v["air"]["usAqi"] = json!(74.5)),
        ("pm25", |v| v["air"]["pm25"] = json!(1000.1)),
        ("pm10 string", |v| v["air"]["pm10"] = json!("31.8")),
        ("uv", |v| v["air"]["uvIndex"] = json!(20.1)),
        ("uv max", |v| v["air"]["uvMaxToday"] = json!(-1)),
        ("future", |v| {
            v["air"]["generatedAt"] = json!("2026-12-17T03:18:00.000000+00:00")
        }),
        ("no time", |v| {
            v["air"].as_object_mut().unwrap().remove("generatedAt");
        }),
        ("not an object", |v| v["air"] = json!([1])),
    ];
    for (name, break_it) in cases {
        let f = decoded(break_it).unwrap_or_else(|e| panic!("{name}: file rejected {e:?}"));
        assert!(f.air.is_none(), "{name}");
        assert!(
            f.weather.days.is_some() && f.weather.sun.is_some(),
            "{name}"
        );
    }
    // Optional parts of the block: no observation, no daily maximum.
    let f = decoded(|v| {
        v["air"]["observedAt"] = json!("");
        v["air"].as_object_mut().unwrap().remove("uvMaxToday");
    })
    .unwrap();
    let air = f.air.unwrap();
    assert_eq!((air.observed_at, air.uv_max), (None, None));
    // The US EPA breakpoints.
    for (aqi, category) in [
        (0, AqiCategory::Good),
        (50, AqiCategory::Good),
        (51, AqiCategory::Moderate),
        (100, AqiCategory::Moderate),
        (101, AqiCategory::Sensitive),
        (150, AqiCategory::Sensitive),
        (151, AqiCategory::Unhealthy),
        (200, AqiCategory::Unhealthy),
        (201, AqiCategory::VeryUnhealthy),
        (300, AqiCategory::VeryUnhealthy),
        (301, AqiCategory::Hazardous),
        (999, AqiCategory::Hazardous),
    ] {
        assert_eq!(weather::category(aqi), category, "aqi {aqi}");
    }
}

// ---------------------------------------------------------------------------
// The whole adapter through the hub, against a loopback server.
// ---------------------------------------------------------------------------

/// Serves whatever `body` holds, as a 200.
async fn serve(body: Arc<Mutex<Vec<u8>>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/qhome-weather.js", listener.local_addr().unwrap());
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
        r#"weather = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-weather.js" }"#;
    let text = format!("{head}[sources]\n{sources}\n{tail}");
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

struct Rig {
    clock: Arc<FakeClock>,
    _hub: Hub,
    slot: SlotHandle<WeatherFile>,
    body: Arc<Mutex<Vec<u8>>>,
}

impl Rig {
    async fn start(first: &str) -> Self {
        let body = Arc::new(Mutex::new(fixture(first)));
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
            urls: vec![("weather".into(), url)],
            never: Vec::new(),
        };
        let slots = sources::apply(&hub, &config(), &overrides);
        let slot = slots.weather.unwrap();
        let rig = Self {
            clock,
            _hub: hub,
            slot,
            body,
        };
        rig.first_attempt().await;
        rig
    }

    /// Waits until the first attempt finished (good or failed) and the job
    /// is asleep until its next one.
    async fn first_attempt(&self) {
        for _ in 0..2000 {
            let s = self.slot.snapshot();
            if (s.checked_at.is_some() || s.error.is_some()) && self.clock.sleepers() >= 1 {
                tokio::time::sleep(Duration::from_millis(10)).await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("the weather job did not finish its first attempt");
    }

    fn states_at(&self, now: Timestamp) -> (State, State) {
        let s = self.slot.snapshot_at(now);
        let air = s.part(now, AIR, |f: &WeatherFile| {
            f.air.as_ref().map(|a| Part::of(a, Some(a.generated_at)))
        });
        (s.state, air.state)
    }

    fn states(&self) -> (State, State) {
        self.states_at(self.clock.now())
    }
}

#[tokio::test]
async fn ok_is_fresh_old_is_stale_and_air_ages_on_its_own() {
    let r = Rig::start("ok.js").await;
    assert_eq!(r.states(), (State::Fresh, State::Fresh));
    let now = r.clock.now();
    let env = r.slot.snapshot_at(now).envelope();
    assert_eq!(env.as_of.as_deref(), Some("2026-12-17T03:05:12Z"));
    assert_eq!(env.stale_after_s, Some(3600));

    let r = Rig::start("old.js").await;
    assert_eq!(r.states(), (State::Stale, State::Stale));
    assert!(r.slot.snapshot().value.is_some(), "stale is not withheld");

    // Weather fresh, air 157 min old: stale at 90 min, expired only at 6 h.
    let r = Rig::start("air-old.js").await;
    assert_eq!(r.states(), (State::Fresh, State::Stale));
    let now = r.clock.now();
    let air = r.slot.snapshot_at(now).part(now, AIR, |f| {
        f.air.as_ref().map(|a| Part::of(a, Some(a.generated_at)))
    });
    assert_eq!(air.stale_after_s, Some(90 * 60));
    assert_eq!(air.expire_after_s, Some(6 * 3600));
    assert!(air.value.is_some());
}

#[tokio::test]
async fn boundaries_of_60_and_90_minutes() {
    let r = Rig::start("ok.js").await;
    let at = |t: &str| r.states_at(ts(t));
    // Ages are whole seconds from `generatedAt` (03:05:12.48): fresh up to
    // 60 min, stale after, expired after 6 h.
    assert_eq!(at("2026-12-17T04:05:12Z").0, State::Fresh);
    assert_eq!(at("2026-12-17T04:05:14Z").0, State::Stale);
    assert_eq!(at("2026-12-17T09:05:12Z").0, State::Stale);
    assert_eq!(at("2026-12-17T09:05:14Z").0, State::Expired);
    // The air block counts from its own time (03:05:14.12): stale after 90 min.
    assert_eq!(at("2026-12-17T04:35:14Z").1, State::Fresh);
    assert_eq!(at("2026-12-17T04:35:16Z").1, State::Stale);
    assert_eq!(at("2026-12-17T09:05:12Z").1, State::Stale);
    // Once the file itself is expired the hub withholds the air block too.
    assert_eq!(at("2026-12-17T09:05:14Z").1, State::Expired);
}

#[tokio::test]
async fn a_bad_read_keeps_the_old_value_and_an_empty_file_is_empty() {
    let r = Rig::start("ok.js").await;
    assert_eq!(r.states().0, State::Fresh);
    let before = r.slot.snapshot().value.unwrap().json.clone();

    // The next read is `bad.js`: rejected, the held value stays, the error
    // is `invalid`.
    *r.body.lock().unwrap() = fixture("bad.js");
    r.clock.advance(Duration::from_secs(11 * 60));
    let mut seen = None;
    for _ in 0..2000 {
        let s = r.slot.snapshot();
        if s.error == Some(ErrorKind::Invalid) {
            seen = Some(s);
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let s = seen.expect("the bad read was never rejected");
    assert_eq!(s.as_of, Some(ts("2026-12-17T03:05:12.483920Z")));
    assert_eq!(s.value.unwrap().json, before);
    assert_eq!(s.state, State::Fresh);

    // A source that only ever answers `{}` has no value: `empty`.
    let r = Rig::start("empty.js").await;
    let s = r.slot.snapshot();
    assert!(s.value.is_none());
    assert_eq!(s.state, State::Empty);
    assert_eq!(s.error, Some(ErrorKind::Invalid));

    // Same for `bad.js` as the first answer.
    let r = Rig::start("bad.js").await;
    assert_eq!(r.slot.snapshot().state, State::Empty);
}
