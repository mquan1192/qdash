//! Night scene of the hero: the Vietnamese countryside of the dark theme,
//! made for OLED screens (rules in docs/mockups/h1v2/art/README.md, layers
//! and page regions in tools/art/NOTES.md).
//!
//! The scene is three `<svg>` layers with the same box and viewBox (sky, far,
//! near), so a page change can move each one with a transform and nothing
//! inside an SVG is ever animated. The overview's view is the viewBox (x 0 to
//! 1440); the far and near layers go on to the right (overflow shown) with
//! the parts of the other pages: markets the river, calendar the rice fields,
//! news the open sky. The frame is x -360 to 1800 (360 units more on each
//! side of the overview's view), so a wide screen can show the scene smaller
//! than its width (owner, 20/12/2026). No moon in the sky and no moonlight on
//! the water since that change: the moon of the day is on the Today card
//! (components/today-moon.html).

use super::{Random, circ, colours, dots, f, p, rect};

/// The left edge of the wide frame.
const X0: f64 = -360.0;
// The page regions (NOTES.md): the layers were drawn for a page k that showed
// the near layer moved left by 600 k art units, the far layer by half and the
// sky by 0.15 of that; their widths keep these numbers.
const FAR_W: f64 = 2340.0;
const SKY_W: f64 = 1710.0;

/// Colour property (`--sn-…`) and fallback. All low saturation and dark; the
/// window is the brightest thing. The sky's top is `--scene-sky-top`, shared
/// with the gradient of `.scene`.
const COLOURS: [(&str, &str); 21] = [
    ("sky-mid", "#0A110F"),
    ("sky-bot", "#122019"),
    ("star", "#CFC8B3"),
    ("far-2", "#101A17"),
    ("far", "#0C1512"),
    ("field", "#0B1411"),
    ("row", "#18261F"),
    ("water", "#0E1A19"),
    ("glint", "#EDE5CF"),
    ("bank", "#24352E"),
    ("plant", "#1E2F28"),
    ("house", "#1A2823"),
    ("roof", "#24352D"),
    ("door", "#0E1613"),
    ("rim", "#3E5248"),
    ("window", "#E9B86E"),
    ("wood", "#2A3A32"),
    ("hay", "#232B22"),
    ("duck", "#1B2824"),
    ("beak", "#5A5038"),
    ("firefly", "#C9CB8C"),
];

fn paint(text: &str) -> String {
    colours(text, "sn", &COLOURS)
}

fn svg_open(layer: &str) -> String {
    format!(
        r#"<svg class="scene__art scene__art--night sn sn--{layer}" viewBox="-360 0 2160 360" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false">"#
    )
}

/// `n` points spread over the box with at least `gap` between them; denser
/// high up.
fn stars(rnd: &mut Random, n: usize, x: (f64, f64), y: (f64, f64), gap: f64) -> Vec<(f64, f64)> {
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for _ in 0..20_000 {
        if pts.len() == n {
            break;
        }
        let px = rnd.uniform(x.0, x.1);
        // more stars high in the sky: squash the distribution upwards
        let py = y.0 + (y.1 - y.0) * rnd.random().powf(1.5);
        if pts
            .iter()
            .all(|(a, b)| (px - a).powi(2) + (py - b).powi(2) >= gap * gap)
        {
            pts.push((px, py));
        }
    }
    pts
}

/// Round-capped zero-length segments, one path per brightness: every
/// `first`th star is the brightest, every second of the rest the middle one.
fn star_paths(pts: &[(f64, f64)], first: usize) -> String {
    let mut groups = [Vec::new(), Vec::new(), Vec::new()];
    for (i, at) in pts.iter().enumerate() {
        let k = if i.is_multiple_of(first) {
            0
        } else if i.is_multiple_of(2) {
            1
        } else {
            2
        };
        groups[k].push(*at);
    }
    groups
        .iter()
        .zip([("2.4", ".85"), ("1.8", ".55"), ("1.3", ".36")])
        .map(|(g, (w, op))| {
            format!(
                r#"<path stroke-width="{w}" opacity="{op}" d="{}"/>"#,
                dots(g)
            )
        })
        .collect()
}

