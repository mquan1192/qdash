//! Night scene of the dark theme (owner, 02/01/2027): the house one dreams
//! of in the countryside, with paddies and gardens around it. Left to right:
//! bamboo, hay and a buffalo by the paddies, vegetable beds, the house on its
//! lawn with a drive, a lotus pond, chickens at their coop, and an old banyan
//! with a swing; far huts and hills behind. Above it four constellations in
//! the side gutters of a wide screen. The owner chose the calm version: the
//! house and the car sink into the night, about half the windows are lit.
//! Described in words in tools/art/NOTES.md before it was drawn.
//!
//! One palette, so the colours are written into the drawing.

use super::brush::{
    FOOT, Ridge, Rnd, X0, X1, area, at, bamboo, bump, d, disc, dot, ellipse, fill, finish, light,
    line, mist, n, noise, num, paints, palm, put, rect, reeds, scene, smooth, stars, tree, upright,
};
use super::life::{car, chick, coop, dog, hen, motorcycle, rooster};
use super::tidy::tidy;

/// The horizon of the fields.
const H: f64 = 336.0;
/// The ground line of the house.
const Y: f64 = 382.0;

const COLOURS: &[(&str, &str)] = &[
    ("l0", "#0c1b24"),
    ("l1", "#102630"),
    ("l3", "#0a181d"),
    ("l4", "#050d10"),
    ("mist", "#1b3742"),
    ("glow", "#215059"),
    ("rip", "#4a727b"),
    ("hi", "#54808a"),
    ("tree", "#1e443c"),
    ("wood", "#0a1417"),
    ("sail", "#4a352f"),
    ("thatch", "#3a3527"),
    ("win", "#cea86c"),
    ("win2", "#a97a44"),
    ("wdim", "#2a3434"),
    ("lit", "#a38453"),
    ("star", "#dcd6c2"),
    ("wall", "#26383c"),
    ("wall2", "#1b2b2f"),
    ("stone", "#263a3e"),
    ("stone2", "#1a2a2e"),
    ("gold", "#c9953f"),
    ("r3", "#2f5c4d"),
    ("leaf", "#24493f"),
    ("leaf2", "#1f5a55"),
    ("lawn", "#16342e"),
    ("lawn2", "#0a1b1a"),
    ("fruit", "#80613b"),
    ("soil", "#0d1d1e"),
    ("pad", "#25464f"),
    ("pad2", "#16303a"),
    ("lotus", "#785e68"),
    ("fl2", "#767868"),
    ("fly", "#9aa171"),
    ("dk", "#081215"),
    // the house
    ("wallh", "#434843"),
    ("wallh2", "#4c504a"),
    ("trim", "#262a29"),
    ("door", "#3a2e26"),
    ("tl1", "#3a2e2c"),
    ("tl2", "#2a2324"),
    ("tl3", "#4f423c"),
    ("glass", "#425c60"),
    ("path", "#2e3d3e"),
    // the car and the motorcycle
    ("car", "#495755"),
    ("carhi", "#62716f"),
    ("carsh", "#344241"),
    ("tyre", "#0b1012"),
    ("rim", "#556567"),
    ("tail", "#6c3836"),
    ("moto", "#2d4c64"),
    ("moto2", "#586566"),
    // the animals
    ("dog", "#6f5e46"),
    ("dog2", "#847e6a"),
    ("hen1", "#65402f"),
    ("hen2", "#6f5f47"),
    ("comb", "#7b3b36"),
    ("beak", "#806d3d"),
    // the constellations when they light up
    ("saol", "#e6c784"),
    // the actors (the small things that move now and then)
    ("glint", "#ede5cf"),
    ("fish", "#8fa598"),
    ("duck", "#33473f"),
    ("down", "#9db3a6"),
    ("bill", "#5a5038"),
    ("comet", "#f1ead6"),
    ("firefly", "#c9cb8c"),
];

fn colour(name: &str) -> String {
    COLOURS
        .iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("no colour ${name}"))
        .1
        .to_owned()
}

// ---------------------------------------------------------------- fields

/// A clump of bamboo: `kind` 0 or 1 of the two in `<defs>`.
fn clump(kind: u8, x: f64, y: f64, s: f64, side: f64) -> String {
    format!(
        r##"<use href="#@b{kind}" transform="translate({} {}) scale({} {})"/>"##,
        n(x),
        n(y),
        num(s * side),
        num(s)
    )
}

fn coconut(x: f64, y: f64, s: f64, (h, lean, seed): (f64, f64, u32)) -> String {
    at(x, y, s, &fill("$tree", "", &palm(h, lean, seed, 10, 34.0)))
}

