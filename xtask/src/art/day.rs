//! Day scene of the light theme (owner, 02/01/2027, "Dọc đất nước"): Vietnam
//! from the mountains of the north-west to Sài Gòn, along one water. Left to
//! right: terraced fields with stilt houses, the islands of Hạ Long, Tháp Rùa
//! and Khuê Văn Các of Hà Nội, the Thiên Mụ pagoda and Ngọ Môn of Huế, Cầu
//! Rồng of Đà Nẵng, Chùa Cầu of Hội An, the Chăm towers, Bến Thành market,
//! Landmark 81 and Bitexco. Every place was drawn from a description in
//! tools/art/NOTES.md. A place stands with its foot at y 0 of its own drawing.
//!
//! The colours are the `--sc-*` properties of css/scene-day.css, one set for
//! each time of the day; `.sc-nt` is lit from dusk on, `.sc-dy` is gone at
//! night.

use super::brush::{
    FOOT, Ridge, Rnd, W, X0, X1, area, at, bump, d, disc, ellipse, fill, finish, light, line, mist,
    noise, num, paints, palm, put, rect, reeds, scene, smooth, stars, tree_at, upright,
};
use super::tidy::tidy;

/// A curved roof with lifted corners: middle x, eave y, half width, height,
/// and how much of the width the ridge has.
fn roof(x: f64, y: f64, w: f64, h: f64, t: f64) -> String {
    d!(
        "M{} {}Q{} {} {} {}H{}Q{} {} {} {}Q{} {} {} {}H{}Q{} {} {} {}z",
        x - w - 3.0,
        y - 3.0,
        x - w * 0.8,
        y - 1.0,
        x - w * t,
        y - h,
        x + w * t,
        x + w * 0.8,
        y - 1.0,
        x + w + 3.0,
        y - 3.0,
        x + w,
        y + 1.5,
        x + w - 2.0,
        y + 1.5,
        x - w + 2.0,
        x - w,
        y + 1.5,
        x - w - 3.0,
        y - 3.0
    )
}

