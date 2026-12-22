//! Weather and air (contract B2, B2a, B3a): the Open-Meteo answers of
//! `tests/fixtures/upstream/weather/` give what the script before 1.4.0 made
//! of them (`tests/fixtures/golden/weather.json`), then ranges and the
//! optional blocks without a network, then the adapter through the hub.

mod common;

use common::{NOW, Page, Rig, Upstream, fixture, golden, ts};
use qdash_data::http::ErrorKind;
use qdash_data::hub::Part;
use qdash_data::source::State;
use qdash_data::sources::weather::{self, AIR, AqiCategory, Outlook, Sky, Weather, WeatherFile};
use qdash_data::store::Store;
use serde_json::{Value, json};

fn json_of(name: &str) -> Value {
    serde_json::from_slice(&fixture(&format!("upstream/weather/{name}.json"))).unwrap()
}

/// The forecast with `edit` applied, decoded at the test clock.
fn decoded(edit: impl FnOnce(&mut Value)) -> Result<Weather, ErrorKind> {
    let mut v = json_of("forecast");
    edit(&mut v);
    weather::decode(v.to_string().as_bytes(), ts(NOW)).map_err(|e| e.kind())
}

fn air(edit: impl FnOnce(&mut Value)) -> Result<weather::Air, ErrorKind> {
    let mut v = json_of("air");
    edit(&mut v);
    weather::decode_air(v.to_string().as_bytes(), ts(NOW)).map_err(|e| e.kind())
}

/// The old script's answer, block by block, against ours.
#[test]
fn the_answers_read_as_the_old_script_read_them() {
    let old = golden("weather");
    let w = decoded(|_| {}).unwrap();
    let at = |v: &Value| ts(v.as_str().unwrap());
    assert_eq!(w.observed_at, Some(at(&old["observedAt"])));
    assert_eq!(json!(w.now.temp_c), old["temperatureC"]);
    assert_eq!(json!(w.now.feels_c), old["apparentTemperatureC"]);
    assert_eq!(json!(w.now.humidity), old["humidityPct"]);
    assert_eq!(json!(w.now.wind_kmh), old["windKmh"]);
    assert_eq!(json!(w.now.precip_mm), old["precipitationMm"]);
    assert_eq!(json!(w.now.code), old["code"]);
    let hours = |list: &[weather::Hour], old: &Value| {
        let old = old.as_array().unwrap();
        assert_eq!(list.len(), old.len());
        for (h, o) in list.iter().zip(old) {
            assert_eq!(h.t, at(&o["time"]));
            assert_eq!(json!(h.pct), o["probabilityPct"], "{}", h.t);
            assert_eq!(json!(h.mm), o["precipitationMm"], "{}", h.t);
        }
    };
    hours(&w.rain.next, &old["rainForecastHours"]);
    hours(w.rain.hourly.as_ref().unwrap(), &old["rainChartHours"]);
    let days = w.days.unwrap();
    assert_eq!(days.len(), 3);
    for (d, o) in days.iter().zip(old["dailyForecast"].as_array().unwrap()) {
        let ours = json!({
            "date": d.date, "code": d.code, "maxC": d.high_c, "minC": d.low_c,
            "rainPct": d.rain_pct, "rainMm": d.rain_mm,
        });
        assert_eq!(&ours, o);
    }
    let sun = w.sun.unwrap();
    assert_eq!(sun.sunrise, at(&old["solarDays"][0]["sunrise"]));
    assert_eq!(sun.sunset, at(&old["solarDays"][0]["sunset"]));

    let (a, o) = (air(|_| {}).unwrap(), &old["air"]);
    assert_eq!(a.observed_at, Some(at(&o["observedAt"])));
    assert_eq!(a.generated_at, ts(NOW));
    assert_eq!(json!(a.aqi), o["usAqi"]);
    assert_eq!(json!(a.uv), o["uvIndex"]);
    assert_eq!(json!(a.uv_max), o["uvMaxToday"]);
    assert_eq!(json!(a.pm25), o["pm25"]);
    assert_eq!(json!(a.pm10), o["pm10"]);
}