/// A thatched house of three rooms, far off.
fn hut(x: f64, y: f64, s: f64, side: f64) -> String {
    put(
        x,
        y,
        (s * side, s),
        &(fill("$wall", "", "M-50 -30h100v30h-100z")
            + &fill("$dk", r#"opacity=".5""#, "M-50 -30h100v7h-100z")
            + &fill(
                "$thatch",
                "",
                "M-64 -26Q-48 -44 -38 -62Q0 -66 38 -62Q48 -44 64 -26Q0 -31 -64 -26z",
            )
            + &line(
                "$hi",
                1.0,
                r#"opacity=".25""#,
                "M-46 -36Q0 -41 46 -36M-41 -46Q0 -50 41 -46M-37 -55Q0 -58 37 -55",
            )
            + &line("$hi", 1.6, r#"opacity=".7""#, "M-38 -62Q0 -66 38 -62")
            + &fill(
                "$win",
                "",
                "M-9 -23h18v23h-18zM-36 -21h16v11h-16zM20 -21h16v11h-16z",
            )
            + &line(
                "$wall2",
                1.6,
                "",
                "M0 -23V0M-28 -21v11M28 -21v11M-36 -15.5h16M20 -15.5h16",
            )
            + &fill("$soil", "", "M-54 0h108v3h-108z")),
    )
}

/// The paddies: one sheet of water, rows of young rice, crooked dikes.
fn paddies() -> String {
    const ROWS: [f64; 5] = [6.0, 15.0, 27.0, 43.0, 63.0];
    let wave = noise(7);
    let mut along = String::new();
    for (i, y) in ROWS.iter().enumerate() {
        let k = i as f64;
        let points: Vec<(f64, f64)> = (0..=24)
            .map(|q| {
                let x = X0 + 90.0 * f64::from(q);
                let bend = (wave(x / 240.0 + k * 31.0) - 0.5) * (5.0 + k * 3.4);
                (x, H + y + bend)
            })
            .collect();
        let crest: Vec<_> = points.iter().map(|p| (p.0, p.1 - 1.0 - k * 0.5)).collect();
        along += &(line("$soil", 1.6 + k * 1.1, "", &smooth(&points))
            + &line("$hi", 0.7, r#"opacity=".3""#, &smooth(&crest)));
    }
    let edges: Vec<f64> = [2.0].into_iter().chain(ROWS).chain([92.0]).collect();
    let mut r = Rnd::new(19);
    let (mut across, mut rice) = (String::new(), String::new());
    for (i, pair) in edges.windows(2).enumerate() {
        let (k, top, high) = (i as f64, H + pair[0], pair[1] - pair[0]);
        let step = 150.0 + k * 46.0;
        let (mut dikes, mut plants) = (String::new(), String::new());
        let mut x = -400.0 + r.of(80.0);
        while x < X1 {
            let q = (x - 720.0) * 0.06 * (1.0 + k * 0.3) + (r.next() - 0.5) * 14.0;
            dikes += &d!(
                "M{} {}q{} {} {} {}",
                x,
                top,
                q * 0.2,
                high * 0.5,
                q,
                high + 2.0
            );
            if r.next() < 0.55 {
                let rows = (i / 2 + 2) as f64;
                let mut row = 0.0;
                while row < rows {
                    let y = top + high * (row + 0.9) / (rows + 0.5);
                    plants += &d!(
                        "M{} {}q{} {} {} 0",
                        x + 12.0 + row * q / rows,
                        y,
                        step * 0.3,
                        (r.next() - 0.5) * 4.0,
                        step * 0.6
                    );
                    row += 1.0;
                }
            }
            x += step * (0.7 + r.of(0.6));
        }
        across += &line("$soil", 1.5 + k * 0.9, "", &dikes);
        rice += &format!(
            r#"<path stroke-width="{}" stroke-dasharray="1.2 {}" d="{plants}"/>"#,
            num(2.0 + k * 1.1),
            num(3.5 + k * 1.1)
        );
    }
    fill("url(#@pd)", "", "M-360 337h2160v92h-2160z")
        + &format!(r#"<g fill="none" stroke="$r3" stroke-linecap="butt">{rice}</g>"#)
        + &across
        + &along
}

/// A buffalo lying down.
const BUFFALO: &str =
    "M-26 -2Q-30 -18 -12 -19Q6 -21 16 -15Q24 -22 30 -17Q36 -14 38 -8Q34 -4 28 -6Q24 0 18 0H-22z";

fn buffalo() -> String {
    fill("$l3", "", BUFFALO)
        + &line(
            "$stone",
            2.0,
            "",
            "M24 -17Q16 -28 27 -29M30 -17Q38 -27 29 -30",
        )
        + &line(
            "$hi",
            1.1,
            r#"opacity=".6""#,
            "M-26 -6Q-27 -18 -12 -19Q6 -21 16 -15",
        )
}

fn haystack() -> String {
    fill(
        "$thatch",
        "",
        "M-15 0Q-18 -24 0 -32Q18 -24 15 0zM-1 -38h2v8h-2z",
    ) + &line("$hi", 1.1, r#"opacity=".5""#, "M2 -30Q15 -22 13 -3")
}

/// The old banyan with its hanging roots and a swing.
fn banyan() -> String {
    let crown: String = [
        (-58.0, -98.0, 26.0),
        (-20.0, -124.0, 34.0),
        (28.0, -118.0, 32.0),
        (64.0, -96.0, 24.0),
        (-76.0, -82.0, 16.0),
        (4.0, -92.0, 22.0),
    ]
    .iter()
    .map(|&(x, y, r)| disc(x, y, r))
    .collect();
    fill(
        "$l4",
        "",
        "M-30 2Q-12 -6 -14 -40Q-18 -66 -48 -92L-42 -98Q-16 -78 -6 -62Q-4 -84 2 -104H8Q6 -82 10 -62Q22 -84 46 -98L50 -92Q22 -68 18 -40Q18 -8 36 2Q20 -2 12 2Q2 -4 -6 2Q-18 -3 -30 2z",
    ) + &fill("$l3", "", &tree(33, 200.0, 176.0).0)
        + &fill("$tree", r#"opacity=".9""#, &crown)
        + &line(
            "$l4",
            1.3,
            "",
            "M-62 -74v34M-46 -72v50M-34 -76v30M46 -76v46M58 -74v30M70 -76v22",
        )
        + &line("$stone2", 1.2, "", "M-46 -88V-16M-28 -92V-16")
        + &fill("$stone", "", "M-50 -16h26v2.8h-26z")
}

// ---------------------------------------------------------------- the house

/// A window `c` panes wide and two high; not every room has its light on.
fn window((x, y): (f64, f64), (w, h): (f64, f64), lit: bool) -> String {
    let bars = d!("M{} {}v{}M{} {}h{}", x + w / 2.0, y, h, x, y + h / 2.0, w);
    fill("$trim", "", &rect(x - 1.3, y - 1.3, w + 2.6, h + 2.6))
        + &fill(
            if lit { "url(#@wi)" } else { "$wdim" },
            "",
            &rect(x, y, w, h),
        )
        + &line("$trim", 1.0, "", &bars)
}

/// A hipped tile roof round x: half the width of its eave (at y) and of its
/// ridge, and its height.
fn hipped(x: f64, y: f64, w: f64, t: f64, h: f64) -> String {
    let count = (w / 5.0).round();
    let rows: String = (1..count as u32)
        .map(|i| {
            let q = -1.0 + 2.0 * f64::from(i) / count;
            d!("M{} {}L{} {}", x + q * w, y, x + q * t, y - h)
        })
        .collect();
    let bow = t + (w - t) * 0.45;
    let shape = d!(
        "M{} {}Q{} {} {} {}H{}Q{} {} {} {}z",
        x - w,
        y,
        x - bow,
        y - h * 0.35,
        x - t,
        y - h,
        x + t,
        x + bow,
        y - h * 0.35,
        x + w,
        y
    );
    fill("$tl1", "", &shape)
        + &line("$tl2", 1.0, r#"opacity=".8""#, &rows)
        + &line("$tl3", 2.2, "", &d!("M{} {}H{}", x - t, y - h, x + t))
        + &fill("$tl2", "", &rect(x - w, y - 0.6, 2.0 * w, 2.6))
}

/// The house, its middle at x 0 and its ground line at y 0: two storeys, a
/// gable with a balcony, a veranda, two low wings, a glasshouse.
fn house() -> String {
    let plants: String = [
        (146.0, -6.0, 5.0),
        (156.0, -8.0, 6.0),
        (170.0, -6.0, 5.0),
        (181.0, -7.0, 5.0),
    ]
    .iter()
    .map(|&(x, y, r)| disc(x, y, r))
    .collect();
    let glasshouse = fill(
        "$wdim",
        r#"opacity=".8""#,
        "M138 0V-28Q146 -44 162 -44T188 -28V0z",
    ) + &line(
        "$glass",
        1.3,
        "",
        "M138 0V-28Q146 -44 162 -44T188 -28V0M138 -28H188M138 -14H188M150 0V-41M163 0V-44M176 0V-41",
    ) + &fill("$tree", r#"opacity=".9""#, &plants);
    let wings = fill("$wallh", "", "M-188 -36h120v36h-120zM68 -36h96v36h-96z")
        + &fill(
            "$dk",
            r#"opacity=".35""#,
            "M-188 -36h120v6h-120zM68 -36h96v6h-96z",
        )
        + &[
            (-180.0, false),
            (-156.0, false),
            (-132.0, true),
            (-94.0, false),
            (80.0, false),
            (106.0, true),
            (138.0, false),
        ]
        .map(|(x, lit)| window((x, -27.0), (17.0, 20.0), lit))
        .concat()
        + &fill("$trim", "", "M-113 0V-27h15V0z")
        + &fill("$wdim", "", "M-111.5 0V-25.5h5.5V0zM-105 0V-25.5h5.5V0z")
        + &hipped(-129.0, -36.0, 67.0, 47.0, 25.0)
        + &hipped(117.0, -36.0, 55.0, 37.0, 23.0);
    let chimney = fill("$tl2", "", "M38 -112h11v24h-11zM36 -114h15v4h-15z")
        + &line("$hi", 2.6, r#"opacity=".22""#, "M43 -116q-7 -7 0 -13t2 -14");
    let main = fill("$wallh", "", "M-70 -76h140v76h-140z")
        + &fill("$dk", r#"opacity=".35""#, "M-70 -76h140v7h-140z")
        + &window((-58.0, -67.0), (20.0, 18.0), true)
        + &window((38.0, -67.0), (20.0, 18.0), false)
        + &hipped(0.0, -76.0, 82.0, 46.0, 30.0);
    let gable = fill("$wallh2", "", "M-27 0V-80L0 -104L27 -80V0z")
        + &fill("$tl1", "", "M-34 -76L0 -109L34 -76L30 -73L0 -101L-30 -73z")
        + &line("$tl3", 1.6, "", "M-34 -76L0 -109L34 -76")
        + &fill("url(#@wi)", "", &disc(0.0, -87.0, 5.0))
        + &line("$trim", 1.0, "", "M0 -92v10M-5 -87h10")
        + &fill("url(#@wi)", "", "M-15 -46V-62Q0 -76 15 -62V-46z")
        + &line(
            "$trim",
            1.3,
            "",
            "M-15 -46V-62Q0 -76 15 -62V-46M0 -69V-46M-15 -58H15",
        );
    let mut rail = "M-73 -10H-31M31 -10H73".to_owned();
    for i in 0..30 {
        let x = -72.0 + 5.0 * f64::from(i);
        if x.abs() > 31.0 {
            rail += &d!("M{} -10V0", x);
        }
    }
    let balcony: String = (0..=10)
        .map(|i| d!("M{} -54V-45", -21.0 + 4.2 * f64::from(i)))
        .collect();
    let veranda = window((-58.0, -27.0), (20.0, 22.0), true)
        + &window((38.0, -27.0), (20.0, 22.0), true)
        + &fill("$door", "", "M-11 0V-26Q0 -35 11 -26V0z")
        + &fill(
            "url(#@wi)",
            "",
            "M-9 -2V-25Q-5 -30 -1 -31V-2zM1 -2V-31Q5 -30 9 -25V-2z",
        )
        + &line("$door", 1.4, "", "M-9 -14H9")
        + &fill("$tl1", "", "M-80 -36L-72 -45H72L80 -36z")
        + &fill("$tl2", "", "M-80 -37h160v2.6h-160z")
        + &fill(
            "$trim",
            "",
            "M-76 -35h3.4v35h-3.4zM-32 -35h3.4v35h-3.4zM28.6 -35h3.4v35h-3.4zM72.6 -35h3.4v35h-3.4z",
        )
        + &line("$trim", 1.0, "", &rail)
        + &line("$trim", 1.1, "", &(balcony + "M-22 -54H22"));
    let steps = fill(
        "$path",
        "",
        "M-18 0h36l4 4h-44zM-24 4h48l5 4h-58zM-192 0h174v2.6h-174zM18 0h198v2.6h-198z",
    );
    at(26.0, 0.0, 1.0, &glasshouse) + &wings + &chimney + &main + &gable + &veranda + &steps
}

// ---------------------------------------------------------------- the garden

/// Low round shrubs: x, y, size.
fn shrubs(items: &[(f64, f64, f64)]) -> String {
    let d: String = items
        .iter()
        .map(|&(x, y, r)| {
            disc(x, y, r)
                + &disc(x + r * 0.9, y + r * 0.25, r * 0.7)
                + &disc(x - r * 0.9, y + r * 0.25, r * 0.7)
        })
        .collect();
    fill("$leaf", "", &d)
}

/// A round tree with fruit.
fn fruit_tree(x: f64, y: f64, s: f64, seed: u32) -> String {
    let mut r = Rnd::new(seed);
    let fruit: String = (0..8)
        .map(|_| dot(-13.0 + r.of(26.0), -38.0 + r.of(20.0)))
        .collect();
    let (crown, trunk) = tree(seed, 42.0, 40.0);
    at(
        x,
        y,
        s,
        &(fill("$leaf", "", &(crown + &trunk)) + &line("$fruit", 3.4, "", &fruit)),
    )
}

/// Vegetable beds in rows, and beans on a trellis.
fn vegetables() -> String {
    let (mut beds, mut plants) = (String::new(), String::new());
    for i in 0..4 {
        let k = f64::from(i);
        let (y, left, right) = (Y + 9.0 + k * 9.5, 360.0 - k * 9.0, 482.0 - k * 5.0);
        beds += &d!("M{} {}H{}l-3 5H{}z", left, y, right, left - 4.0);
        let mut x = left + 4.0;
        while x < right - 3.0 {
            plants += &disc(x, y - 0.5, 2.6 + k * 0.35);
            x += 8.0 + k;
        }
    }
    let beans: String = [
        (456.0, 369.0, 5.0),
        (466.0, 365.0, 5.0),
        (478.0, 368.0, 6.0),
        (491.0, 365.0, 5.0),
        (503.0, 368.0, 6.0),
        (512.0, 366.0, 4.0),
    ]
    .iter()
    .map(|&(x, y, r)| disc(x, y, r))
    .collect();
    fill("$soil", "", &beds)
        + &fill("$leaf", "", &plants)
        + &at(
            -76.0,
            0.0,
            1.0,
            &(line(
                "$stone",
                1.4,
                "",
                "M446 387l7 -24l7 24M474 387l7 -24l7 24M502 387l7 -24l7 24M449 365H515",
            ) + &fill("$leaf", "", &beans)),
        )
}

fn fence() -> String {
    let mut d = "M298 377H498M970 377H1148".to_owned();
    for (from, count) in [(302.0, 28), (970.0, 26)] {
        for i in 0..count {
            d += &d!("M{} 383v-9", from + 7.0 * f64::from(i));
        }
    }
    line("$stone", 1.3, "", &d)
}

const POND: &str = "M800 400C850 390 960 391 1000 400C1024 410 990 421 920 422C850 423 800 420 786 412C780 406 786 402 800 400z";

/// The pond with its lotus and a landing stage.
fn pond(leaves: &str) -> String {
    let flower = |x, y| {
        d!(
            "M{} {}q-5 -3 -4 -8q3 2 4 4q0 -5 2 -7q2 2 2 7q1 -2 4 -4q1 5 -4 8z",
            x,
            y
        )
    };
    fill("url(#@pd)", "", POND)
        + &line("$hi", 1.1, r#"opacity=".5""#, POND)
        + &ellipse((856.0, 409.0), (58.0, 9.0), "url(#@lp)", "")
        + &line(
            "$rip",
            1.2,
            "",
            "M816 404h34M842 409h40M824 414h26M880 416h22",
        )
        + &fill("$leaf", "", leaves)
        + &fill(
            "$lotus",
            "",
            &(flower(944, 403) + &flower(966, 409) + &flower(982, 402)),
        )
        + &at(900.0, 410.0, 1.0, &duck())
        + &line(
            "$stone",
            2.4,
            "",
            "M786 402l44 6M786 402v7M808 405v7M830 408v7",
        )
}

fn lamp_post(x: f64) -> String {
    let y = Y + 14.0;
    line("$wood", 1.5, "", &d!("M{} {}v-15", x, y))
        + &fill("$win", "", &rect(x - 2.2, y - 20.0, 4.4, 5.5))
        + &light(x, y - 17.0, 22.5)
}

/// A string of small lamps hung between two points.
fn lamps((x0, y0): (f64, f64), (x1, y1): (f64, f64), sag: f64, count: u32) -> String {
    let (mx, my) = ((x0 + x1) / 2.0, y0.max(y1) + sag);
    let bow = |a: f64, b: f64, c: f64, t: f64| {
        let q = 1.0 - t;
        q * q * a + 2.0 * q * t * b + t * t * c
    };
    let bulbs: String = (1..count)
        .map(|i| {
            let t = f64::from(i) / f64::from(count);
            dot(bow(x0, mx, x1, t), bow(y0, my, y1, t) + 1.6)
        })
        .collect();
    line(
        "$stone2",
        0.8,
        "",
        &d!("M{} {}Q{} {} {} {}", x0, y0, mx, my, x1, y1),
    ) + &line("$win", 6.0, r#"opacity=".18""#, &bulbs)
        + &line("$win", 2.4, "", &bulbs)
}

fn fireflies() -> String {
    let mut r = Rnd::new(44);
    let mut d = String::new();
    for _ in 0..30 {
        let (x, y) = (-340.0 + r.of(2120.0), H - 40.0 + r.of(74.0));
        // none in front of the house
        if !(x > 540.0 && x < 920.0 && y < Y) {
            d += &dot(x, y);
        }
    }
    line("$fly", 7.0, r#"opacity=".12""#, &d) + &line("$fly", 2.1, r#"opacity=".8""#, &d)
}

/// A white duck on the water.
fn duck() -> String {
    fill(
        "$stone",
        "",
        "M-8 -1Q-9 -5 -12 -6Q-4 -4 2 -5Q3 -11 6.5 -11Q10 -11 9.5 -8L13 -7 9 -6Q9 0 2 1.5H-4Q-7 1 -8 -1z",
    ) + &line("$rip", 0.9, r#"opacity=".7""#, "M-16 3h30")
}

// ---------------------------------------------------------------- the scene

/// The hills and the line of trees at the edge of the fields.
fn distance() -> String {
    let ridge = |seed, rough, len, sharp, h: fn(f64) -> f64| {
        let ridge = Ridge {
            x: (X0, X1),
            base: H + 6.0,
            seed,
            rough,
            len,
            sharp,
            h,
        };
        area(&ridge.points(), H + 8.0)
    };
    let far = ridge(81, 0.42, 130.0, true, |x| {
        50.0 + 120.0 * bump(x, -330.0, 220.0)
            + 120.0 * bump(x, 1760.0, 240.0)
            + 40.0 * bump(x, 540.0, 300.0)
            + 30.0 * bump(x, 1100.0, 200.0)
    });
    let middle = ridge(83, 0.4, 90.0, false, |x| {
        26.0 + 66.0 * bump(x, -260.0, 160.0)
            + 60.0 * bump(x, 1640.0, 190.0)
            + 22.0 * bump(x, 820.0, 240.0)
    });
    let mut r = Rnd::new(6);
    let (mut trees, mut x) = (String::new(), X0);
    while x < X1 {
        let y = H + 2.0 - r.of(4.0);
        trees += &disc(x, y, 7.0 + r.of(6.0));
        x += 13.0 + r.of(10.0);
    }
    fill("url(#@g0)", "", &far)
        + &mist(-100.0, 316.0, 460.0, 26.0, 0.8)
        + &mist(1380.0, 318.0, 460.0, 26.0, 0.8)
        + &fill("url(#@g1)", "", &middle)
        + &mist(650.0, 330.0, 820.0, 14.0, 1.0)
        + &fill("$l3", "", &(trees + "M-360 336h2160v8h-2160z"))
        + &hut(-60.0, 346.0, 0.42, 1.0)
        + &hut(150.0, 345.0, 0.36, -1.0)
        + &hut(1270.0, 346.0, 0.42, 1.0)
        + &hut(1375.0, 345.0, 0.34, 1.0)
}

/// The lawn with the house, its garden, the pond and the yard.
fn homestead() -> String {
    let mut r = Rnd::new(21);
    let leaves: String = (0..8)
        .map(|_| {
            let (x, y) = (925.0 + r.of(62.0), Y + 19.0 + r.of(13.0));
            let w = 5.0 + r.of(4.0);
            let h = w * 0.34;
            d!(
                "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0z",
                x - w,
                y,
                w,
                h,
                2.0 * w,
                w,
                h,
                -2.0 * w
            )
        })
        .collect();
    let mut flowers = |colour, from: f64| {
        let d: String = (0..16)
            .map(|_| dot(from + r.of(144.0), Y + r.of(9.0)))
            .collect();
        line(colour, 2.1, "", &d)
    };
    let bed = flowers("$lotus", 548.0) + &flowers("$fl2", 748.0);
    let chicks: String = [
        (1012.0, 414.0),
        (1021.0, 418.0),
        (1048.0, 418.0),
        (1002.0, 411.0),
    ]
    .iter()
    .map(|&(x, y)| at(x, y, 0.7, &chick()))
    .collect();
    fill("url(#@lw)", "", "M290 384C360 358 1080 358 1150 384C1200 402 1130 424 1080 424H360C300 424 250 402 290 384z")
        + &line("$hi", 1.0, r#"opacity=".35""#, "M290 384C360 358 1080 358 1150 384")
        // behind the house
        + &coconut(484.0, 376.0, 1.05, (92.0, -12.0, 3))
        + &coconut(972.0, 376.0, 1.0, (86.0, 14.0, 9))
        + &coconut(1000.0, 378.0, 0.72, (70.0, -8.0, 6))
        + &fruit_tree(1120.0, 378.0, 1.0, 33)
        + &fruit_tree(1040.0, 376.0, 0.85, 35)
        + &fruit_tree(1078.0, 380.0, 1.0, 37)
        + &fruit_tree(318.0, 378.0, 0.95, 38)
        + &fruit_tree(276.0, 380.0, 0.8, 31)
        + &fence()
        + &ellipse((720.0, 356.0), (330.0, 88.0), "url(#@lp)", "")
        + &at(714.0, Y, 1.06, &house())
        // its light on the ground, the way to the door
        + &fill("url(#@sp)", "", "M516 385H940L985 404H470z")
        + &fill("$path", "", "M708 390H732C736 402 700 406 676 424H606C660 408 706 402 708 390z")
        + &line("$dk", 1.0, r#"opacity=".5""#, "M706 399l22 1M692 408l25 2M668 417l30 2")
        + &vegetables()
        + &shrubs(&[
            (560.0, 386.0, 5.0),
            (584.0, 387.0, 6.0),
            (850.0, 387.0, 6.0),
            (876.0, 386.0, 5.0),
            (618.0, 386.0, 5.0),
            (640.0, 387.0, 6.0),
            (664.0, 386.0, 5.0),
            (690.0, 389.0, 4.5),
            (752.0, 389.0, 4.5),
            (778.0, 386.0, 5.0),
            (802.0, 387.0, 6.0),
            (826.0, 386.0, 5.0),
        ])
        + &bed
        + &pond(&leaves)
        + &lamp_post(696.0)
        + &lamp_post(742.0)
        // the drive and what stands on it
        + &fill("$path", "", "M470 395C540 390 660 390 716 395L704 407C640 410 520 410 462 407z")
        + &ellipse((549.0, 406.0), (52.0, 2.6), "$dk", r#"opacity=".6""#)
        + &ellipse((650.0, 408.0), (24.0, 2.0), "$dk", r#"opacity=".6""#)
        + &at(500.0, 406.0, 0.2, &car())
        + &at(626.0, 408.0, 0.215, &motorcycle())
        + &at(754.0, 409.0, 0.58, &dog())
        + &at(1076.0, 404.0, 0.95, &coop())
        + &at(1050.0, 409.0, 0.74, &rooster())
        + &at(1030.0, 412.0, 0.72, &hen())
        + &chicks
}

fn drawing() -> String {
    let clumps: String = [(5, 7), (8, 7)]
        .iter()
        .enumerate()
        .map(|(i, &(seed, stalks))| {
            let (stalk, leaf) = bamboo(seed, 100.0, stalks);
            format!(
                r#"<g id="@b{i}">{}{}</g>"#,
                line("$l3", 2.1, "", &stalk),
                fill("$tree", "", &leaf)
            )
        })
        .collect();
    let defs = clumps
        + &paints()
        + &upright("@pd", (H, FOOT), ("$pad", 1.0), ("$pad2", 1.0))
        + &upright("@gr", (H, FOOT), ("$soil", 1.0), ("$l4", 1.0))
        + &upright("@lw", (366.0, 424.0), ("$lawn", 1.0), ("$lawn2", 1.0))
        // over the box of each shape: a lit window, the car's glass, light
        // on the ground
        + r#"<linearGradient id="@wi" x1="0" y1="0" x2="0" y2="1"><stop stop-color="$win"/><stop offset="1" stop-color="$win2"/></linearGradient>"#
        + r#"<linearGradient id="@cg" x1="0" y1="0" x2="1" y2="1"><stop stop-color="$glass"/><stop offset=".6" stop-color="$dk"/></linearGradient>"#
        + r#"<linearGradient id="@sp" x1="0" y1="0" x2="0" y2="1"><stop stop-color="$lit" stop-opacity=".3"/><stop offset="1" stop-color="$lit" stop-opacity="0"/></linearGradient>"#;
    format!("<defs>{defs}</defs>")
        + &stars(7)
        + &format!(r#"<g opacity=".7">{}</g>"#, stars(8))
        + &ellipse((720.0, H), (820.0, 130.0), "url(#@gl)", "")
        + &distance()
        + &fill("url(#@gr)", "", "M-360 339h2160v90h-2160z")
        + &paddies()
        + &homestead()
        // the fields on both sides
        + &at(212.0, 402.0, 1.0, &haystack())
        + &at(246.0, 406.0, 0.8, &haystack())
        + &at(110.0, 396.0, 1.0, &buffalo())
        + &clump(1, 20.0, 366.0, 0.62, 1.0)
        + &clump(1, 1215.0, 366.0, 0.6, -1.0)
        + &clump(1, -318.0, 402.0, 2.0, 1.0)
        + &clump(0, -236.0, 394.0, 1.5, -1.0)
        + &clump(0, -176.0, 386.0, 1.0, 1.0)
        + &coconut(1420.0, 376.0, 1.0, (92.0, -14.0, 9))
        + &at(1672.0, 392.0, 1.0, &banyan())
        + &lamps((1400.0, 286.0), (1590.0, 292.0), 26.0, 12)
        + &light(-60.0, 340.0, 26.0)
        + &light(150.0, 340.0, 22.0)
        + &light(1270.0, 340.0, 26.0)
        + &light(1375.0, 340.0, 22.0)
        + &fill(
            "$l4",
            "",
            &(reeds(8, (-356.0, -100.0), 424.0, 34.0, 34)
                + &reeds(9, (1500.0, 1798.0), 424.0, 30.0, 34)
                + &reeds(10, (1090.0, 1180.0), 424.0, 18.0, 14)),
        )
        + &fireflies()
}

// ---------------------------------------------------------------- the sky

/// A star of a constellation: x, y, brightness.
type Star = (i32, i32, f64);

/// Four constellations everyone in Vietnam can find, in their real shapes:
/// name, width, height, stars, and the pairs a line joins.
type Constellation = (
    &'static str,
    i32,
    i32,
    &'static [Star],
    &'static [(usize, usize)],
);
const CONSTELLATIONS: [Constellation; 4] = [
    (
        "dipper",
        190,
        120,
        &[
            (8, 20, 1.8),
            (46, 10, 1.7),
            (76, 30, 1.8),
            (108, 46, 1.3),
            (116, 88, 1.6),
            (168, 98, 1.7),
            (178, 52, 2.0),
        ],
        &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 3)],
    ),
    (
        "cass",
        130,
        80,
        &[
            (6, 16, 1.7),
            (36, 58, 1.8),
            (66, 30, 2.0),
            (94, 64, 1.5),
            (124, 24, 1.4),
        ],
        &[(0, 1), (1, 2), (2, 3), (3, 4)],
    ),
    (
        "orion",
        120,
        190,
        &[
            (22, 22, 2.0),
            (86, 14, 1.5),
            (50, 0, 1.0),
            (50, 92, 1.5),
            (62, 88, 1.6),
            (74, 84, 1.4),
            (32, 166, 1.4),
            (100, 160, 2.1),
            (61, 116, 0.9),
            (60, 126, 1.0),
        ],
        &[
            (0, 2),
            (2, 1),
            (0, 3),
            (1, 5),
            (3, 4),
            (4, 5),
            (3, 6),
            (5, 7),
            (6, 7),
            (4, 8),
            (8, 9),
        ],
    ),
    (
        "scorpio",
        150,
        190,
        &[
            (118, 8, 1.4),
            (134, 28, 1.7),
            (138, 52, 1.4),
            (104, 50, 1.3),
            (90, 58, 2.3),
            (80, 72, 1.3),
            (62, 102, 1.4),
            (56, 130, 1.3),
            (58, 156, 1.2),
            (32, 170, 1.2),
            (14, 160, 1.5),
            (10, 138, 1.3),
            (20, 126, 1.8),
        ],
        &[
            (0, 1),
            (1, 2),
            (1, 3),
            (3, 4),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 8),
            (8, 9),
            (9, 10),
            (10, 11),
            (11, 12),
        ],
    ),
];

/// The constellations: always there as faint stars (the first `<svg>` of
/// each), joined by lines and bright in the second, which features/scene.js
/// fades in for a few seconds, one at a time.
fn constellations() -> String {
    CONSTELLATIONS
        .iter()
        .map(|(name, w, h, all, pairs)| {
            let some = |bright: bool| -> String {
                all.iter()
                    .filter(|s| (s.2 >= 1.6) == bright)
                    .map(|s| format!("M{} {}h0", s.0, s.1))
                    .collect()
            };
            let (bright, faint) = (some(true), some(false));
            let lines: String = pairs
                .iter()
                .map(|&(a, b)| format!("M{} {}L{} {}", all[a].0, all[a].1, all[b].0, all[b].1))
                .collect();
            let svg = |class: &str, inside: String| {
                format!(
                    r#"<svg class="{class}" viewBox="-12 -12 {} {}" stroke-linecap="round" aria-hidden="true" focusable="false">{inside}</svg>"#,
                    w + 24,
                    h + 24
                )
            };
            format!(r#"<div class="sao sao--{name}">"#)
                + &svg(
                    "sao__n",
                    line("$star", 3.4, "", &bright) + &line("$star", 2.3, "", &faint),
                )
                + &svg(
                    "sao__l",
                    line("$saol", 0.9, r#"opacity=".37""#, &lines)
                        + &line("$saol", 8.0, r#"opacity=".09""#, &bright)
                        + &line("$saol", 3.6, r#"opacity=".62""#, &bright)
                        + &line("$saol", 2.5, r#"opacity=".62""#, &faint),
                )
                + "</div>"
        })
        .collect()
}

// ---------------------------------------------------------------- output

const COMMENT: &str = "{#- Night scene of the dark theme, inlined (RQ-04), generated by `cargo xtask art` (drawn for qdash, Apache-2.0; described in tools/art/NOTES.md): the house in the countryside, then the four constellations of the side gutters. -#}";

pub fn partial() -> String {
    let scene = tidy(&scene("scene__art--night", &drawing())) + "\n" + &constellations();
    format!("{COMMENT}\n{}\n", finish(&scene, "qn-", colour))
}

const ACTORS_COMMENT: &str = "{#- Night actors (R2-PLAN § 2.1, § 2.3): fish, ripple, duck, shooting star and fireflies, each its own small <svg> box. Printed inside <template id=\"qd-actors-night\">, cloned by features/scene.js into .scene__life; placed by css/scene-night.css. Generated by `cargo xtask art`. -#}";

/// The night actors, each its own small `<svg>` box (R2-PLAN § 2.1 rule 2),
/// placed by the classes of css/scene-night.css; only the box moves. Sizes
/// and tracks in tools/art/NOTES.md.
pub fn actors() -> String {
    let act = |id: &str, view: &str, inside: &str| {
        format!(
            r#"<svg class="na na--{id}" viewBox="0 0 {view}" stroke-linecap="round" aria-hidden="true" focusable="false">{inside}</svg>"#
        )
    };
    let flies = "M6 20h0M18 8h0M30 24h0M42 12h0M54 22h0";
    let all = [
        ACTORS_COMMENT.to_owned(),
        // arched body with a forked tail, light on its back
        act(
            "fish",
            "20 12",
            &(fill(
                "$fish",
                "",
                "M4 7q5-6 11-4q3 1 4 3q-2 2-5 3q-6 2-10-2zM6 7L0 2l1.5 5L0 12z",
            ) + &line("$glint", 0.8, r#"opacity=".5""#, "M8 4q4-2 8 0")),
        ),
        // where the fish goes back in
        act(
            "ripple",
            "40 8",
            &line(
                "$glint",
                1.0,
                r#"opacity=".3""#,
                "M10 4a10 2.4 0 1 0 20 0a10 2.4 0 1 0-20 0zM2 4a18 3.4 0 1 0 36 0a18 3.4 0 1 0-36 0z",
            ),
        ),
        // paddling to the right, with its wake
        act(
            "duck",
            "34 22",
            &(at(
                14.0,
                19.0,
                1.0,
                &(fill("$duck", "", "M-9 0q-1-5 2-7l2 1q3-2 9-1q3-3 2-6q0-4 4-4q4 0 4 4q0 2-2 4q2 3 0 7q-2 2-6 2z")
                    + &line("$down", 1.0, "", "M-6-6q4-2 9-1M8-14q3 0 3 3")
                    + &fill("$bill", "", "M12-12l4 1-4 1z")),
            ) + &line("$glint", 0.9, r#"opacity=".55""#, "M1 19h6M0 21h4")),
        ),
        // head bottom left, tail up right; it moves along (-94, 30)
        act(
            "star",
            "100 34",
            &(r#"<linearGradient id="@tail" gradientUnits="userSpaceOnUse" x1="98" y1="2" x2="4" y2="32"><stop stop-color="$comet" stop-opacity="0"/><stop offset="1" stop-color="$comet" stop-opacity=".9"/></linearGradient>"#.to_owned()
                + &line("url(#@tail)", 2.2, "", "M98 2L4 32")
                + &line("$comet", 4.2, "", "M4 32h0")),
        ),
        act(
            "flies",
            "60 30",
            &(line("$firefly", 8.0, r#"opacity=".12""#, flies)
                + &line("$firefly", 2.2, r#"opacity=".8""#, flies)),
        ),
    ];
    finish(&(all.join("\n") + "\n"), "qn-", colour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_is_used() {
        let drawn = drawing() + &constellations();
        let actors = actors();
        for (name, hex) in COLOURS {
            let used = drawn.split('$').skip(1).any(|part| {
                let end = part.find(|c: char| !c.is_ascii_alphanumeric());
                &part[..end.unwrap_or(part.len())] == *name
            });
            assert!(used || actors.contains(hex), "${name} colours nothing");
        }
    }
}