/// Lit windows.
fn windows(path: &str) -> String {
    fill("$win", r#"opacity=".9""#, path)
}

/// The many small windows of a tall house.
fn far_windows(path: &str) -> String {
    fill("$win", r#"opacity=".5""#, path)
}

// ---------------------------------------------------------------- places

/// Tháp Rùa: three storeys of arches on a low isle.
fn thap_rua() -> String {
    let (mut wall, mut shade, mut arch, mut ledge) = <(String, String, String, String)>::default();
    for (w, y, h, doors) in [
        (26.0, 0.0, 17.0, 4),
        (20.0, -20.0, 14.0, 3),
        (12.0, -37.0, 11.0, 1),
    ] {
        wall += &rect(-w, y - h, 2.0 * w, h);
        shade += &rect(-w, y - h, w * 0.7, h);
        ledge += &rect(-w - 2.5, y - h - 3.0, 2.0 * w + 5.0, 3.0);
        let g = 2.0 * w / f64::from(doors);
        for i in 0..doors {
            let (x, a) = (-w + g * (f64::from(i) + 0.5), g * 0.27);
            arch += &d!(
                "M{} {}v{}a{} {} 0 0 1 {} 0v{}z",
                x - a,
                y,
                -h * 0.45,
                a,
                a,
                2.0 * a,
                h * 0.45
            );
        }
    }
    let top = ledge + &roof(0.0, -51.0, 13.0, 7.0, 0.3) + "M-1 -62h2v5h-2z";
    fill("$stone", "", &wall)
        + &fill("$stone2", r#"opacity=".55""#, &shade)
        + &fill("$dk", r#"opacity=".55""#, &arch)
        + &fill("$stone2", "", &top)
}

/// Khuê Văn Các: four pillars, a red pavilion with a round star window, two
/// roofs.
fn khue_van_cac() -> String {
    fill("$stone2", "", "M-26 -4h52v4h-52z")
        + &fill(
            "$wall",
            "",
            "M-22 -26h7v26h-7zM15 -26h7v26h-7zM-9 -26h5v26h-5zM4 -26h5v26h-5z",
        )
        + &fill("$wall2", "", "M-22 -26h2.6v26h-2.6zM15 -26h2.6v26h-2.6z")
        + &fill("$roof", "", "M-19 -50h38v22h-38z")
        + &fill("$roof2", "", "M-22 -29h44v3h-44z")
        + &windows(&disc(0.0, -39.0, 7.5))
        + &line(
            "$roof2",
            1.0,
            "",
            "M0 -46.5v15M-7.5 -39h15M-5.3 -44.3l10.6 10.6M5.3 -44.3l-10.6 10.6",
        )
        + &fill(
            "$roof2",
            "",
            &(roof(0.0, -50.0, 24.0, 9.0, 0.55) + &roof(0.0, -62.0, 17.0, 11.0, 0.45)),
        )
        + &fill("$wall2", "", "M-14 -62h28v4h-28z")
}

/// The seven storeys of the Thiên Mụ pagoda.
fn thien_mu() -> String {
    let (mut wall, mut shade, mut roofs, mut doors) = <(String, String, String, String)>::default();
    let (mut y, mut w) = (-6.0, 17.0);
    for i in 0..7 {
        let h = 12.5 - f64::from(i) * 0.7;
        wall += &d!(
            "M{} {}L{} {}H{}L{} {}z",
            -w,
            y,
            -w + 1.0,
            y - h,
            w - 1.0,
            w,
            y
        );
        shade += &d!("M{} {}L{} {}H{}V{}z", -w, y, -w + 1.0, y - h, -w * 0.35, y);
        doors += &d!("M-2 {}v-5a2 2 0 0 1 4 0v5z", y - 1.0);
        y -= h;
        roofs += &d!(
            "M{} {}L{} {}H{}L{} {}z",
            -w - 3.5,
            y,
            -w + 2.0,
            y - 3.0,
            w - 2.0,
            w + 3.5,
            y
        );
        y -= 2.0;
        w -= 1.9;
    }
    fill("$stone2", "", "M-26 -6h52v6h-52z")
        + &fill("$wall", "", &wall)
        + &fill("$wall2", "", &shade)
        + &fill("$roof", "", &roofs)
        + &windows(&doors)
        + &fill(
            "$gold",
            "",
            &d!(
                "M-4 {}Q-4 {} 0 {}Q4 {} 4 {}zM-.7 {}h1.4v9h-1.4z",
                y,
                y - 5.0,
                y - 8.0,
                y - 5.0,
                y,
                y - 16.0
            ),
        )
}

/// Ngọ Môn: the gate of five arches with its long pavilion.
fn ngo_mon() -> String {
    let arches: String = [-34, -12, 0, 12, 34]
        .iter()
        .map(|x| d!("M{} 0v-11a3.4 3.4 0 0 1 6.8 0V0z", f64::from(*x) - 3.4))
        .collect();
    let rooms: String = (0..8)
        .map(|i| rect(-36.0 + 10.0 * f64::from(i), -31.0, 3.0, 7.0))
        .collect();
    let low = roof(-34.0, -33.0, 14.0, 8.0, 0.5)
        + &roof(34.0, -33.0, 14.0, 8.0, 0.5)
        + &roof(0.0, -34.0, 24.0, 8.0, 0.7);
    fill("$stone", "", "M-54 0L-51 -22H51L54 0z")
        + &fill("$stone2", r#"opacity=".5""#, "M-54 0L-51 -22H-30L-31 0z")
        + &fill("$dk", r#"opacity=".7""#, &arches)
        + &fill("$roof2", "", "M-42 -33h84v11h-84z")
        + &windows(&rooms)
        + &fill("$tile", "", &low)
        + &fill("$roof2", "", "M-16 -46h32v6h-32z")
        + &fill("$tile", "", &roof(0.0, -45.0, 19.0, 10.0, 0.6))
}

/// Cầu Rồng: a golden dragon in five waves through the deck of its bridge.
fn cau_rong() -> String {
    let mut ropes = String::new();
    for (a, b, h) in [
        (-68.0, -34.0, -54.0),
        (-34.0, 0.0, -46.0),
        (0.0, 34.0, -38.0),
        (34.0, 68.0, -30.0),
        (68.0, 102.0, -22.0),
    ] {
        for t in [0.25, 0.5, 0.75] {
            ropes += &d!(
                "M{} -12V{}",
                a + (b - a) * t,
                -12.0 + 4.0 * t * (1.0 - t) * (h + 12.0) * 0.98
            );
        }
    }
    let body = "M-79 -36Q-75 -15 -68 -12Q-51 -96 -34 -12Q-17 -82 0 -12Q17 -68 34 -12Q51 -54 68 -12Q85 -40 102 -12Q112 -10 116 -24";
    line("$steel", 0.9, r#"opacity=".8""#, &ropes)
        + &fill("$steel2", "", "M-130 -12h264v4h-264z")
        + &fill(
            "$stone2",
            "",
            "M-62 -8h6v8h-6zM-4 -8h6v8h-6zM54 -8h6v8h-6zM-112 -8h5v8h-5zM110 -8h5v8h-5z",
        )
        + &line("$gold", 5.0, "", body)
        + &line(
            "$hi",
            1.2,
            r#"opacity=".5" transform="translate(.8 -1)""#,
            body,
        )
        + &fill(
            "$gold",
            "",
            "M-75 -29L-88 -25 -100 -28 -91 -33 -103 -37 -91 -43 -81 -43 -69 -57 -73 -45 -61 -52 -69 -41 -60 -42 -70 -34zM114 -22l8 -9 -2 9 6 -3 -7 9z",
        )
        + &fill("$dk", "", &disc(-86.0, -38.5, 1.4))
        + &line(
            "$win",
            0.8,
            r#"class="sc-nt" stroke-dasharray=".1 7""#,
            "M-130 -12.6h264",
        )
}

/// Chùa Cầu: a covered bridge on three arches.
fn chua_cau() -> String {
    let arches: String = [-30, 0, 30]
        .iter()
        .map(|x| d!("M{} 0v-4a9 8 0 0 1 18 0V0z", x - 9))
        .collect();
    let rooms: String = [-36, -25, -14, 8, 19, 30]
        .iter()
        .map(|x| d!("M{} -24v-7h6v7z", *x))
        .collect();
    fill(
        "$stone",
        "",
        "M-62 0Q-52 -14 -40 -16Q0 -24 40 -16Q52 -14 62 0z",
    ) + &fill("$dk", r#"opacity=".6""#, &arches)
        + &fill("$roof", "", "M-44 -17Q0 -25 44 -17V-33Q0 -41 -44 -33z")
        + &windows(&rooms)
        + &line("$roof2", 1.4, "", "M-44 -24Q0 -32 44 -24")
        + &fill(
            "$dk",
            "",
            &("M-54 -32Q-46 -36 -42 -45Q0 -53 42 -45Q46 -36 54 -32Q0 -42 -54 -32z".to_owned()
                + &roof(0.0, -43.0, 13.0, 11.0, 0.5)),
        )
        + &line(
            "$gold",
            1.2,
            r#"opacity=".7""#,
            "M-42 -45.5Q0 -53.5 42 -45.5",
        )
}

/// Three Chăm towers of brick.
fn cham() -> String {
    let (mut wall, mut shade, mut doors) = <(String, String, String)>::default();
    for (x, s) in [(0.0, 1.0), (-34.0, 0.62), (28.0, 0.5)] {
        wall += &rect(x - 15.0 * s, -30.0 * s, 30.0 * s, 30.0 * s);
        shade += &rect(x - 15.0 * s, -30.0 * s, 12.0 * s, 30.0 * s);
        let mut y = -30.0 * s;
        for q in [12.0, 9.0, 6.0] {
            wall += &d!(
                "M{} {}l{} {}v{}h{}v{}l{} {}z",
                x - (q + 2.0) * s,
                y,
                2.0 * s,
                -3.0 * s,
                -8.0 * s,
                2.0 * q * s,
                8.0 * s,
                2.0 * s,
                3.0 * s
            );
            shade += &rect(x - q * s, y - 11.0 * s, q * 0.8 * s, 11.0 * s);
            y -= 11.0 * s;
        }
        wall += &d!(
            "M{} {}Q{} {} {} {}Q{} {} {} {}z",
            x - 5.0 * s,
            y,
            x - 3.0 * s,
            y - 9.0 * s,
            x,
            y - 14.0 * s,
            x + 3.0 * s,
            y - 9.0 * s,
            x + 5.0 * s,
            y
        );
        doors += &d!(
            "M{} 0v{}q{} {} {} 0V0z",
            x - 3.5 * s,
            -13.0 * s,
            3.5 * s,
            -6.0 * s,
            7.0 * s
        );
    }
    fill("$brick", "", &wall)
        + &fill("$brick2", r#"opacity=".7""#, &shade)
        + &fill("$dk", r#"opacity=".7""#, &doors)
}

/// Bến Thành market: the clock tower over its long hall.
fn ben_thanh() -> String {
    let stalls: String = [-52, -42, -32, -22, 18, 28, 38, 48]
        .iter()
        .map(|x| rect(f64::from(*x), -13.0, 4.5, 8.0))
        .collect();
    fill("$wall", "", "M-60 -20h120v20h-120z")
        + &fill("$roof", "", "M-64 -20L-56 -29H56L64 -20z")
        + &fill("$wall", "", "M-15 -48h30v48h-30z")
        + &fill("$wall2", "", "M-15 -48h9v48h-9z")
        + &fill("$roof", "", "M-18 -48L-10 -57H10L18 -48z")
        + &fill("$dk", r#"opacity=".7""#, "M-6 0v-12a6 6 0 0 1 12 0V0z")
        + &fill("$dk", r#"opacity=".8""#, &disc(0.0, -37.0, 7.0))
        + &windows(&(disc(0.0, -37.0, 5.4) + &stalls))
}

/// Landmark 81: a bundle of square shafts of different heights.
fn landmark_81() -> String {
    let (mut wall, mut shade, mut lit) = <(String, String, String)>::default();
    let shafts = [
        (-30.0, 118),
        (-20.0, 156),
        (-10.0, 196),
        (0.0, 212),
        (10.0, 176),
        (20.0, 136),
    ];
    let mut r = Rnd::new(4);
    for (x, h) in shafts {
        let top = f64::from(h);
        wall += &d!(
            "M{} 0V{}Q{} {} {} {}V0z",
            x,
            -top + 5.0,
            x + 5.0,
            -top - 3.0,
            x + 9.4,
            -top + 5.0
        );
        shade += &rect(x, -top + 6.0, 3.2, top - 6.0);
        for y in (12..h - 12).step_by(9) {
            if r.next() < 0.5 {
                lit += &rect(x + 4.2, f64::from(-y - 4), 3.6, 4.0);
            }
        }
    }
    wall += "M-36 -14h76v14h-76zM3 -212h1.6v-24h-1.6z";
    fill("$steel", "", &wall) + &fill("$steel2", "", &shade) + &far_windows(&lit)
}

/// Bitexco: a bud of glass with its round deck.
fn bitexco() -> String {
    let floors: String = (1..13)
        .map(|i| {
            let i = f64::from(i);
            d!("M{} {}H{}", -12.0 + i * 0.35, -i * 10.0, 13.0 - i * 0.3)
        })
        .collect();
    fill(
        "$steel",
        "",
        "M-13 0Q-16 -70 -3 -138Q3 -152 6 -138Q17 -70 13 0z",
    ) + &fill(
        "$steel2",
        r#"opacity=".8""#,
        "M-13 0Q-16 -70 -3 -138Q0 -146 2 -144Q-6 -70 -3 0z",
    ) + &line("$hi", 0.8, r#"opacity=".35""#, &floors)
        + &fill("$steel2", "", "M8 -100q14 -3 18 0q-3 4 -17 4z")
}

/// A row of plain towers: the walls and their lit windows.
fn towers(seed: u32, (x0, x1): (f64, f64), high: f64, step: f64) -> (String, String) {
    let mut r = Rnd::new(seed);
    let (mut wall, mut lit) = (String::new(), String::new());
    let mut x = x0;
    while x < x1 {
        let w = 16.0 + r.of(12.0);
        let h = high * (0.35 + r.of(0.65));
        wall += &rect(x, -h, w, h);
        if r.next() < 0.3 {
            wall += &rect(x + w / 2.0 - 0.7, -h - 12.0, 1.4, 12.0);
        }
        let mut y = 8.0;
        while y < h - 8.0 {
            let mut q = 3.0;
            while q < w - 4.0 {
                if r.next() < 0.28 {
                    lit += &rect(x + q, -y - 4.0, 2.6, 3.6);
                }
                q += 6.0;
            }
            y += 10.0;
        }
        x += step * (0.7 + r.of(0.5));
    }
    (wall, lit)
}

/// A house on stilts under a steep thatched roof.
fn stilt_house() -> String {
    fill("$thatch", "", "M-15 -26h30v13h-30z")
        + &line(
            "$wood",
            1.6,
            "",
            "M-13 -13V0M-4 -13V0M5 -13V0M14 -13V0M14 -13L22 0",
        )
        + &fill("$roof2", "", "M-21 -24L-10 -43H10L21 -24z")
        + &windows("M-5 -22h7v7h-7z")
}

// ---------------------------------------------------------------- nature

/// A limestone island of Hạ Long, its foot on the waterline: steep sides, a
/// lumpy top, a cap of leaves, shade on the left. `near` islands show their
/// cracks.
fn island(cx: f64, w: f64, h: f64, seed: u32, near: bool) -> String {
    let y = W;
    let mut r = Rnd::new(seed);
    let wave = noise(seed + 9);
    let k = ((w / 9.0).round() as usize).max(8);
    let skew = (r.next() - 0.5) * 0.6;
    let mut edge: Vec<(f64, f64)> = (0..=k)
        .map(|i| {
            let t = -1.0 + 2.0 * i as f64 / k as f64;
            let side = if t == 0.0 { 0.0 } else { t.signum() };
            let e = (1.0 - t.abs().powf(2.5 + skew * side)).max(0.0).powf(0.6);
            let q = 0.76 + 0.34 * wave(i as f64 * 0.55);
            (cx + t * w / 2.0, y - 4.0 - h * e * q)
        })
        .collect();
    edge[0].1 = y - 4.0;
    edge[k].1 = y - 4.0;
    let on = |f: f64| {
        let f = f * k as f64;
        let j = (f.floor() as usize).min(k - 1);
        let (a, b, u) = (edge[j], edge[j + 1], f - j as f64);
        (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
    };
    let foot = d!("M{} {}", cx - w / 2.0 + 3.0, y);
    let rise = |points: &[(f64, f64)]| foot.clone() + &smooth(points).replacen('M', "L", 1);
    let body = rise(&edge) + &d!("L{} {}z", cx + w / 2.0 - 3.0, y);
    let count = (w / 16.0).round();
    let mut cracks = String::new();
    for i in 0..count as usize {
        let (x, top) = on(0.5 + 0.42 * (i as f64 + r.of(0.5)) / count);
        let l = (y - top) * (0.2 + r.of(0.35));
        cracks += &d!(
            "M{} {}q{} {} 0 {}",
            x,
            top + h * 0.16,
            2.0 + r.of(2.0),
            l * 0.5,
            l
        );
    }
    // the leaves: bumps along the edge, a ragged line under them
    let m = ((w / 8.0).round() as usize).max(7);
    let top: Vec<(f64, f64)> = (0..=m)
        .map(|i| on(0.14 + 0.72 * i as f64 / m as f64))
        .collect();
    let mut leaves = d!("M{} {}", top[0].0, top[0].1 + 3.0);
    for (i, pair) in top.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let bow = (b.0 - a.0).hypot(b.1 - a.1) * 0.56;
        let end = if i + 1 == m { 3.0 } else { 0.0 };
        leaves += &d!("A{} {} 0 0 1 {} {}", bow, bow, b.0, b.1 + end);
    }
    let under: Vec<(f64, f64)> = (0..=m)
        .rev()
        .map(|i| {
            let e = (std::f64::consts::PI * i as f64 / m as f64).sin();
            let z = h * (0.05 + 0.2 * e * (0.4 + r.of(0.6)));
            let x = match i {
                0 => 1.0,
                i if i == m => -1.0,
                _ => 0.0,
            };
            (top[i].0 + x, top[i].1 + z)
        })
        .collect();
    leaves += &(smooth(&under).replacen('M', "L", 1) + "z");
    let half = on(0.5);
    let mut left: Vec<(f64, f64)> = edge.iter().copied().filter(|q| q.0 < half.0).collect();
    left.push(half);
    let shade = rise(&left)
        + &d!(
            "L{} {}L{} {}L{} {}z",
            half.0 + w * 0.05,
            half.1 + (y - half.1) * 0.35,
            half.0 - w * 0.02,
            half.1 + (y - half.1) * 0.6,
            half.0 + w * 0.03,
            y
        );
    let (paint, dark, green) = if near {
        ("url(#@g2)", r#"opacity=".6""#, r#"opacity=".5""#)
    } else {
        ("url(#@g1)", r#"opacity=".35""#, r#"opacity=".22""#)
    };
    let mut out =
        fill(paint, "", &body) + &fill("url(#@sh)", dark, &shade) + &fill("$tree", green, &leaves);
    if near {
        out += &line("$hi", 1.0, r#"opacity=".45""#, &cracks);
    }
    out
}

/// Height of the terraced hill at the left edge.
fn hill(x: f64) -> f64 {
    let t = ((x + 390.0) / 440.0).clamp(0.0, 1.0);
    5.0 + 190.0 * (1.0 - t * t * (3.0 - 2.0 * t)) * (1.0 + 0.07 * (x / 33.0).sin())
}

fn hill_y(x: f64) -> f64 {
    W + 6.0 - hill(x)
}

/// Ten steps of rice fields down the hill, a light edge on each.
fn terraces() -> String {
    let wave = noise(3);
    let mut out = String::new();
    for i in 0..10 {
        let f = 1.0 - f64::from(i) / 10.0;
        let edge: Vec<(f64, f64)> = (0..=21)
            .map(|k| {
                let x = X0 + 20.0 * f64::from(k);
                let y =
                    W + 6.0 - hill(x) * f + (wave(x / 38.0 + f64::from(i) * 9.0) - 0.5) * 22.0 * f;
                (x, y)
            })
            .collect();
        let edge = smooth(&edge);
        let colour = ["$r1", "$r2", "$r3", "$r2"][i as usize % 4];
        out += &(fill(colour, "", &(edge.clone() + "V380H-360z"))
            + &line("$hi", 1.0, r#"opacity=".5""#, &edge));
    }
    out
}

/// Round trees in one shape: middle x, width, height, seed.
fn trees(items: &[(f64, f64, f64, u32)], foot: f64) -> String {
    let d: String = items
        .iter()
        .map(|&(x, w, h, seed)| {
            let (crown, trunk) = tree_at(seed, w, h, (x, foot));
            crown + &trunk
        })
        .collect();
    fill("$tree", "", &d)
}

/// A low green isle in the water.
fn isle(x: f64, w: f64, h: f64) -> String {
    fill(
        "$l3",
        "",
        &d!(
            "M{} {}Q{} {} {} {}H{}Q{} {} {} {}z",
            x - w / 2.0,
            W + 2.0,
            x - w * 0.42,
            W - h,
            x - w * 0.25,
            W - h,
            x + w * 0.25,
            x + w * 0.42,
            W - h,
            x + w / 2.0,
            W + 2.0
        ),
    )
}

/// A few far birds.
fn birds(x: f64, y: f64, s: f64, count: u32) -> String {
    let mut r = Rnd::new(count * 7 + x as u32);
    let mut out = String::new();
    for i in 0..count {
        let a = x + f64::from(i) * 15.0 * s + r.of(8.0);
        let b = y - f64::from(i % 3) * 8.0 * s - r.of(6.0);
        let w = 5.5 * s * (0.8 + r.of(0.4));
        out += &d!(
            "M{} {}Q{} {} {} {}Q{} {} {} {}",
            a - w,
            b - w * 0.35,
            a - w * 0.4,
            b - w * 0.65,
            a,
            b,
            a + w * 0.4,
            b - w * 0.65,
            a + w,
            b - w * 0.35
        );
    }
    out
}

/// A junk with two ribbed sails; `f` -1 sails left.
fn junk(x: f64, y: f64, s: f64, f: f64) -> String {
    put(
        x,
        y,
        (s * f, s),
        &(line("$wood", 1.4, "", "M-10 -5V-44M9 -8V-52")
            + &fill(
                "$sail",
                "",
                "M-13 -7Q-17 -26 -10 -42Q0 -34 2 -7zM4 -12Q2 -36 9 -50Q21 -36 20 -12z",
            )
            + &line(
                "$sail2",
                1.0,
                "",
                "M-14 -14L2 -12M-14.5 -21L1 -19M-14 -28L-1 -26.5M-12.5 -35L-4 -33.5M3.6 -20L20 -19M4.2 -28L18.6 -27M5.4 -36L16.4 -35M7 -43L13.4 -42.5",
            )
            + &fill(
                "$wood",
                "",
                "M-24 -5Q-20 3 -12 4H14Q22 2 27 -8L20 -6H-18zM6 -11h11v5h-11z",
            )
            + &fill("$win", "", "M8 -9.5h2.4v2.4h-2.4zM12.4 -9.5h2.4v2.4h-2.4z")),
    )
}

/// A sampan with its rower in a nón lá; `hood` adds the woven roof.
fn sampan(x: f64, y: f64, s: f64, hood: bool) -> String {
    let hood = if hood {
        fill("$thatch", "", "M-10 -1Q-9 -8 -2 -8T6 -1z")
    } else {
        String::new()
    };
    at(
        x,
        y,
        s,
        &(hood
            + &fill(
                "$wood",
                "",
                "M-24 -4Q-14 3 0 3T24 -4Q14 -1 0 -1T-24 -4zM12 -1q0 -8 2 -9q3 1 3 9z",
            )
            + &fill("$hat", "", "M9.5 -10.5L14.8 -14.5 20 -10.5z")
            + &line("$wood", 1.1, "", "M18 -7L29 4")),
    )
}

/// Short light strokes on the water, longer towards the foot.
fn ripples() -> String {
    let mut r = Rnd::new(23);
    let mut out = String::new();
    for i in 0..70 {
        let t = r.next().powf(0.8);
        let y = W + 3.0 + (416.0 - W - 3.0) * t;
        let w = 6.0 + 26.0 * t * r.next() + 8.0 * t;
        let x = -355.0 + 2145.0 * ((f64::from(i) + r.next()) / 70.0);
        out += &d!("M{} {}h{}", x, y, w);
    }
    line("$rip", 1.3, r#"opacity=".75""#, &out)
}

// ---------------------------------------------------------------- the scene

/// Everything that stands at the water, and so is mirrored in it.
fn places() -> String {
    let (far, far_lit) = towers(5, (1400.0, 1800.0), 120.0, 30.0);
    let (near, near_lit) = towers(9, (1560.0, 1800.0), 80.0, 24.0);
    let coconut =
        |x, y, s, h, lean, seed| at(x, y, s, &fill("$tree", "", &palm(h, lean, seed, 9, 30.0)));
    let wood = |items: &[(f64, f64, f64, u32)]| trees(items, W);
    at(
        0.0,
        W,
        1.0,
        &(fill("$l1", r#"opacity=".9""#, &far) + &far_windows(&far_lit)),
    ) + &island(118.0, 64.0, 66.0, 41, true)
        + &island(196.0, 46.0, 84.0, 42, false)
        + &island(250.0, 70.0, 58.0, 43, true)
        + &island(44.0, 40.0, 40.0, 46, false)
        // Hà Nội
        + &isle(392.0, 92.0, 6.0)
        + &wood(&[(352.0, 20.0, 18.0, 3), (430.0, 24.0, 22.0, 4)])
        + &at(392.0, W - 5.0, 0.95, &thap_rua())
        + &isle(498.0, 86.0, 4.0)
        + &wood(&[(466.0, 22.0, 26.0, 5), (534.0, 20.0, 22.0, 6)])
        + &at(500.0, W - 3.0, 0.95, &khue_van_cac())
        // Huế
        + &isle(640.0, 210.0, 5.0)
        + &wood(&[
            (556.0, 26.0, 26.0, 7),
            (612.0, 22.0, 20.0, 8),
            (736.0, 24.0, 24.0, 9),
        ])
        + &at(584.0, W - 4.0, 0.86, &thien_mu())
        + &at(674.0, W - 4.0, 0.9, &ngo_mon())
        // Đà Nẵng, Hội An
        + &at(886.0, W + 2.0, 0.98, &cau_rong())
        + &isle(1092.0, 150.0, 4.0)
        + &wood(&[(1034.0, 22.0, 26.0, 10), (1152.0, 26.0, 24.0, 11)])
        + &at(1092.0, W - 1.0, 0.95, &chua_cau())
        // the Chăm towers
        + &isle(1250.0, 120.0, 8.0)
        + &coconut(1196.0, W - 4.0, 0.8, 64.0, -10.0, 5)
        + &wood(&[(1290.0, 26.0, 18.0, 12)])
        + &at(1246.0, W - 7.0, 0.95, &cham())
        // Sài Gòn
        + &isle(1420.0, 190.0, 4.0)
        + &coconut(1346.0, W - 2.0, 0.85, 70.0, 8.0, 7)
        + &wood(&[(1356.0, 22.0, 18.0, 13), (1486.0, 26.0, 22.0, 14)])
        + &at(1420.0, W - 3.0, 0.95, &ben_thanh())
        + &at(
            0.0,
            W,
            1.0,
            &(fill("$steel", r#"opacity=".65""#, &near) + &far_windows(&near_lit)),
        )
        + &at(1600.0, W, 1.02, &landmark_81())
        + &at(1680.0, W, 1.0, &bitexco())
        + &wood(&[
            (1540.0, 26.0, 20.0, 15),
            (1640.0, 24.0, 18.0, 16),
            (1720.0, 30.0, 22.0, 17),
            (1770.0, 28.0, 24.0, 18),
        ])
}

/// The dark banks at the two lower corners.
fn banks() -> String {
    let bank = |x: (f64, f64), seed, h: fn(f64) -> f64| {
        let ridge = Ridge {
            x,
            base: 424.0,
            seed,
            rough: 0.25,
            len: 40.0,
            sharp: false,
            h,
        };
        area(&ridge.points(), 424.0)
    };
    let left = bank((X0, -60.0), 5, |x| {
        34.0 * (1.0 - (x + 360.0) / 300.0).max(0.0).powf(0.8) + 2.0
    });
    let right = bank((1520.0, X1), 6, |x| {
        38.0 * ((x - 1520.0) / 280.0).max(0.0).powf(0.8) + 2.0
    });
    fill(
        "$l4",
        "",
        &(left
            + &right
            + &reeds(8, (-356.0, -140.0), 412.0, 30.0, 30)
            + &reeds(9, (1620.0, 1798.0), 412.0, 26.0, 26)),
    ) + &at(
        1752.0,
        396.0,
        0.95,
        &fill("$l4", "", &palm(104.0, -22.0, 4, 10, 38.0)),
    ) + &at(
        1790.0,
        394.0,
        0.8,
        &fill("$l4", "", &palm(80.0, 12.0, 8, 9, 36.0)),
    )
}

fn drawing() -> String {
    let ridge = |x, seed, rough, len, h: fn(f64) -> f64| {
        let ridge = Ridge {
            x,
            base: W,
            seed,
            rough,
            len,
            sharp: true,
            h,
        };
        area(&ridge.points(), W)
    };
    let far = ridge((X0, X1), 21, 0.42, 110.0, |x| {
        40.0 + 190.0 * bump(x, -330.0, 170.0)
            + 70.0 * bump(x, -60.0, 200.0)
            + 30.0 * bump(x, 760.0, 260.0)
            + 40.0 * bump(x, 1180.0, 240.0)
    });
    let middle = ridge((X0, 1340.0), 33, 0.4, 80.0, |x| {
        24.0 + 120.0 * bump(x, -250.0, 130.0)
            + 34.0 * bump(x, 620.0, 160.0)
            + 48.0 * bump(x, 1130.0, 150.0)
    });
    let lamps: String = [
        (-214.0, hill_y(-205.0) - 13.0, 24.0),
        (-296.0, hill_y(-290.0) - 10.0, 20.0),
        (-178.0, hill_y(-172.0) - 9.0, 16.0),
        (500.0, W - 40.0, 30.0),
        (584.0, W - 50.0, 26.0),
        (674.0, W - 32.0, 34.0),
        (1092.0, W - 34.0, 46.0),
        (1050.0, W - 40.0, 26.0),
        (1134.0, W - 40.0, 26.0),
        (1420.0, W - 34.0, 30.0),
        (886.0, W - 20.0, 46.0),
        // the junks
        (161.0, W + 5.0, 20.0),
        (284.0, W - 0.4, 11.0),
    ]
    .iter()
    .map(|&(x, y, r)| light(x, y, r))
    .collect();
    let paints = paints()
        + &upright("@wa", (W, FOOT), ("$water", 1.0), ("$water2", 1.0))
        + &upright("@sh", (170.0, W), ("$shade", 0.34), ("$shade", 0.0))
        + &upright("@g2", (200.0, W + 4.0), ("$l2", 1.0), ("$m2", 1.0));
    let (glow, house) = (
        ellipse((820.0, W), (780.0, 140.0), "url(#@gl)", ""),
        stilt_house(),
    );
    let hut = |x: f64, on: f64, down: f64, s: f64| at(x, hill_y(on) + down, s, &house);
    format!("<defs>{paints}</defs>")
        + &format!(r#"<g class="sc-nt">{}</g>"#, stars(5))
        + &glow
        + &fill("url(#@g0)", "", &far)
        + &mist(-150.0, 310.0, 420.0, 36.0, 0.8)
        + &mist(1000.0, 330.0, 460.0, 30.0, 0.7)
        + &fill("url(#@g1)", "", &middle)
        + &mist(-60.0, 346.0, 300.0, 24.0, 0.9)
        + &mist(900.0, 352.0, 640.0, 20.0, 0.85)
        + &format!(r#"<g id="@pl">{}</g>"#, places())
        + &terraces()
        + &hut(-214.0, -205.0, 4.0, 0.95)
        + &hut(-296.0, -290.0, 5.0, 0.8)
        + &hut(-178.0, -172.0, 4.0, 0.7)
        + &trees(&[(-250.0, 26.0, 26.0, 20)], hill_y(-250.0) + 4.0)
        + &trees(
            &[(-120.0, 26.0, 24.0, 21), (-136.0, 18.0, 18.0, 22)],
            hill_y(-120.0) + 4.0,
        )
        + &mist(330.0, 370.0, 420.0, 10.0, 0.8)
        + &mist(1200.0, 370.0, 420.0, 9.0, 0.6)
        + &fill("$l3", "", "M1330 372H1800v5H1330z")
        + &fill("url(#@wa)", "", "M-360 372h2160v48h-2160z")
        // the places upside down in the water, two fifths as high
        + &format!(
            r##"<use href="#@pl" transform="matrix(1 0 0 -.4 0 {})" opacity=".3"/>"##,
            num(W * 1.4)
        )
        + &ripples()
        + &format!(r#"<g class="sc-nt">{lamps}</g>"#)
        + &junk(150.0, W + 13.0, 1.0, 1.0)
        + &junk(290.0, W + 4.0, 0.55, -1.0)
        + &sampan(770.0, W + 24.0, 0.9, false)
        + &sampan(1330.0, W + 27.0, 1.05, true)
        + &banks()
        + &line(
            "$l3",
            1.4,
            r#"class="sc-dy" opacity=".8""#,
            &(birds(300.0, 250.0, 0.8, 5) + &birds(980.0, 268.0, 0.7, 4)),
        )
}

// ---------------------------------------------------------------- output

fn colour(name: &str) -> String {
    format!("var(--sc-{name})")
}

const COMMENT: &str = "{#- Day scene of the light theme, inlined (RQ-04), generated by `cargo xtask art` (drawn for qdash, Apache-2.0; every place described in tools/art/NOTES.md): Vietnam from north to south along one water. Its colours are in css/scene-day.css. -#}";

pub fn partial() -> String {
    let scene = tidy(&scene("scene__art--day", &drawing()));
    format!("{COMMENT}\n{}\n", finish(&scene, "qd-", colour))
}

const ACTORS_COMMENT: &str = "{#- Day actors (R2-PLAN § 2.1, § 2.3), generated by `cargo xtask art`: the plane, the boat and the birds, each its own small <svg> box. Printed inside <template id=\"qd-actors-day\">, so nothing here renders until features/scene.js clones it into .scene__life. Where each starts and how it travels: .act--* in css/scene-day.css. -#}";

/// Actors: each a small box of its own (R2-PLAN § 2.1 rule 2), printed inside
/// `<template id="qd-actors-day">`; its class in css/scene-day.css (`.act--*`)
/// says where it starts and how it travels.
pub fn actors() -> String {
    let windows: String = (0..7)
        .map(|i| rect(18.0 + 4.0 * f64::from(i), 10.0, 1.6, 1.4))
        .collect();
    let birds: String = [(2, 12), (16, 6), (28, 14), (40, 4), (46, 16)]
        .iter()
        .map(|(x, y)| format!("M{x} {y}q3 -3 6 0q3 -3 6 0"))
        .collect();
    let act = |id: &str, view: &str, inside: &str| {
        format!(
            r#"<svg class="act act--{id}" data-actor="{id}" viewBox="0 0 {view}" stroke-linecap="round" aria-hidden="true" focusable="false">{inside}</svg>"#
        )
    };
    let all = [
        ACTORS_COMMENT.to_owned(),
        // fuselage and tail fin, nose right; then the wings
        act(
            "plane",
            "58 20",
            &(fill(
                "$steel",
                "",
                "M56 11L50 9H18L8 4H4L8 10L2 11L8 13H50zM34 11L26 18H22L26 11zM34 10L28 5H25L28 10z",
            ) + &fill("$rip", "", &windows)),
        ),
        // the hull of a small boat (ghe), the oar post, the rower, the nón lá
        act(
            "boat",
            "46 26",
            &(fill(
                "$wood",
                "",
                "M2 16Q22 24 44 15L41 19Q22 25 5 19zM28 15V7M14 16V10a4 4 0 0 1 8 0V16z",
            ) + &line("$wood", 1.4, "", "M27 8L36 22")
                + &fill("$hat", "", "M11 10L18 4L25 10z")),
        ),
        act("birds", "60 22", &line("$l3", 1.5, "", &birds)),
    ];
    finish(&(all.join("\n") + "\n"), "qd-", colour)
}
