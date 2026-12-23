//! Domestic prices (contract B8, B8a): the bank's XML, PNJ's JSON and the
//! petrol page of `tests/fixtures/upstream/markets/` give what the script
//! before 1.4.0 made of them over four reads
//! (`tests/fixtures/golden/markets.json`); then ranges and odd pages without
//! a network, the copy kept by 1.3.0, and the adapter through the hub.

mod common;

use common::{NOW, Page, Rig, Upstream, fixture, golden, repo, ts};
use jiff::Timestamp;
use jiff::civil::Date;
use qdash_data::clock::Zone;
use qdash_data::http::{ErrorKind, FetchError};
use qdash_data::hub::Part;
use qdash_data::source::State;
use qdash_data::sources::markets::{
    self, ChangeFrom, DayPrices, Fuel, FuelQuote, GoldQuote, Markets, Read, UsdQuote, decode_fuel,
    decode_gold, decode_usd, merge,
};
use qdash_data::store::Store;
use serde_json::{Value, json};

fn page(name: &str) -> String {
    String::from_utf8(fixture(&format!("upstream/markets/{name}"))).unwrap()
}

fn down<T>() -> Result<T, FetchError> {
    Err(FetchError::new(ErrorKind::Connect, "down"))
}

fn usd(sell: u64) -> Result<UsdQuote, FetchError> {
    Ok(UsdQuote {
        buy: 26_000,
        transfer: 26_030,
        sell,
        quoted_at: ts("2026-12-17T02:58:00Z"),
    })
}

fn gold(sell: u64) -> Result<GoldQuote, FetchError> {
    Ok(GoldQuote {
        buy: 150_000_000,
        sell,
        product: None,
    })
}

fn fuel(ron95v: u64) -> Option<Result<FuelQuote, FetchError>> {
    Some(Ok(FuelQuote {
        ron95v,
        ron95: None,
        e5ron92: None,
    }))
}

fn step(held: Option<&Markets>, read: Read, now: &str) -> Markets {
    merge(held, read, ts(now), Zone::VIETNAM).unwrap()
}