#[test]
fn current_conditions_out_of_range_refuse_the_answer() {
    let cases = [
        ("temperature_2m", json!(61)),
        ("temperature_2m", json!(null)),
        ("temperature_2m", json!("29")),
        ("apparent_temperature", json!(-21)),
        ("relative_humidity_2m", json!(101)),
        ("wind_speed_10m", json!(-0.1)),
        ("precipitation", json!(501)),
        ("weather_code", json!(100)),
        ("weather_code", json!(2.5)),
        ("time", json!("hôm nay")),
        // 3 h 1 min before the read, and 16 min after it.
        ("time", json!("2026-12-17T07:11")),
        ("time", json!("2026-12-17T10:28")),
    ];
    for (key, bad) in cases {
        let got = decoded(|v| v["current"][key] = bad.clone());
        assert_eq!(got, Err(ErrorKind::Invalid), "{key} = {bad}");
    }
    // Not JSON at all.
    let e = weather::decode(b"<html>", ts(NOW)).unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Parse);
}

#[test]
fn the_next_six_hours_must_be_there() {
    for bad in [json!(null), json!(101), json!(-1)] {
        let got = decoded(|v| v["hourly"]["precipitation_probability"][12] = bad.clone());
        assert_eq!(got, Err(ErrorKind::Invalid), "{bad}");
    }
    let gap = |v: &mut Value| {
        for column in v["hourly"].as_object_mut().unwrap().values_mut() {
            column.as_array_mut().unwrap().remove(12);
        }
    };
    assert_eq!(decoded(gap), Err(ErrorKind::Invalid));
    // A quarter past the hour starts at the next full hour.
    let w = decoded(|v| v["current"]["time"] = json!("2026-12-17T10:15")).unwrap();
    assert_eq!(w.rain.next[0].t, ts("2026-12-17T04:00:00Z"));
    assert_eq!(w.rain.next.len(), 6);
}

#[test]
fn an_optional_block_fails_alone() {
    // Hour 13 on is past the six hours: only the 12-hour chart needs it.
    let w = decoded(|v| v["hourly"]["precipitation"][20] = json!(null)).unwrap();
    assert!(w.rain.hourly.is_none() && w.days.is_some() && w.sun.is_some());
    let w = decoded(|v| v["daily"]["temperature_2m_min"][1] = json!(50)).unwrap();
    assert!(w.days.is_none() && w.sun.is_some() && w.rain.hourly.is_some());
    let w = decoded(|v| v["daily"]["sunrise"][0] = json!("2026-12-17T09:00")).unwrap();
    assert!(w.sun.is_none() && w.days.is_some());
    let w = decoded(|v| v["daily"] = json!("none")).unwrap();
    assert!(w.sun.is_none() && w.days.is_none());
    let w = decoded(|v| {
        v.as_object_mut().unwrap().remove("daily");
    })
    .unwrap();
    assert!(w.sun.is_none() && w.days.is_none());
    // Days that start earlier (`past_days`) are passed over.
    let w = decoded(|v| {
        for column in v["daily"].as_object_mut().unwrap().values_mut() {
            let first = column[0].clone();
            column.as_array_mut().unwrap().insert(0, first);
        }
        v["daily"]["time"][0] = json!("2026-12-16");
    })
    .unwrap();
    assert_eq!(w.days.unwrap()[0].date.to_string(), "2026-12-17");
}

#[test]
fn air_out_of_range_is_refused() {
    for (key, bad) in [
        ("us_aqi", json!(1000)),
        ("us_aqi", json!(null)),
        ("pm2_5", json!(-1)),
        ("pm10", json!(1001)),
        ("uv_index", json!(21)),
        ("time", json!("")),
    ] {
        let got = air(|v| v["current"][key] = bad.clone());
        assert_eq!(got, Err(ErrorKind::Invalid), "{key} = {bad}");
    }
    // No UV hour of today: the rest stands.
    let a = air(|v| v["hourly"] = json!({ "time": [], "uv_index": [] })).unwrap();
    assert_eq!(a.uv_max, None);
}

