//! Day scene of the light theme: a calm mint city on a river, with sparse
//! landmarks from around the world (each described in words in
//! tools/art/NOTES.md and drawn from that note).
//!
//! The partial is two `<svg>` boxes with the same art frame (viewBox
//! -360 0 2160 360, bottom-anchored, middle kept): the sky (gradient, clouds;
//! no sun since the owner's change of 20/12/2026) and the city on its river
//! (`.scene__city`), the one still backdrop of every page (owner 19/12/2026).
//! The landmarks are per request: the server prints the ones `[scene]
//! landmarks` lists, each in a `<g transform="translate(x 330)">` it places
//! (crates/qdash/src/views/sky.rs, `place`); their widths here and there must
//! agree (a test there reads the `lm:` comments of the partial).

use super::{Random, circ, colours, p, rect};

/// The far bank: every landmark stands on this line.
const BANK: f64 = 330.0;

/// Colour property (`--scene-…`) and fallback. Slot tints: css/scene-day.css.
const COLOURS: [(&str, &str); 15] = [
    ("sky-top", "#C3E5D6"),
    ("sky-mid", "#DDF1E8"),
    ("sky-bot", "#EEF6F2"),
    ("cloud", "#F7FCF9"),
    ("far-2", "#D3EBE0"),
    ("far", "#BBDDCE"),
    ("mark", "#97C7B3"),
    ("hi", "#E4F3EC"),
    ("near", "#8DC4AF"),
    ("tree", "#7DB8A2"),
    ("river", "#D5ECE3"),
    ("ripple", "#F1F8F5"),
    ("canvas", "#EEF6F2"),
    ("boat", "#7FB49F"),
    ("hat", "#F1E2BC"),
];

fn paint(text: &str) -> String {
    colours(text, "scene", &COLOURS)
}

fn poly(pts: &[(f64, f64)]) -> String {
    let mut out = String::new();
    for (i, &(x, y)) in pts.iter().enumerate() {
        out.push_str(match i {
            0 => "M",
            1 => "L",
            _ => " ",
        });
        out.push_str(&p("~ ~", &[x, y]));
    }
    out + "z"
}

/// Flat-bottomed soft cloud: base pill and three bumps, one compound shape.
fn cloud(x: f64, y: f64, w: f64, s: f64) -> String {
    let h = 12.0 * s;
    p(
        "M~ ~h~a~ ~ 0 0 0 0 ~h~a~ ~ 0 0 0 0 ~z",
        &[
            x + h,
            y,
            w - 2.0 * h,
            h,
            h,
            -2.0 * h,
            -(w - 2.0 * h),
            h,
            h,
            2.0 * h,
        ],
    ) + &circ(x + w * 0.36, y - h * 1.7, h * 1.2)
        + &circ(x + w * 0.6, y - h * 2.0, h * 1.5)
        + &circ(x + w * 0.8, y - h * 1.4, h * 0.9)
}

// ------------------------------------------------------------- landmarks

/// Local coordinates: x centred on 0, the bank at y = 0, up is negative.
/// `line` is drawn in the landmark colour, `thin` is .8 units wide.
#[derive(Default)]
struct Drawing {
    body: String,
    hi: String,
    line: String,
    thin: String,
}

fn quad(t: f64, a: f64, c: f64, b: f64) -> f64 {
    (1.0 - t).powi(2) * a + 2.0 * t * (1.0 - t) * c + t * t * b
}