/// One state of the old script against ours.
fn same_as(old: &Value, m: &Markets) {
    let at = |v: &Value| ts(v.as_str().unwrap());
    let open = |key: &str, sell: u64, fetched: Timestamp| {
        // The page showed a change only against today's first price.
        let today = Zone::VIETNAM.date(at(&old["generatedAt"]));
        (Zone::VIETNAM.date(fetched) == today)
            .then(|| Some(sell as i64 - old["dayOpen"].get(key)?.as_i64()?))
            .flatten()
    };
    let u = m.usd.as_ref().unwrap();
    assert_eq!(
        json!([u.buy, u.transfer, u.sell]),
        json!([
            old["usd"]["buy"],
            old["usd"]["transfer"],
            old["usd"]["sell"]
        ])
    );
    assert_eq!(u.quoted_at, at(&old["usd"]["quotedAt"]));
    assert_eq!(u.fetched_at, at(&old["usd"]["fetchedAt"]));
    assert_eq!(u.change, open("usdSell", u.sell, u.fetched_at));
    let g = m.gold.as_ref().unwrap();
    assert_eq!(
        json!([g.buy, g.sell]),
        json!([old["gold"]["buy"], old["gold"]["sell"]])
    );
    assert_eq!(json!(g.product), old["gold"]["product"]);
    assert_eq!(g.fetched_at, at(&old["gold"]["fetchedAt"]));
    assert_eq!(g.change, open("goldSell", g.sell, g.fetched_at));
    let f = m.fuel.as_ref().unwrap();
    assert_eq!(
        json!([f.price, f.ron95, f.e5ron92]),
        json!([
            old["fuel"]["ron95v"],
            old["fuel"]["ron95"],
            old["fuel"]["e5ron92"]
        ])
    );
    assert_eq!(f.fetched_at, at(&old["fuel"]["fetchedAt"]));
    let before = old.get("fuelPrevious");
    assert_eq!(
        f.change,
        before.map(|p| f.price as i64 - p["ron95v"].as_i64().unwrap())
    );
    assert_eq!(
        json!(f.changed_on),
        before.map_or(Value::Null, |p| p["changedOn"].clone())
    );
    let history: Vec<Value> = old["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| json!({ "date": d["date"], "usd": d["usdSell"], "gold": d["goldSell"], "fuel": d["ron95v"] }))
        .collect();
    assert_eq!(json!(m.history), json!(history));
}

#[test]
fn four_reads_give_what_the_old_script_gave() {
    let old = golden("markets");
    let (xml, pnj, html) = (page("usd.xml"), page("gold.json"), page("fuel.html"));
    let sell = old[0]["usd"]["sell"].as_u64().unwrap();
    let next = old[1]["usd"]["sell"].as_u64().unwrap();
    let thousands = |v: u64| format!("{},{:03}", v / 1000, v % 1000);
    // The fixture's price ends in .50, which rounds to the even đồng.
    let quoted = xml
        .split("Sell=\"")
        .find(|s| s.starts_with(&thousands(sell)))
        .or_else(|| xml.split("Sell=\"").nth(2))
        .and_then(|s| s.split('"').next())
        .unwrap();
    let later = xml.replace(quoted, &format!("{}.00", thousands(next)));
    let dotted = |v: &Value| {
        let v = v.as_u64().unwrap();
        format!("{}.{:03}", v / 1000, v % 1000)
    };
    let dearer = html.replace(
        &dotted(&old[0]["fuel"]["ron95v"]),
        &dotted(&old[2]["fuel"]["ron95v"]),
    );
    let mut held: Option<Markets> = None;
    for (i, now, xml, gold_up, fuel) in [
        (0, NOW, &xml, true, Some(&html)),
        // Ten minutes later the petrol page is not due.
        (1, "2026-12-17T03:22:00Z", &later, true, None),
        (2, "2026-12-17T07:12:00Z", &later, true, Some(&dearer)),
        // The next day, PNJ down.
        (3, "2026-12-18T03:12:00Z", &later, false, Some(&dearer)),
    ] {
        let read = Read {
            usd: decode_usd(xml.as_bytes(), ts(now)),
            gold: if gold_up {
                decode_gold(pnj.as_bytes())
            } else {
                down()
            },
            fuel: fuel.map(|p| decode_fuel(p.as_bytes())),
        };
        let m = step(held.as_ref(), read, now);
        same_as(&old[i], &m);
        held = Some(m);
    }
    let f = held.unwrap().fuel.unwrap();
    assert_eq!(f.changed_at, Some(ts("2026-12-17T07:12:00Z")));
}

#[test]
fn the_banks_file_is_checked() {
    let ok = page("usd.xml");
    let read = |s: &str| decode_usd(s.as_bytes(), ts(NOW)).map_err(|e| e.kind());
    let q = read(&ok).unwrap();
    assert_eq!(q.quoted_at, ts("2026-12-17T02:58:12Z"));
    let invalid = Err(ErrorKind::Invalid);
    assert_eq!(read(&ok.replace("\"USD\"", "\"USX\"")), invalid, "no row");
    assert_eq!(
        read(&ok.replace("12/17/2026 9:58:12 AM", "17/12/2026")),
        invalid
    );
    // After midnight the bank writes 12 AM.
    let night = ok.replace("12/17/2026 9:58:12 AM", "12/17/2026 12:05:00 AM");
    assert_eq!(read(&night).unwrap().quoted_at, ts("2026-12-16T17:05:00Z"));
    // A quote from before the longest Tết break still counts, an older one
    // does not, nor one from the future.
    assert!(read(&ok.replace("12/17/2026", "12/05/2026")).is_ok());
    assert_eq!(read(&ok.replace("12/17/2026", "11/30/2026")), invalid);
    assert_eq!(read(&ok.replace("9:58:12 AM", "11:58:12 AM")), invalid);
    // Out of order, not a number, out of range.
    let buy = ok
        .lines()
        .find(|l| l.contains("\"USD\""))
        .and_then(|l| l.split("Buy=\"").nth(1)?.split('"').next())
        .unwrap();
    for bad in ["29,999.00", "-", "", "NaN", "1.00", "inf"] {
        assert_eq!(read(&ok.replace(buy, bad)), invalid, "{bad:?}");
    }
    assert_eq!(read("<html><br></html>"), Err(ErrorKind::Parse));
}

#[test]
fn pnjs_list_is_checked() {
    let read = |v: Value| decode_gold(v.to_string().as_bytes()).map_err(|e| e.kind());
    let row = |buy: Value, sell: Value| json!({ "data": [{ "masp": "SJC", "giamua": buy, "giaban": sell, "tensp": " SJC " }] });
    let q = read(row(json!("15000"), json!(15350.5))).unwrap();
    assert_eq!((q.buy, q.sell), (150_000_000, 153_505_000));
    assert_eq!(q.product.as_deref(), Some("SJC"));
    let invalid = Err(ErrorKind::Invalid);
    assert_eq!(read(row(json!(15001), json!(15000))), invalid, "order");
    assert_eq!(read(row(json!(1), json!(15000))), invalid, "range");
    assert_eq!(read(row(json!(null), json!(15000))), invalid);
    assert_eq!(read(json!({ "data": [] })), invalid);
    assert_eq!(read(json!([])), Err(ErrorKind::Parse));
}

#[test]
fn the_petrol_page_is_read_by_product_and_column() {
    let read = |s: &str| decode_fuel(s.as_bytes()).map_err(|e| e.kind());
    let table = |rows: &str| {
        format!("<table><tr><th>Loại</th><th>Vùng</th><th>Giá vùng 1</th></tr>{rows}</table>")
    };
    let row = |name: &str, price: &str| {
        format!("<TR><TD>{name}</TD><td>1</td><td class=\"p\">{price}</td></tr>")
    };
    let v = row("Xăng E10  RON95 - V", "21.030 đ");
    assert_eq!(read(&table(&v)), Err(ErrorKind::Invalid), "`đ` is no digit");
    let v = row("XĂNG E10 RON 95 MỨC 5", "21,030");
    let q = read(&table(&v)).unwrap();
    assert_eq!((q.ron95v, q.ron95, q.e5ron92), (21_030, None, None));
    // `-VI` and `Mức 50` are other products; a bad extra price is just absent.
    let rows = [
        row("E10 RON 95-VI", "11.111"),
        row("E10 RON 95 Mức 50", "11.111"),
        row("E10 RON 95-V", "21.030"),
        row("E10 RON 95-V", "99.999"),
        row("E10 RON 95-III", "liên hệ"),
        row("E5&nbsp;RON 92", "20.<b>110</b>"),
    ]
    .concat();
    let q = read(&table(&rows)).unwrap();
    assert_eq!((q.ron95v, q.ron95, q.e5ron92), (21_030, None, Some(20_110)));
    for bad in ["9.999", "60.001", "", "-21.030", "21.030.000"] {
        let got = read(&table(&row("E10 RON 95-V", bad)));
        assert_eq!(got, Err(ErrorKind::Invalid), "{bad:?}");
    }
    // Another table first, a short row, an open tag at the end.
    let page = format!("<table><tr><td>Menu</td></tr></table>{}", table(&rows));
    assert!(read(&page).is_ok());
    assert_eq!(
        read(&table("<tr><td>E10 RON 95-V</td></tr>")),
        Err(ErrorKind::Invalid)
    );
    assert_eq!(read("<table><tr><td>Giá vùng 1"), Err(ErrorKind::Invalid));
    assert_eq!(read(""), Err(ErrorKind::Invalid));
}

#[test]
fn changes_count_from_the_first_price_of_the_day() {
    let both = |u, g| Read {
        usd: usd(u),
        gold: gold(g),
        fuel: None,
    };
    let a = step(None, both(26_400, 155_000_000), "2026-12-17T01:00:00Z");
    assert_eq!(a.usd.as_ref().unwrap().change, Some(0));
    let b = step(Some(&a), both(26_430, 154_500_000), "2026-12-17T02:00:00Z");
    let u = b.usd.as_ref().unwrap();
    assert_eq!(
        (u.change, u.change_from),
        (Some(30), Some(ChangeFrom::DayOpen))
    );
    assert_eq!(b.gold.as_ref().unwrap().change, Some(-500_000));
    // Past midnight at +07:00 with the bank down: yesterday's change goes.
    let read = Read {
        usd: down(),
        gold: gold(154_500_000),
        fuel: None,
    };
    let c = step(Some(&b), read, "2026-12-17T17:30:00Z");
    let u = c.usd.as_ref().unwrap();
    assert_eq!((u.sell, u.change, u.change_from), (26_430, None, None));
    assert_eq!(c.gold.as_ref().unwrap().change, Some(0));
    assert_eq!(c.history.len(), 2);
    assert_eq!(c.history[1].usd, None, "no price of today yet");
}

#[test]
fn petrol_keeps_its_last_adjustment() {
    let read = |v| Read {
        usd: usd(26_400),
        gold: gold(155_000_000),
        fuel: fuel(v),
    };
    let a = step(None, read(21_000), "2026-12-10T08:00:00Z");
    assert_eq!(a.fuel.as_ref().unwrap().change, None, "nothing to compare");
    let b = step(Some(&a), read(21_500), "2026-12-17T08:00:00Z");
    let c = step(Some(&b), read(21_500), "2026-12-18T08:00:00Z");
    let f = c.fuel.unwrap();
    assert_eq!(f.change, Some(500));
    assert_eq!(f.changed_on, Some(Date::constant(2026, 12, 17)));
    assert_eq!(f.changed_at, Some(ts("2026-12-17T08:00:00Z")));
}

#[test]
fn the_history_keeps_31_days() {
    let mut held: Option<Markets> = None;
    let start = ts("2026-11-01T03:00:00Z");
    for day in 0..40 {
        let now = start + jiff::SignedDuration::from_hours(24 * day);
        let read = Read {
            usd: usd(26_400 + day as u64),
            gold: down(),
            fuel: None,
        };
        held = Some(merge(held.as_ref(), read, now, Zone::VIETNAM).unwrap());
    }
    let h = held.unwrap().history;
    assert_eq!(h.len(), markets::HISTORY_DAYS);
    let last = DayPrices {
        date: Date::constant(2026, 12, 10),
        usd: Some(26_439),
        gold: None,
        fuel: None,
    };
    assert_eq!(h.last(), Some(&last));
    assert_eq!(h[0].date, Date::constant(2026, 11, 10));
}

#[test]
fn no_good_answer_is_a_failed_read() {
    let read = Read {
        usd: down(),
        gold: down(),
        fuel: None,
    };
    assert!(merge(None, read, ts(NOW), Zone::VIETNAM).is_err());
    let read = Read {
        usd: down(),
        gold: down(),
        fuel: fuel(21_000),
    };
    assert!(merge(None, read, ts(NOW), Zone::VIETNAM).is_ok());
}

/// The seeded copy has the shape 1.3.0 wrote: no first prices, no history.
#[test]
fn the_copy_of_1_3_0_carries_over() {
    let store = Store::new(&repo().join("tests/fixtures/seed/old-1.3.0"));
    let held = store.load::<Markets>("markets").unwrap().value;
    assert!(held.day_open.is_none() && held.history.is_empty());
    let read = Read {
        usd: usd(26_300),
        gold: down(),
        fuel: fuel(21_030),
    };
    let m = step(Some(&held), read, NOW);
    let old = held.usd.unwrap();
    // The first price of the day follows from the old change.
    let open = old.sell as i64 - old.change.unwrap();
    assert_eq!(m.usd.unwrap().change, Some(26_300 - open));
    let (was, f): (Fuel, Fuel) = (held.fuel.unwrap(), m.fuel.unwrap());
    assert_eq!((f.change, f.changed_on), (was.change, was.changed_on));
    assert_eq!(f.changed_at, None);
}

fn upstream() -> Upstream {
    let up = Upstream::default();
    for (name, file) in [
        ("usd", "usd.xml"),
        ("gold", "gold.json"),
        ("fuel", "fuel.html"),
    ] {
        up.set(name, Page::ok(page(file)));
    }
    up
}

async fn rig(up: &Upstream) -> Rig<Markets> {
    let base = up.start().await;
    Rig::start(("markets", ""), base, Store::in_memory(), NOW, |s| {
        s.markets
    })
    .await
}

fn states(r: &Rig<Markets>) -> [State; 3] {
    let now = r.now();
    let s = r.slot.snapshot_at(now);
    [
        s.part(now, markets::USD_GOLD, |m| {
            m.usd.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
        })
        .state,
        s.part(now, markets::USD_GOLD, |m| {
            m.gold.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
        })
        .state,
        s.part(now, markets::FUEL, |m| {
            m.fuel.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
        })
        .state,
    ]
}

#[tokio::test]
async fn the_petrol_page_is_asked_every_three_hours_only() {
    let up = upstream();
    let r = rig(&up).await;
    assert_eq!(states(&r), [State::Fresh; 3]);
    let count = |seen: &[String]| seen.iter().filter(|p| *p == "/fuel").count();
    assert_eq!(count(&up.seen()), 1);
    for _ in 0..17 {
        r.pass(10).await;
    }
    let seen = up.seen();
    assert_eq!((count(&seen), seen.len()), (0, 34), "170 min: two each");
    r.pass(10).await;
    assert_eq!(count(&up.seen()), 1, "three hours old");
}

#[tokio::test]
async fn a_petrol_page_that_fails_is_left_alone_for_an_hour() {
    let up = upstream();
    up.set("fuel", Page::ok("<p>down for repairs</p>"));
    let r = rig(&up).await;
    let count = |seen: &[String]| seen.iter().filter(|p| *p == "/fuel").count();
    assert_eq!(count(&up.seen()), 1);
    for _ in 0..5 {
        r.pass(10).await;
    }
    assert_eq!(count(&up.seen()), 0, "50 minutes later");
    up.set("fuel", Page::ok(page("fuel.html")));
    r.pass(10).await;
    assert_eq!(count(&up.seen()), 1, "an hour later");
    assert_eq!(states(&r), [State::Fresh; 3]);
}

/// The host's clock some days behind (a restored machine) must not cost the
/// real days.
#[test]
fn a_clock_that_runs_behind_keeps_the_later_days() {
    let read = |sell| Read {
        usd: usd(sell),
        gold: down(),
        fuel: None,
    };
    let mut held = None;
    for (sell, at) in [
        (26_100, "2026-12-15T03:00:00Z"),
        (26_200, "2026-12-16T03:00:00Z"),
        (26_300, "2026-12-17T03:00:00Z"),
        (26_310, "2026-12-14T03:00:00Z"),
        (26_320, "2026-12-15T03:00:00Z"),
        (26_400, "2026-12-17T05:00:00Z"),
    ] {
        held = Some(step(held.as_ref(), read(sell), at));
    }
    let days: Vec<_> = held
        .unwrap()
        .history
        .iter()
        .map(|d| (d.date.day(), d.usd))
        .collect();
    let usd = [(14, 26_310), (15, 26_320), (16, 26_200), (17, 26_400)];
    assert_eq!(days, usd.map(|(d, v)| (d, Some(v))));
}

#[test]
fn a_row_read_while_the_clock_was_ahead_counts_as_read_now() {
    let read = Read {
        usd: usd(26_300),
        gold: gold(151_000_000),
        fuel: fuel(21_000),
    };
    let held = step(None, read, "2026-12-18T03:00:00Z");
    let now = "2026-12-17T03:00:00Z";
    let read = Read {
        usd: usd(26_310),
        gold: down(),
        fuel: None,
    };
    let m = step(Some(&held), read, now);
    assert_eq!(m.gold.unwrap().fetched_at, ts(now));
    assert_eq!(m.fuel.unwrap().fetched_at, ts(now));
}

#[tokio::test]
async fn a_row_that_fails_keeps_its_value_and_ages_alone() {
    let up = upstream();
    let r = rig(&up).await;
    let first = r.slot.snapshot().value.unwrap().value.gold.clone();
    up.set("gold", Page::ok("{}"));
    // 10:12 to 16:22 local: every ten minutes.
    for _ in 0..37 {
        r.pass(10).await;
    }
    assert_eq!(states(&r), [State::Fresh, State::Stale, State::Fresh]);
    assert_eq!(r.slot.snapshot().value.unwrap().value.gold, first);
    // Nothing answers: the read fails, every row stays.
    for name in ["usd", "gold", "fuel"] {
        up.set(name, Page::status(500));
    }
    r.pass(10).await;
    let s = r.slot.snapshot();
    assert_eq!(s.error, Some(ErrorKind::Http));
    assert!(s.value.is_some());
}

#[tokio::test]
async fn outside_office_hours_it_reads_every_30_minutes() {
    let up = upstream();
    let base = up.start().await;
    // 18:00 local.
    let now = "2026-12-17T11:00:00Z";
    let r = Rig::start(("markets", ""), base, Store::in_memory(), now, |s| {
        s.markets
    })
    .await;
    let _ = up.seen();
    r.rest(10).await;
    assert!(up.seen().is_empty());
    r.pass(20).await;
    assert_eq!(up.seen().len(), 2);
}