// ------------------------------------------------------------- sky layer
fn sky_layer() -> Vec<String> {
    // about seventy stars over the width the sky layer can show, three
    // brightness steps, none below the hills; a dozen more on the wide
    // frame's left side (their own seed, so the others keep their places)
    let mut pts = stars(
        &mut Random::new(2026),
        72,
        (6.0, SKY_W - 6.0),
        (8.0, 232.0),
        46.0,
    );
    pts.extend(stars(
        &mut Random::new(2160),
        12,
        (X0 + 6.0, -6.0),
        (8.0, 232.0),
        46.0,
    ));
    vec![
        svg_open("sky"),
        "<defs>".to_owned(),
        r##"<linearGradient id="qdn-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--scene-sky-top, #070A09)"/><stop offset=".62" stop-color="$sky-mid"/><stop offset="1" stop-color="$sky-bot"/></linearGradient>"##.to_owned(),
        "</defs>".to_owned(),
        format!(r##"<rect x="-360" width="{}" height="360" fill="url(#qdn-sky)"/>"##, SKY_W - X0),
        format!(
            r#"<g fill="none" stroke="$star" stroke-linecap="round">{}</g>"#,
            star_paths(&pts, 6)
        ),
        "</svg>".to_owned(),
    ]
}

// ---------------------------------------------------------------- shapes

/// A lũy tre clump, base at (0, 0): stalks fan out like a fountain, the tips
/// droop, leaves hang along the upper stalks. Drawn once, placed with
/// `<use>`; whole numbers only.
fn bamboo_symbol() -> String {
    let whole = |v: f64| format!("{}", v.round_ties_even() as i64);
    let mut r = Random::new(7);
    let (mut stalks, mut leaves) = (String::new(), String::new());
    for i in 0..10 {
        let u = (f64::from(i) - 4.5) / 4.5;
        let bx = u * 7.0 + r.uniform(-1.5, 1.5);
        let th = 112.0 * (1.0 - 0.28 * u.abs()) + r.uniform(-8.0, 8.0);
        let tx = bx + u * 2.6 * 9.0 + r.uniform(-4.0, 4.0);
        let ty = -th;
        let (c1x, c1y) = (bx + u * 2.6 * 1.5, -th * 0.7);
        let d = if u >= 0.0 { 1 } else { -1 };
        stalks += &format!(
            "M{} 0Q{} {} {} {}q{} -4 {} 4",
            whole(bx),
            whole(c1x),
            whole(c1y),
            whole(tx),
            whole(ty),
            d * 8,
            d * 14
        );
        for k in 0..6 {
            let t = 0.44 + f64::from(k) * 0.095;
            let lx = 2.0 * (1.0 - t) * t * c1x + t * t * tx + (1.0 - t).powi(2) * bx;
            let ly = 2.0 * (1.0 - t) * t * c1y + t * t * ty;
            let side = if k % 2 == 1 { 1.0 } else { -1.0 };
            let l = 11.0 + r.uniform(0.0, 6.0);
            let (ex, ey) = (side * l, l * 0.45);
            leaves += &format!(
                "M{} {}q{} {} {} {}q{} {} {} {}z",
                whole(lx),
                whole(ly),
                whole(ex * 0.5),
                whole(ey * 0.1 - 3.0),
                whole(ex),
                whole(ey),
                whole(-ex * 0.6),
                whole(-ey * 0.2),
                whole(-ex),
                whole(-ey)
            );
        }
    }
    format!(
        r#"<symbol id="qdn-bamboo" overflow="visible"><path fill="none" stroke-width="2" stroke-linecap="round" d="{stalks}"/><path stroke="none" d="{leaves}"/></symbol>"#
    )
}

/// A coconut palm, base at (0, 0), 96 tall, leaning right.
fn palm_symbol() -> String {
    let fronds: String = [
        (-34, 12, -16, -12),
        (-26, 24, -18, 2),
        (34, 14, 16, -12),
        (28, 26, 20, 2),
        (-4, -20, -10, -16),
        (14, -16, 12, -18),
    ]
    .iter()
    .map(|(dx, dy, cx, cy)| format!("M7.5 -96q{cx} {cy} {dx} {dy}"))
    .collect();
    format!(
        r#"<symbol id="qdn-palm" overflow="visible"><path stroke="none" d="M0 0Q12-48 6-96h3Q16-48 5 0z"/><path fill="none" stroke-width="4.5" stroke-linecap="round" d="{fronds}"/></symbol>"#
    )
}

/// A duck resting on the water, facing right, waterline at y 0.
const DUCK: &str = "M-9 0q-1-5 2-7l2 1q3-2 9-1q3-3 2-6q0-4 4-4q4 0 4 4q0 2-2 4q2 3 0 7q-2 2-6 2z";

fn duck_symbol() -> String {
    format!(
        r#"<symbol id="qdn-duck" overflow="visible"><path fill="$duck" d="{DUCK}"/><path fill="none" stroke="$rim" stroke-width="1" stroke-linecap="round" d="M-6 -6q4-2 9-1M8 -14q3 0 3 3"/><path fill="$beak" d="M12 -12l4 1-4 1z"/></symbol>"#
    )
}

/// Symbol `id` at (x, y), `s` times its size; a negative `s` mirrors it.
fn place(id: &str, x: f64, y: f64, s: f64) -> String {
    let scale = if s == 1.0 {
        String::new()
    } else {
        p(" scale(~ ~)", &[s, s.abs()])
    };
    format!(
        r##"<use href="#qdn-{id}" transform="translate({} {}){scale}"/>"##,
        f(x),
        f(y)
    )
}

fn row_of(id: &str, items: &[(f64, f64, f64)]) -> String {
    items.iter().map(|&(x, y, s)| place(id, x, y, s)).collect()
}

// ------------------------------------------------------------- far layer

/// Foot of the tree line: level, then lower towards the open sky.
fn base(x: f64) -> f64 {
    if x < 1400.0 {
        276.0
    } else if x > 1860.0 {
        300.0
    } else {
        276.0 + 24.0 * (x - 1400.0) / 460.0
    }
}

fn far_layer() -> Vec<String> {
    // the news page's sky: a faint band of the Milky Way and more stars, far
    // right in this layer (the overview never shows it)
    let mut band = Vec::new();
    let mut br = Random::new(5);
    while band.len() < 26 {
        let t = br.random();
        let x = 1470.0 + 700.0 * t + br.uniform(-26.0, 26.0);
        let y = 262.0 - 282.0 * t + br.uniform(-22.0, 22.0);
        if (6.0..=250.0).contains(&y) {
            band.push((x, y));
        }
    }
    let mut rnd = Random::new(1408);
    let pts = stars(&mut rnd, 34, (1450.0, FAR_W - 6.0), (8.0, 250.0), 44.0);

    let hills = "M-360 360V256C-250 244-120 264 0 262C140 236 260 250 380 244S620 230 760 246S1010 238 1150 250S1340 236 1440 250S1700 284 1860 292S2200 290 2340 294V360z";
    // the tree line; the wide frame's left side has its own seed
    let mut line = "M-360 360V276".to_owned();
    let mut side = Random::new(2161);
    let mut x = X0;
    while x < 0.0 {
        let (w, h) = (side.int(16, 34), side.int(4, 14));
        line += &format!("q{} {} {w} 0", f(w / 2.0), f(-h));
        x += w;
    }
    line += "H0";
    let mut x = 0.0;
    while x < FAR_W {
        let w = rnd.int(16, 34);
        let h = rnd.int(4, 14) * if x < 1400.0 { 1.0 } else { 0.55 };
        let fall = base(x + w) - base(x);
        line += &p("q~ ~ ~ ~", &[w / 2.0, -h + fall / 2.0, w, fall]);
        x += w;
    }
    line += "V360z";
    let palms: String = [
        (-250.0, 0.42),
        (-226.0, 0.34),
        (150.0, 0.46),
        (176.0, 0.38),
        (440.0, 0.42),
        (1010.0, 0.48),
        (1034.0, 0.4),
        (1290.0, 0.44),
        (1980.0, 0.34),
        (2230.0, 0.3),
    ]
    .into_iter()
    .map(|(x, s)| place("palm", x, base(x) - 2.0, s))
    .collect();
    vec![
        svg_open("far"),
        r#"<radialGradient id="qdn-mw"><stop offset="0" stop-color="$star" stop-opacity=".075"/><stop offset=".55" stop-color="$star" stop-opacity=".03"/><stop offset="1" stop-color="$star" stop-opacity="0"/></radialGradient>"#.to_owned(),
        r##"<g fill="url(#qdn-mw)"><ellipse cx="1830" cy="118" rx="420" ry="58" transform="rotate(-22 1830 118)"/><ellipse cx="1900" cy="96" rx="200" ry="30" transform="rotate(-24 1900 96)"/></g>"##.to_owned(),
        r#"<g fill="none" stroke="$star" stroke-linecap="round">"#.to_owned(),
        star_paths(&pts, 5),
        format!(r#"<path stroke-width="1.1" opacity=".42" d="{}"/></g>"#, dots(&band)),
        format!(r#"<path fill="$far-2" d="{hills}"/>"#),
        format!(r#"<path fill="$far" d="{line}"/>"#),
        format!(r#"<g fill="$far" stroke="$far">{palms}</g>"#),
        "</svg>".to_owned(),
    ]
}

// ------------------------------------------------------------ near layer

/// A stroked path with round caps.
fn stroke(colour: &str, width: &str, more: &str, d: &str) -> String {
    format!(
        r#"<path fill="none" stroke="${colour}" stroke-width="{width}" stroke-linecap="round"{more} d="{d}"/>"#
    )
}

fn fill(colour: &str, d: &str) -> String {
    format!(r#"<path fill="${colour}" d="{d}"/>"#)
}

/// The ground, the rice rows, the dikes and the young rice of every page.
fn fields(o: &mut Vec<String>) {
    // level fields, lower under the news page's open sky
    o.push(fill("field", "M-360 360V290C-240 288-120 292 0 292C300 284 600 288 760 290S1200 284 1440 290S2000 286 2240 292C2330 296 2400 316 2520 318S2900 316 3240 318V360z"));
    // rice rows in gentle perspective (overview to calendar; `{:?}` keeps the
    // ".0" of a whole number), then the low field of the news page
    let mut rows = String::new();
    for (i, y) in [300.0, 309.0, 319.0, 330.0, 342.0, 355.0]
        .into_iter()
        .enumerate()
    {
        let a = 2.0 + i as f64;
        let (down, up): (f64, f64) = (y + a / 2.0, y - a / 2.0);
        rows += &format!(
            "M-360 {y}C-240 {down:?}-120 {up:?} 0 {y}C360 {} 720 {} 1080 {up:?}S1800 {down:?} {} {y}",
            y - a,
            y + a,
            2160 + 20 * i
        );
    }
    for (i, y) in [326, 336, 348].into_iter().enumerate() {
        rows += &format!(
            "M{} {}C2500 {y} 2800 {} 3240 {y}",
            2330 - 40 * i,
            y + 4 - 2 * i,
            y + 2
        );
    }
    o.push(format!(
        r#"<path fill="none" stroke="$row" stroke-width="1.4" d="{rows}"/>"#
    ));
    // dikes: the overview's, the paddy grid of the calendar page that runs
    // towards a point on the horizon, the news page's
    let (vx, vy) = (1920.0, 262.0);
    let grid: String = [1560.0, 1700.0, 1840.0, 1990.0, 2140.0, 2280.0]
        .into_iter()
        .map(|bx: f64| {
            p(
                "M~ ~L~ 360",
                &[vx + (bx - vx) * 0.2, vy + (360.0 - vy) * 0.2, bx],
            )
        })
        .collect();
    o.push(stroke("row", "3", "", &format!("M330 292L250 360M1080 292C1060 318 1050 340 1040 360{grid}M1500 302C1700 298 2100 298 2330 304M1470 318C1700 313 2100 313 2380 322M1430 338C1700 332 2100 332 2420 340M2600 320L2560 360")));
    // young rice in the calendar page's paddies: dashed rows read as tufts
    let tufts: String = [
        (1600, 2200, 307),
        (1560, 2230, 324),
        (1520, 2260, 345),
        (1500, 2280, 353),
    ]
    .iter()
    .map(|(a, b, y)| {
        format!(
            "M{a} {y}C{} {} {} {} {b} {y}",
            a + 200,
            y - 1,
            b - 200,
            y - 1
        )
    })
    .collect();
    o.push(format!(r#"<path fill="none" stroke="$plant" stroke-width="2.6" stroke-dasharray="1.6 5" stroke-linecap="round" d="{tufts}"/>"#));
}

/// The overview: lũy tre, haystack, house with the warm window, palm, pond,
/// bamboo bridge, ducks.
fn village(o: &mut Vec<String>) {
    let bamboo = row_of(
        "bamboo",
        &[
            (-290.0, 294.0, 0.86),
            (-150.0, 296.0, -0.7),
            (104.0, 296.0, 1.1),
            (214.0, 298.0, -0.78),
            (470.0, 294.0, 0.98),
            (530.0, 297.0, -0.7),
            (1072.0, 292.0, 0.82),
            (1210.0, 290.0, -0.6),
            (1640.0, 292.0, 0.7),
            (2390.0, 300.0, -0.62),
        ],
    );
    o.push(format!(r#"<g fill="$plant" stroke="$plant">{bamboo}</g>"#));
    // haystack (đống rơm) with its pole
    o.push(fill(
        "hay",
        "M548 300Q547 279 563 273Q579 279 578 300zM562 274v-9h2v9z",
    ));
    o.push(stroke(
        "rim",
        "1.2",
        r#" opacity=".7""#,
        "M567 276Q575 282 576 294",
    ));
    // house: three bays, tiled roof with lifted ridge ends, door, the window
    o.push(fill("house", &rect(594.0, 272.0, 104.0, 27.0)));
    o.push(fill("roof", "M582 276L606 248H686L710 276z"));
    o.push(r#"<path fill="none" stroke="$rim" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M601 245q4 2 5 3H686q1-1 5-3M686 248L710 276"/>"#.to_owned());
    o.push(fill(
        "door",
        &format!(
            "{}{}M634 276h2v23h-2z",
            rect(608.0, 281.0, 15.0, 18.0),
            rect(588.0, 299.0, 116.0, 3.0)
        ),
    ));
    o.push(r##"<g><circle cx="668.0" cy="286.0" r="44" fill="url(#qdn-win)"/><rect x="656" y="279" width="24" height="14" rx="1.5" fill="$window"/><path stroke="$house" stroke-width="1.6" d="M662.0 279v14M668.0 279v14M674.0 279v14"/></g>"##.to_owned());
    // coconut palm leaning over the pond, a second one by the river
    let palms = row_of(
        "palm",
        &[
            (716.0, 300.0, 1.0),
            (1292.0, 291.0, -0.78),
            (2706.0, 318.0, 0.7),
        ],
    );
    o.push(format!(r#"<g fill="$plant" stroke="$plant">{palms}</g>"#));
    // the pond and its far edge
    o.push(fill("water", "M742 300C790 292 900 293 1004 300C1022 312 1006 334 962 339C880 345 792 343 752 335C726 327 728 307 742 300z"));
    o.push(r#"<path fill="none" stroke="$bank" stroke-width="1.4" d="M744 300C790 292 900 293 1003 300"/>"#.to_owned());
    // bamboo bridge (cầu tre) across the pond: posts, crossed legs, handrail,
    // deck
    let legs: String = [759, 788, 813]
        .iter()
        .map(|x| format!("M{} 334L{} 314M{} 334L{} 314", x - 6, x + 6, x + 6, x - 6))
        .collect();
    o.push(stroke(
        "wood",
        "1.3",
        "",
        &format!("M744 306V332M774 301V328M802 300V328M824 303V330{legs}M740 307Q782 298 826 303"),
    ));
    o.push(stroke("wood", "2.6", "", "M736 320Q782 311 830 316"));
    o.push(stroke(
        "rim",
        ".9",
        r#" opacity=".8""#,
        "M782 311Q806 310.5 830 315.5",
    ));
    o.push(row_of("duck", &[(930.0, 322.0, 1.0), (958.0, 328.0, -0.9)]));
}

/// Markets: the river from the horizon to the foot, a sampan at the left
/// bank, water coconut on the right bank.
fn river(o: &mut Vec<String>) {
    let left = "M1346 291C1318 298 1318 308 1300 318S1200 342 1150 360";
    o.push(fill(
        "water",
        &format!("{left}H1592C1520 344 1428 326 1412 318S1364 300 1376 291z"),
    ));
    o.push(format!(r#"<path fill="none" stroke="$bank" stroke-width="1.4" d="{left}M1376 291C1364 300 1396 310 1412 318S1520 344 1592 360"/>"#));
    o.push(
        fill("house", "M1196 335q5 8 18 9h40q12-1 18-9z")
            + &fill("roof", "M1212 335q1-11 18-12q17 1 18 12z"),
    );
    o.push(stroke("rim", "1.1", "", "M1196 335h76M1232 323q12 2 16 12"));
    o.push(stroke(
        "wood",
        "1.6",
        "",
        "M1186 336v-14M1186 324q6 4 10 11M1266 336l20-34",
    ));
    let mut fronds = String::new();
    for (at, s) in [("M1508 342", 1.0), ("M1556 348", 0.85), ("M1222 312", 0.7)] {
        for (dx, dy, cx, cy) in [
            (-24.0, -8.0, -12.0, -14.0),
            (-10.0, -26.0, -4.0, -18.0),
            (4.0, -28.0, 2.0, -20.0),
            (18.0, -20.0, 10.0, -18.0),
            (26.0, -6.0, 16.0, -12.0),
        ] {
            fronds += at;
            fronds += &p("q~ ~ ~ ~", &[cx * s, cy * s, dx * s, dy * s]);
        }
    }
    o.push(stroke("plant", "2.2", "", &fronds));
}

/// Calendar: a field hut on stilts, a scarecrow with a nón lá. News: a lone
/// banyan (cây đa) on the low field, the rest is sky.
fn hut_and_banyan(o: &mut Vec<String>) {
    o.push(stroke(
        "wood",
        "1.6",
        "",
        "M2062 300v-14M2086 300v-14M2070 302v-14M2078 302v-14M2058 286h32",
    ));
    o.push(fill("roof", "M2052 286L2074 266L2096 286z"));
    o.push(stroke("rim", "1.2", "", "M2074 266L2096 286"));
    o.push(r#"<g transform="translate(1772 322) scale(1.35) translate(-1772 -322)">"#.to_owned());
    o.push(stroke("wood", "1.8", "", "M1772 322v-30M1760 300h24"));
    o.push(fill("house", "M1766 298h12l2 12h-16z") + &fill("hay", "M1761 292L1772 283L1783 292z"));
    o.push(stroke("rim", "1", "", "M1772 283L1783 292") + "</g>");

    let (bx, bb) = (2860.0, 318.0);
    let crown: String = [
        (-30.0, 52.0, 20.0),
        (-8.0, 66.0, 24.0),
        (20.0, 60.0, 22.0),
        (40.0, 46.0, 16.0),
        (-46.0, 40.0, 14.0),
        (4.0, 44.0, 22.0),
    ]
    .into_iter()
    .map(|(dx, up, r)| circ(bx + dx, bb - up, r))
    .collect();
    o.push(fill(
        "plant",
        &format!("{crown}M2852 318q4-16 2-34h12q-2 18 4 34z"),
    ));
    o.push(r#"<path fill="none" stroke="$plant" stroke-width="1.2" d="M2830 282v20M2840 284v26M2884 284v24M2894 286v18"/>"#.to_owned());
    o.push(stroke(
        "rim",
        "1.2",
        r#" opacity=".6""#,
        "M2842 230q14-6 26 0M2886 238q12 2 16 12",
    ));
}

fn near_layer() -> Vec<String> {
    let glow = r#"<radialGradient id="qdn-win"><stop offset="0" stop-color="$window" stop-opacity=".3"/><stop offset="1" stop-color="$window" stop-opacity="0"/></radialGradient>"#;
    let mut o = vec![
        svg_open("near"),
        format!(
            "<defs>{glow}{}{}{}</defs>",
            bamboo_symbol(),
            palm_symbol(),
            duck_symbol()
        ),
    ];
    fields(&mut o);
    village(&mut o);
    river(&mut o);
    hut_and_banyan(&mut o);
    // fireflies by the bamboo, the pond, the river and the banyan
    let flies = dots(&[
        (-260.0, 246.0),
        (-178.0, 268.0),
        (452.0, 250.0),
        (508.0, 232.0),
        (526.0, 276.0),
        (420.0, 262.0),
        (152.0, 236.0),
        (218.0, 262.0),
        (1060.0, 256.0),
        (1110.0, 272.0),
        (1196.0, 300.0),
        (1530.0, 318.0),
        (1660.0, 262.0),
        (2110.0, 284.0),
        (2830.0, 290.0),
        (2900.0, 300.0),
        (2780.0, 270.0),
    ]);
    o.push(fireflies(&flies, ".1", ".75"));
    o.push("</svg>".to_owned());
    o
}

/// Each firefly twice: a faint halo and its light.
fn fireflies(d: &str, halo: &str, light: &str) -> String {
    format!(
        r#"<g fill="none" stroke="$firefly" stroke-linecap="round"><path stroke-width="8" opacity="{halo}" d="{d}"/><path stroke-width="2.2" opacity="{light}" d="{d}"/></g>"#
    )
}

// ---------------------------------------------------------------- output

const COMMENT: &str = "{#- Night scene, inlined (RQ-04): the countryside of the dark theme, drawn for qdash, Apache-2.0 (docs/mockups/h1v2/art/README.md). Generated by `cargo xtask art`: edit xtask/src/art/night.rs, never this file. Three layers (sky, far, near) with the same box; the far and near layers go on to the right with the other pages' parts (tools/art/NOTES.md, night). Colours are --sn-* properties with fallbacks. No moon since the owner's change of 20/12/2026: the moon of the day is on the Today card. -#}";

pub fn partial() -> String {
    let layers = [sky_layer(), far_layer(), near_layer()].concat();
    paint(&format!("{COMMENT}\n{}\n", layers.join("\n")))
}

/// The overview's view as one drawing, layer ids kept.
pub fn standalone() -> String {
    let body: String = [
        ("sky", sky_layer()),
        ("far", far_layer()),
        ("near", near_layer()),
    ]
    .iter()
    .map(|(id, layer)| {
        let inner = layer.get(1..layer.len() - 1).unwrap_or_default().join("\n");
        format!("<g id=\"{id}\">\n{inner}\n</g>\n")
    })
    .collect();
    paint(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-360 0 2160 360\" preserveAspectRatio=\"xMidYMax slice\" aria-hidden=\"true\" focusable=\"false\">\n{body}</svg>\n"
    ))
}

const ACTORS_COMMENT: &str = "{#- Night actors (R2-PLAN § 2.1, § 2.3): fish, ripple, duck, shooting star and fireflies, each its own small <svg> box. Printed inside <template id=\"qd-actors-night\">, cloned by features/scene.js into .scene__life; placed by css/scene-night.css. Generated by `cargo xtask art`. -#}";

/// The night actors, each its own small `<svg>` box (R2-PLAN § 2.1 rule 2),
/// placed by the classes of css/scene-night.css; only the box moves. Sizes
/// and tracks in tools/art/NOTES.md.
pub fn actors() -> String {
    let act = |id: &str, view: &str, inside: &str| {
        format!(
            r#"<svg class="na na--{id}" viewBox="0 0 {view}" aria-hidden="true" focusable="false">{inside}</svg>"#
        )
    };
    let flies = dots(&[
        (6.0, 20.0),
        (18.0, 8.0),
        (30.0, 24.0),
        (42.0, 12.0),
        (54.0, 22.0),
    ]);
    let all = [
        ACTORS_COMMENT.to_owned(),
        // arched body with a forked tail, a moonlit back
        act(
            "fish",
            "20 12",
            r#"<path fill="$rim" d="M4 7q5-6 11-4q3 1 4 3q-2 2-5 3q-6 2-10-2zM6 7L0 2l1.5 5L0 12z"/><path fill="none" stroke="$glint" stroke-width=".8" stroke-linecap="round" opacity=".5" d="M8 4q4-2 8 0"/>"#,
        ),
        // where the fish goes back in
        act(
            "ripple",
            "40 8",
            r#"<path fill="none" stroke="$glint" stroke-width="1" opacity=".3" d="M10 4a10 2.4 0 1 0 20 0a10 2.4 0 1 0-20 0zM2 4a18 3.4 0 1 0 36 0a18 3.4 0 1 0-36 0z"/>"#,
        ),
        // paddling to the right, with its wake
        act(
            "duck",
            "34 22",
            &format!(
                r#"<g transform="translate(14 19)"><path fill="$duck" d="{DUCK}"/><path fill="none" stroke="$rim" stroke-width="1" stroke-linecap="round" d="M-6-6q4-2 9-1M8-14q3 0 3 3"/><path fill="$beak" d="M12-12l4 1-4 1z"/></g><path fill="none" stroke="$glint" stroke-width=".9" stroke-linecap="round" opacity=".25" d="M1 19h6M0 21h4"/>"#
            ),
        ),
        // head bottom left, tail up right; it moves along (-94, 30)
        act(
            "star",
            "100 34",
            r##"<linearGradient id="qdn-a-star" gradientUnits="userSpaceOnUse" x1="98" y1="2" x2="4" y2="32"><stop offset="0" stop-color="$star" stop-opacity="0"/><stop offset="1" stop-color="$star" stop-opacity=".9"/></linearGradient><path fill="none" stroke="url(#qdn-a-star)" stroke-width="1.6" stroke-linecap="round" d="M98 2L4 32"/><path fill="none" stroke="$star" stroke-width="3" stroke-linecap="round" d="M4 32h0"/>"##,
        ),
        act("flies", "60 30", &fireflies(&flies, ".12", ".8")),
    ];
    paint(&(all.join("\n") + "\n"))
}