fn golden_gate() -> Drawing {
    let deck = -14.0;
    let mut body = rect(-115.0, deck, 230.0, 3.5);
    for t in [-62.0, 62.0] {
        body += &rect(t - 7.0, -128.0, 4.0, 128.0 + deck);
        body += &rect(t + 3.0, -128.0, 4.0, 128.0 + deck);
        for (y, h) in [(-128.0, 5.0), (-100.0, 3.0), (-72.0, 3.0), (-44.0, 3.0)] {
            body += &rect(t - 7.0, y, 14.0, h);
        }
        body += &rect(t - 8.0, deck, 16.0, -deck);
    }
    // main cable: quadratic through both tower tops, sagging to just above
    // the deck
    let line = "M-62 -124Q0 88 62 -124M-62 -124Q-92 -46 -115 -16M62 -124Q92 -46 115 -16".to_owned();
    let mut thin = String::new();
    for x in (-50..=50).step_by(10).filter(|x| *x != 0).map(f64::from) {
        let y = quad((x + 62.0) / 124.0, -124.0, 88.0, -124.0);
        thin += &p("M~ ~V~", &[x, y, deck]);
    }
    for s in [-1.0, 1.0] {
        for x in [78.0, 94.0] {
            let y = quad((x - 62.0) / 53.0, -124.0, -46.0, deck - 2.0);
            thin += &p("M~ ~V~", &[s * x, y, deck]);
        }
    }
    Drawing {
        body,
        line,
        thin,
        ..Drawing::default()
    }
}

fn big_ben() -> Drawing {
    Drawing {
        body: [
            rect(-12.0, -100.0, 24.0, 100.0),
            rect(-15.0, -130.0, 30.0, 30.0),
            rect(-12.0, -146.0, 24.0, 16.0),
            poly(&[(-15.0, -130.0), (-15.0, -138.0), (-12.0, -130.0)]),
            poly(&[(15.0, -130.0), (15.0, -138.0), (12.0, -130.0)]),
            poly(&[
                (-13.0, -146.0),
                (-3.0, -168.0),
                (0.0, -184.0),
                (3.0, -168.0),
                (13.0, -146.0),
            ]),
        ]
        .concat(),
        hi: [
            circ(0.0, -115.0, 8.5),
            rect(-6.0, -142.0, 3.0, 10.0),
            rect(3.0, -142.0, 3.0, 10.0),
            rect(-6.0, -94.0, 1.4, 86.0),
            rect(4.6, -94.0, 1.4, 86.0),
        ]
        .concat(),
        ..Drawing::default()
    }
}

fn eiffel() -> Drawing {
    Drawing {
        body: [
            // feet and the great arch between them
            "M-48 0Q-38 -24 -30 -50H30Q38 -24 48 0H32Q26 -30 0 -33Q-26 -30 -32 0z".to_owned(),
            rect(-34.0, -56.0, 68.0, 6.0),
            "M-27 -50Q-20 -78 -14 -100H14Q20 -78 27 -50z".to_owned(),
            rect(-17.0, -104.0, 34.0, 4.0),
            "M-11 -100Q-6 -142 -2.5 -172H2.5Q6 -142 11 -100z".to_owned(),
            rect(-3.5, -178.0, 7.0, 6.0),
            rect(-0.8, -192.0, 1.6, 14.0),
        ]
        .concat(),
        hi: rect(-24.0, -82.0, 48.0, 1.4) + &rect(-8.0, -134.0, 16.0, 1.4),
        ..Drawing::default()
    }
}

fn landmark_81() -> Drawing {
    let cols = [
        (-25.0, 122.0),
        (-15.0, 160.0),
        (-5.0, 198.0),
        (5.0, 174.0),
        (15.0, 140.0),
    ];
    let mut body = rect(-30.0, -16.0, 60.0, 16.0);
    for (x, h) in cols {
        body += &poly(&[
            (x, -16.0),
            (x, -h + 6.0),
            (x + 2.0, -h),
            (x + 8.0, -h),
            (x + 10.0, -h + 6.0),
            (x + 10.0, -16.0),
        ]);
    }
    body += &poly(&[(-4.0, -198.0), (0.0, -206.0), (4.0, -198.0)]);
    body += &rect(-0.8, -220.0, 1.6, 16.0);
    let mut hi = String::new();
    // a line of light between two columns, as high as the lower one
    for pair in cols.windows(2) {
        let [(_, a), (x, b)] = pair else { continue };
        let top = a.min(*b);
        hi += &rect(x - 0.6, -top + 10.0, 1.2, top - 30.0);
    }
    for y in [-60.0, -100.0] {
        hi += &rect(-25.0, y, 50.0, 1.4);
    }
    Drawing {
        body,
        hi,
        ..Drawing::default()
    }
}