#[test]
fn sky_words_and_outlook_and_aqi_categories() {
    for (code, sky) in [
        (0, Sky::Clear),
        (2, Sky::PartlyCloudy),
        (3, Sky::Cloudy),
        (48, Sky::Fog),
        (55, Sky::Drizzle),
        (63, Sky::Rain),
        (81, Sky::Showers),
        (95, Sky::Thunder),
        (71, Sky::Unknown),
        (42, Sky::Unknown),
    ] {
        assert_eq!(weather::sky(code), sky, "code {code}");
    }
    for (top, want) in [
        (19, Outlook::Unlikely),
        (20, Outlook::Possible),
        (49, Outlook::Possible),
        (50, Outlook::Likely),
    ] {
        let w = decoded(|v| {
            for p in v["hourly"]["precipitation_probability"]
                .as_array_mut()
                .unwrap()
            {
                *p = json!(5);
            }
            v["hourly"]["precipitation_probability"][13] = json!(top);
        })
        .unwrap();
        assert_eq!(w.rain.next_6h, want, "{top} %");
    }
    for (aqi, category) in [
        (0, AqiCategory::Good),
        (50, AqiCategory::Good),
        (51, AqiCategory::Moderate),
        (101, AqiCategory::Sensitive),
        (151, AqiCategory::Unhealthy),
        (201, AqiCategory::VeryUnhealthy),
        (301, AqiCategory::Hazardous),
    ] {
        assert_eq!(weather::category(aqi), category, "aqi {aqi}");
    }
}

fn upstream() -> Upstream {
    let up = Upstream::default();
    for name in ["forecast", "air"] {
        up.set(
            name,
            Page::ok(fixture(&format!("upstream/weather/{name}.json"))),
        );
    }
    up
}

async fn rig(up: &Upstream, more: &str) -> Rig<WeatherFile> {
    let base = up.start().await;
    let store = Store::in_memory();
    Rig::start(("weather", more), base, store, NOW, |s| s.weather).await
}

fn states(r: &Rig<WeatherFile>) -> (State, State) {
    let now = r.now();
    let s = r.slot.snapshot_at(now);
    let air = s.part(now, AIR, |f| {
        f.air.as_ref().map(|a| Part::of(a, Some(a.generated_at)))
    });
    (s.state, air.state)
}

#[tokio::test]
async fn both_requests_make_one_value_dated_by_the_read() {
    let up = upstream();
    let r = rig(&up, "").await;
    assert_eq!(states(&r), (State::Fresh, State::Fresh));
    assert_eq!(r.slot.snapshot().as_of, Some(ts(NOW)));
    let agents = up.agents.lock().unwrap().clone();
    assert!(
        agents.iter().all(|a| a.starts_with("Mozilla/5.0 (qdash/")),
        "{agents:?}"
    );

    let up = upstream();
    let _r = rig(&up, ", user_agent = \"Sample/1\"").await;
    let agents = up.agents.lock().unwrap().clone();
    assert_eq!(agents, ["Sample/1", "Sample/1"]);
}

#[tokio::test]
async fn air_that_fails_keeps_its_block_and_ages_alone() {
    let up = upstream();
    let r = rig(&up, "").await;
    let first = r.slot.snapshot().value.unwrap().value.air.clone();
    up.set("air", Page::status(503));
    // The same forecast stays inside its window for a while.
    for _ in 0..7 {
        r.pass(15).await;
    }
    assert_eq!(states(&r), (State::Fresh, State::Stale), "105 min later");
    let s = r.slot.snapshot();
    assert_eq!(s.value.unwrap().value.air, first);
    let parts = r.hub.status();
    let w = parts.iter().find(|s| s.id == "weather").unwrap();
    let air = &w.parts["air"];
    assert!(air.error.is_some(), "{air:?}");
}

#[tokio::test]
async fn a_forecast_that_fails_keeps_the_value_and_never_a_value_is_empty() {
    let up = upstream();
    let r = rig(&up, "").await;
    up.set("forecast", Page::ok("{}"));
    r.pass(15).await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, Some(ErrorKind::Invalid)));
    assert_eq!(s.as_of, Some(ts(NOW)));

    let up = Upstream::default();
    let r = rig(&up, "").await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Empty, Some(ErrorKind::Http)));
}