fn cau_rong() -> Drawing {
    let mut body = rect(-104.0, -12.0, 208.0, 4.0);
    for x in [-50.0, 50.0] {
        body += &rect(x - 2.0, -8.0, 4.0, 8.0);
    }
    // the head, raised at the left end and facing left: open jaws, two horns
    // swept back (one outline)
    body += &poly(&[
        (-75.0, -29.0),
        (-88.0, -26.0),
        (-99.0, -29.0),
        (-90.0, -34.0),
        (-101.0, -37.0),
        (-90.0, -42.0),
        (-80.0, -42.0),
        (-70.0, -53.0),
        (-74.0, -42.0),
        (-63.0, -49.0),
        (-71.0, -37.0),
    ]);
    // the eye: a hole (even-odd fill)
    body += &rect(-87.5, -40.0, 2.5, 2.5);
    // the body: from the neck down to the deck, then five arches lower and
    // lower towards the tail, which curls up at the right end
    let mut line = "M-77 -34Q-73 -16 -68 -12".to_owned();
    let mut x = -68;
    for h in [40, 34, 28, 22, 16] {
        line += &format!("Q{} {} {} -12", x + 17, -12 - 2 * h, x + 34);
        x += 34;
    }
    line += &format!(
        "Q{} -12 {} -24Q{} -32 {} -30",
        x + 10,
        x + 12,
        x + 13,
        x + 6
    );
    Drawing {
        body,
        line,
        ..Drawing::default()
    }
}

fn tokyo_tower() -> Drawing {
    Drawing {
        body: [
            "M-32 0L-20 -66H20L32 0H21Q0 -34 -21 0z".to_owned(),
            rect(-23.0, -80.0, 46.0, 14.0),
            poly(&[(-14.0, -80.0), (-5.0, -126.0), (5.0, -126.0), (14.0, -80.0)]),
            rect(-9.0, -134.0, 18.0, 8.0),
            poly(&[(-3.5, -134.0), (-1.0, -172.0), (1.0, -172.0), (3.5, -134.0)]),
        ]
        .concat(),
        hi: [
            rect(-26.0, -44.0, 52.0, 4.0),
            rect(-12.0, -96.0, 24.0, 4.0),
            rect(-8.0, -112.0, 16.0, 4.0),
            rect(-2.4, -150.0, 4.8, 4.0),
        ]
        .concat(),
        ..Drawing::default()
    }
}

fn sydney_opera() -> Drawing {
    let mut body = rect(-76.0, -8.0, 152.0, 8.0) + &rect(-70.0, -12.0, 140.0, 4.0);
    let mut thin = String::new();
    for (a, b, h) in [
        (-58.0, -14.0, 40.0),
        (-42.0, 6.0, 52.0),
        (-24.0, 22.0, 46.0),
        (-4.0, 30.0, 32.0),
        (22.0, 58.0, 34.0),
        (38.0, 68.0, 26.0),
        (54.0, 74.0, 16.0),
    ] {
        // a shell: the tip leans left over its own base; a steep front edge
        // up to the tip, a long full back curve down to the base
        let tip = a - 3.0;
        let edge = p(
            "M~ -12Q~ ~ ~ ~",
            &[a, a - 4.0, -12.0 - h * 0.6, tip, -12.0 - h],
        );
        body += &edge;
        body += &p("Q~ ~ ~ -12z", &[tip + (b - tip) * 0.6, -12.0 - h * 0.8, b]);
        thin += &edge;
    }
    Drawing {
        body,
        thin,
        ..Drawing::default()
    }
}

struct Landmark {
    id: &'static str,
    width: i32,
    draw: fn() -> Drawing,
}

const fn lm(id: &'static str, width: i32, draw: fn() -> Drawing) -> Landmark {
    Landmark { id, width, draw }
}

const LANDMARKS: [Landmark; 7] = [
    lm("golden-gate", 232, golden_gate),
    lm("big-ben", 32, big_ben),
    lm("eiffel", 96, eiffel),
    lm("landmark-81", 60, landmark_81),
    lm("cau-rong", 208, cau_rong),
    lm("tokyo-tower", 64, tokyo_tower),
    lm("sydney-opera", 152, sydney_opera),
];

/// One landmark at the origin: fill from the group, details and strokes.
fn landmark_svg(l: &Landmark) -> String {
    let d = (l.draw)();
    let dragon = l.id == "cau-rong";
    // the dragon's eye is a hole in its head
    let rule = if dragon {
        r#" fill-rule="evenodd""#
    } else {
        ""
    };
    let mut o = format!(r#"<path{rule} d="{}"/>"#, d.body);
    if !d.hi.is_empty() {
        o += &format!(r#"<path fill="$hi" opacity=".7" d="{}"/>"#, d.hi);
    }
    if !d.line.is_empty() {
        let width = if dragon { "4.5" } else { "1.6" };
        o += &format!(
            r#"<path fill="none" stroke="$mark" stroke-width="{width}" stroke-linecap="round" d="{}"/>"#,
            d.line
        );
    }
    if !d.thin.is_empty() {
        let colour = if l.id == "sydney-opera" { "hi" } else { "mark" };
        o += &format!(
            r#"<path fill="none" stroke="${colour}" stroke-width=".8" d="{}"/>"#,
            d.thin
        );
    }
    o
}

/// askama: the configured landmarks, each at the place the server chose.
fn template_landmarks() -> String {
    let mut o =
        "{%- for l in scene.landmarks %}<g transform=\"translate({{ l.x }} 330)\">".to_owned();
    for (i, l) in LANDMARKS.iter().enumerate() {
        let kw = if i == 0 { "if" } else { "else if" };
        o += &format!(
            "{{%- {kw} l.id == \"{id}\" %}}{{#- lm:{id} w={} #}}{}",
            l.width,
            landmark_svg(l),
            id = l.id
        );
    }
    o + "{%- endif %}</g>{%- endfor %}"
}

/// Every landmark, placed by the rule of crates/qdash/src/views/sky.rs
/// `place`: the row is centred on x 720; the gaps share the room left in
/// 1300 units, at most 150 each.
fn static_landmarks() -> String {
    let total: i32 = LANDMARKS.iter().map(|l| l.width).sum();
    let gaps = LANDMARKS.len() as i32 - 1;
    let gap = 150.min((1300 - total).div_euclid(gaps));
    let mut x = 720 - (total + gap * gaps).div_euclid(2);
    let mut o = String::new();
    for l in &LANDMARKS {
        o += &format!(
            r#"<g transform="translate({} 330)">{}</g>"#,
            x + l.width / 2,
            landmark_svg(l)
        );
        x += l.width + gap;
    }
    o
}

// ----------------------------------------------------------------- scene

// The frame: the 1440 units of the overview's city and 360 more on each
// side, so a wide screen can show the scene smaller than its width (owner,
// 20/12/2026: a smaller, lower scene; css/scene.css --u).
const X0: f64 = -360.0;
const XW: f64 = 2160.0;
const RIGHT: f64 = X0 + XW;
const VIEW: &str = r#"viewBox="-360 0 2160 360" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false""#;

fn sky_open() -> String {
    format!(r#"<svg class="scene__art scene__art--day scene__sky" {VIEW}>"#)
}

fn sky() -> String {
    let clouds: String = [
        (-270.0, 120.0, 130.0, 0.9),
        (110.0, 96.0, 150.0, 1.0),
        (440.0, 150.0, 116.0, 0.8),
        (640.0, 66.0, 160.0, 1.05),
        (1000.0, 160.0, 104.0, 0.72),
        (1200.0, 88.0, 150.0, 0.95),
        (1560.0, 136.0, 120.0, 0.85),
    ]
    .into_iter()
    .map(|(x, y, w, s)| cloud(x, y, w, s))
    .collect();
    [
        sky_open(),
        "<defs>".to_owned(),
        r##"<linearGradient id="qd-dsky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="$sky-top"/><stop offset=".62" stop-color="$sky-mid"/><stop offset="1" stop-color="$sky-bot"/></linearGradient>"##.to_owned(),
        r##"<linearGradient id="qd-dmelt" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="$canvas" stop-opacity="0"/><stop offset="1" stop-color="$canvas"/></linearGradient>"##.to_owned(),
        "</defs>".to_owned(),
        r##"<rect x="-360" width="2160" height="360" fill="url(#qd-dsky)"/>"##.to_owned(),
        format!(r#"<path fill="$cloud" opacity=".88" d="{clouds}"/>"#),
        "</svg>".to_owned(),
    ]
    .join("\n")
}

const HOUSE_W: [f64; 5] = [24.0, 28.0, 30.0, 34.0, 40.0];
const HOUSE_H: [f64; 6] = [26.0, 30.0, 36.0, 42.0, 48.0, 56.0];
const HOUSE_GAP: [f64; 4] = [0.0, 0.0, 2.0, 4.0];

fn tree(x: f64, r: f64) -> String {
    circ(x, BANK - r + 2.0, r) + &circ(x + r * 0.9, BANK - r * 0.6 + 2.0, r * 0.7)
}

fn gable(x: f64, w: f64, top: f64) -> String {
    poly(&[(x - 2.0, top), (x + w / 2.0, top - 8.0), (x + w + 2.0, top)])
}

/// The city: haze, a few generic towers, a low row of shophouses, the
/// landmarks on the bank, the river band. `landmarks` is the markup that
/// goes between the house row and the river (per request in the page).
fn city(landmarks: &str) -> String {
    let mut rnd = Random::new(1975);
    // the sides of the wide frame: their own seed, so the middle is unchanged
    let mut side = Random::new(2160);

    // haze: long low blocks far away
    let mut haze = String::new();
    let mut block = |r: &mut Random, x: &mut f64| {
        let (w, t) = (r.int(60, 110), r.int(262, 290));
        haze += &rect(*x, t, w + 1.0, BANK - t);
        *x += w;
    };
    let mut end = 0.0;
    while end < 1440.0 {
        block(&mut rnd, &mut end);
    }
    for (from, to) in [(X0, 0.0), (end, RIGHT)] {
        let mut x = from;
        while x < to {
            block(&mut side, &mut x);
        }
    }

    // a few generic towers, sparse, between and behind the landmarks
    let mut towers = String::new();
    for (x, w, t, kind) in [
        (24.0, 34.0, 214.0, 0),
        (300.0, 30.0, 236.0, 1),
        (412.0, 36.0, 222.0, 2),
        (590.0, 30.0, 240.0, 0),
        (760.0, 34.0, 228.0, 1),
        (1010.0, 38.0, 218.0, 2),
        (1172.0, 30.0, 238.0, 0),
        (1384.0, 40.0, 226.0, 1),
        (-300.0, 32.0, 232.0, 2),
        (-150.0, 30.0, 242.0, 0),
        (1540.0, 34.0, 228.0, 1),
        (1700.0, 36.0, 220.0, 2),
    ] {
        towers += &rect(x, t, w, BANK - t);
        towers += &match kind {
            0 => rect(x + 4.0, t - 5.0, w - 8.0, 5.0),
            1 => rect(x + w / 2.0 - 1.0, t - 18.0, 2.0, 18.0),
            _ => rect(x + 6.0, t - 12.0, w - 12.0, 12.0),
        };
    }

    // shophouses (nhà ống): one low row along the bank
    let (mut houses, mut windows) = (String::new(), String::new());
    let mut end = -6.0;
    while end < 1446.0 {
        let (w, h) = (rnd.choice(&HOUSE_W), rnd.choice(&HOUSE_H));
        let top = BANK - h;
        houses += &rect(end, top, w, h);
        let roof = rnd.random();
        if roof < 0.3 {
            houses += &gable(end, w, top);
        } else if roof < 0.5 {
            houses += &rect(end + 3.0, top - 3.0, w - 6.0, 3.0);
        }
        if rnd.random() < 0.55 {
            windows += &rect(end + w / 2.0 - 3.0, top + 7.0, 6.0, 7.0);
        }
        end += w + rnd.choice(&HOUSE_GAP);
    }
    for (from, to) in [(X0 - 6.0, -6.0), (end, RIGHT + 6.0)] {
        let mut x = from;
        while x < to {
            let (w, h) = (side.choice(&HOUSE_W), side.choice(&HOUSE_H));
            houses += &rect(x, BANK - h, w, h);
            if side.random() < 0.3 {
                houses += &gable(x, w, BANK - h);
            }
            if side.random() < 0.55 {
                windows += &rect(x + w / 2.0 - 3.0, BANK - h + 7.0, 6.0, 7.0);
            }
            x += w + side.choice(&HOUSE_GAP);
        }
    }

    // small round trees on the quay
    let mut trees = String::new();
    let mut end = 30.0;
    while end < 1440.0 {
        trees += &tree(end, rnd.int(5, 8));
        end += rnd.int(110, 190);
    }
    for (from, to) in [(X0 + 40.0, 0.0), (end, RIGHT)] {
        let mut x = from;
        while x < to {
            trees += &tree(x, side.int(5, 8));
            x += side.int(110, 190);
        }
    }

    // the quay wall, the river, and a few light ripples
    let mut ripples = String::new();
    let mut ripple = |r: &mut Random, xs: &mut dyn Iterator<Item = i32>| {
        for (i, x) in xs.enumerate() {
            let y = BANK + 5.0 + (i % 3 * 3) as f64;
            ripples += &rect(f64::from(x), y, r.int(14, 36), 1.4);
        }
    };
    ripple(&mut rnd, &mut (40..1440).step_by(97));
    ripple(
        &mut side,
        &mut (-340..0).step_by(97).chain((1480..1800).step_by(97)),
    );

    [
        format!(r#"<svg class="scene__art scene__art--day scene__city" {VIEW}>"#),
        format!(r#"<path fill="$far-2" d="{haze}{towers}"/>"#),
        format!(r#"<path fill="$far" d="{houses}"/>"#),
        format!(r#"<path opacity=".6" fill="$hi" d="{windows}"/>"#),
        format!(r#"<g fill="$mark">{landmarks}</g>"#),
        format!(r#"<path fill="$tree" d="{trees}"/>"#),
        format!(
            r#"<path fill="$river" d="{}"/>"#,
            rect(X0, BANK, XW, 360.0 - BANK)
        ),
        format!(
            r#"<path fill="$near" d="{}"/>"#,
            rect(X0, BANK - 1.0, XW, 2.5)
        ),
        format!(r#"<path fill="$ripple" d="{ripples}"/>"#),
        r##"<rect x="-360" y="340" width="2160" height="20" fill="url(#qd-dmelt)"/>"##.to_owned(),
        "</svg>".to_owned(),
    ]
    .join("\n")
}

const COMMENT: &str = "{#- Day scene, inlined (RQ-04), generated by `cargo xtask art` (drawn for qdash, Apache-2.0; landmark notes in tools/art/NOTES.md). The sky, then the city on its river, the one still backdrop of every page. The landmarks are the ones [scene] landmarks lists, placed by views/sky.rs. -#}";

pub fn partial() -> String {
    paint(&format!(
        "{COMMENT}\n{}\n{}\n",
        sky(),
        city(&template_landmarks())
    ))
}

/// A preview file: the sky and the city with every landmark.
pub fn standalone() -> String {
    let sky = sky().replace(&sky_open(), "<g>").replace("</svg>", "</g>");
    let city = city(&static_landmarks());
    let city = city.split_once('>').map_or("", |(_, rest)| rest);
    paint(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-360 0 2160 360\">\n{sky}\n{}\n</svg>\n",
        city.trim_end_matches("</svg>")
    ))
}

// ---------------------------------------------------------------- actors

const ACTORS_COMMENT: &str = "{#- Day actors (R2-PLAN § 2.1, § 2.3), generated by `cargo xtask art`: the plane, the boat and the birds, each its own small <svg> box. Printed inside <template id=\"qd-actors-day\">, so nothing here renders until features/scene.js clones it into .scene__life. Start boxes: .act--* in css/scene-day.css; travel: data-dx, data-dy (art units), data-ms. Contract in tools/art/NOTES.md. -#}";

/// Actors: each a small box of its own (R2-PLAN § 2.1 rule 2), printed inside
/// `<template id="qd-actors-day">`. Where each starts and how far it travels
/// is in art units: the start box is a class in css/scene-day.css
/// (`.act--*`), the travel is `data-dx`, `data-dy` and `data-ms`.
pub fn actors() -> String {
    // fuselage and tail fin, nose right; then the wings
    let plane =
        "M56 11L50 9H18L8 4H4L8 10L2 11L8 13H50zM34 11L26 18H22L26 11zM34 10L28 5H25L28 10z";
    let windows: String = (18..44)
        .step_by(4)
        .map(|x| rect(f64::from(x), 10.0, 1.6, 1.4))
        .collect();
    // the hull of a small boat (ghe), the oar post, the rower, the nón lá
    let boat = "M2 16Q22 24 44 15L41 19Q22 25 5 19zM28 15V7M14 16V10a4 4 0 0 1 8 0V16z";
    let hat = "M11 10L18 4L25 10z";
    let birds: String = [(2, 12), (16, 6), (28, 14), (40, 4), (46, 16)]
        .iter()
        .map(|(x, y)| format!("M{x} {y}q3 -3 6 0q3 -3 6 0"))
        .collect();
    let act = |id: &str, travel: &str, view: &str, inside: &str| {
        format!(
            r#"<svg class="act act--{id}" data-actor="{id}" {travel} viewBox="0 0 {view}" aria-hidden="true" focusable="false">{inside}</svg>"#
        )
    };
    let all = [
        ACTORS_COMMENT.to_owned(),
        act(
            "plane",
            r#"data-dx="1600" data-dy="40" data-ms="5000""#,
            "58 20",
            &format!(r#"<path fill="$mark" d="{plane}"/><path fill="$ripple" d="{windows}"/>"#),
        ),
        act(
            "boat",
            r#"data-dx="-300" data-dy="0" data-ms="6000""#,
            "46 26",
            &format!(
                r#"<path fill="$boat" d="{boat}"/><path fill="none" stroke="$boat" stroke-width="1.4" stroke-linecap="round" d="M27 8L36 22"/><path fill="$hat" d="{hat}"/>"#
            ),
        ),
        act(
            "birds",
            r#"data-dx="520" data-dy="-36" data-ms="4000""#,
            "60 22",
            &format!(
                r#"<path fill="none" stroke="$near" stroke-width="1.5" stroke-linecap="round" d="{birds}"/>"#
            ),
        ),
    ];
    paint(&(all.join("\n") + "\n"))
}
