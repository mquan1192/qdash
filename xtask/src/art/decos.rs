//! Occasion decorations of the page (rules in docs/mockups/h1v2/art/README.md,
//! placement in web/css/occasion.css).
//!
//! Every decoration has two pieces, both small and flat:
//!
//! - `deco-<id>-hang.svg`: a short garland that hangs in the strip of sky
//!   between the header and the Today card (under 1100 px: phones and
//!   tablets), 240 x 72;
//! - `deco-<id>-corner.svg`: a piece that rises from the bottom-left corner
//!   of the band under the cards (1100 px and wider); the page mirrors it into
//!   the bottom-right corner with `<use href="#deco-<id>-corner">`, 300 x 120;
//!
//! for `<id>` = tet, trung-thu, noel, co-do (30/4 and 2/9), ong-tao (23 tháng
//! Chạp), hoa (8/3), thieu-nhi (1/6) and halloween. Also `deco-rain.svg`
//! (a pattern over the whole scene, the rain look) and `deco-moon-ring.svg`
//! (the Trung thu ring as a symbol, centred on the moon; not printed by
//! components/deco.html).

use super::{Random, circ, colours, dot, dots, f, p};

/// Colour property (`--deco-…`) and fallback.
const COLOURS: [(&str, &str); 47] = [
    ("red", "#D8433A"),
    ("red-2", "#A82E26"),
    ("gold", "#DDAD50"),
    ("wood", "#6B4A35"),
    ("leaf", "#7FB069"),
    ("mai", "#F7C948"),
    ("mai-line", "#D49A22"),
    ("mai-eye", "#E0791F"),
    ("dao", "#F6B3C4"),
    ("dao-line", "#DE7F99"),
    ("dao-eye", "#C8496C"),
    ("string", "#8A6A4A"),
    ("orange", "#F08A3C"),
    ("candle", "#FFE08A"),
    ("wire", "#4F6B5F"),
    ("snow", "#FFFFFF"),
    ("pine", "#4E8F6E"),
    ("pine-2", "#3B7358"),
    ("bulb-1", "#E0574A"),
    ("bulb-2", "#F2C14E"),
    ("bulb-3", "#5FAE7E"),
    ("bulb-4", "#7FC6D6"),
    ("cake", "#D9A35A"),
    ("cake-line", "#9A6A32"),
    ("flag", "#DA3B2F"),
    ("flag-star", "#F6CB3F"),
    ("carp", "#E8693A"),
    ("carp-2", "#F6B45E"),
    ("carp-line", "#A83F1E"),
    ("cloud", "#F4E3BE"),
    ("wave", "#6FB3B8"),
    ("rose", "#EE86A6"),
    ("rose-line", "#C24F76"),
    ("rose-eye", "#F7D774"),
    ("lilac", "#C3A3E0"),
    ("lilac-line", "#8E69B4"),
    ("balloon-1", "#EF6F6C"),
    ("balloon-2", "#F7C04A"),
    ("balloon-3", "#5DB7DE"),
    ("balloon-4", "#7CC48A"),
    ("shine", "#FFFFFF"),
    ("pumpkin", "#EE8432"),
    ("pumpkin-line", "#B4551B"),
    ("pumpkin-glow", "#FFE08A"),
    ("bat", "#5A4A78"),
    ("rain", "#7FA79C"),
    ("glow", "#F3D58A"),
];

type Point = (f64, f64);

/// Every decoration: its name (`deco-<name>.svg`) and its text.
pub fn all() -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = [
        ("tet-hang", tet_hang as fn(&mut Art)),
        ("tet-corner", tet_corner),
        ("trung-thu-hang", trung_thu_hang),
        ("trung-thu-corner", trung_thu_corner),
        ("noel-hang", noel_hang),
        ("noel-corner", noel_corner),
        ("co-do-hang", co_do_hang),
        ("co-do-corner", co_do_corner),
        ("ong-tao-hang", ong_tao_hang),
        ("ong-tao-corner", ong_tao_corner),
        ("hoa-hang", hoa_hang),
        ("hoa-corner", hoa_corner),
        ("thieu-nhi-hang", thieu_nhi_hang),
        ("thieu-nhi-corner", thieu_nhi_corner),
        ("halloween-hang", halloween_hang),
        ("halloween-corner", halloween_corner),
    ]
    .into_iter()
    .map(|(name, draw)| {
        let mut art = Art(Vec::new());
        draw(&mut art);
        let view = if name.ends_with("-hang") { "240 72" } else { "300 120" };
        let text = format!(
            "<svg {HEAD} viewBox=\"0 0 {view}\">\n<g id=\"deco-{name}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n{}\n</g></svg>\n",
            art.0.join("\n")
        );
        (name, text)
    })
    .collect();
    out.push(("rain", rain()));
    out.push(("moon-ring", moon_ring()));
    for (_, text) in &mut out {
        *text = colours(text, "deco", &COLOURS);
    }
    out
}

const HEAD: &str = r#"xmlns="http://www.w3.org/2000/svg" aria-hidden="true" focusable="false""#;

/// The elements of one drawing, one per line.
struct Art(Vec<String>);

impl Art {
    fn add(&mut self, element: String) {
        self.0.push(element);
    }

    fn fill(&mut self, colour: &str, d: &str) {
        self.add(format!(r#"<path fill="${colour}" d="{d}"/>"#));
    }

    fn line(&mut self, colour: &str, width: &str, d: &str) {
        self.add(format!(
            r#"<path fill="none" stroke="${colour}" stroke-width="{width}" d="{d}"/>"#
        ));
    }

    fn line_at(&mut self, colour: &str, width: &str, opacity: &str, d: &str) {
        self.add(format!(r#"<path fill="none" stroke="${colour}" stroke-width="{width}" opacity="{opacity}" d="{d}"/>"#));
    }

    /// Filled with an outline.
    fn both(&mut self, fill: &str, stroke: &str, width: &str, d: &str) {
        self.add(format!(
            r#"<path fill="${fill}" stroke="${stroke}" stroke-width="{width}" d="{d}"/>"#
        ));
    }

    /// The garland's string: from the top-left to the top-right, sagging.
    fn string(&mut self, colour: &str, width: &str) {
        self.line(colour, width, "M2 3Q120 30 238 3");
    }

    /// Lanterns with body fills.
    fn lanterns(&mut self, items: &[(Lantern, &str)]) {
        let join = |part: fn(&Lantern) -> &String| -> String {
            items.iter().map(|(l, _)| part(l).as_str()).collect()
        };
        self.line("gold", "1.3", &join(|l| &l.string));
        for (l, colour) in items {
            self.fill(colour, &l.body);
        }
        self.line("red-2", "1.1", &join(|l| &l.ribs));
        self.fill("gold", &join(|l| &l.caps));
        self.line("gold", "1.4", &join(|l| &l.tassel));
    }

    /// Five-petal flowers (x, y, r) and their centres, in the colours
    /// `kind`, `kind`-line and `eye`.
    fn blossoms(&mut self, rnd: &mut Random, items: &[(f64, f64, f64)], kind: &str, eye: &str) {
        let (mut petals, mut centres) = (String::new(), String::new());
        for &(x, y, r) in items {
            petals += &flower(x, y, r, rnd.uniform(0.0, 72.0));
            centres += &circ(x, y, r * 0.36);
        }
        self.both(kind, &format!("{kind}-line"), "1", &petals);
        self.fill(eye, &centres);
    }

    /// Leaves (x, y, angle) of one size.
    fn leaves(&mut self, items: &[(f64, f64, f64)], size: f64) {
        let d: String = items
            .iter()
            .map(|(x, y, a)| {
                let (dx, dy) = (size * a.to_radians().cos(), size * a.to_radians().sin());
                p(
                    "M~ ~q~ ~ ~ ~q~ ~ ~ ~z",
                    &[
                        *x,
                        *y,
                        dx * 0.5 - dy * 0.35,
                        dy * 0.5 + dx * 0.35,
                        dx,
                        dy,
                        -dx * 0.5 + dy * 0.35,
                        -dy * 0.5 - dx * 0.35,
                        -dx,
                        -dy,
                    ],
                )
            })
            .collect();
        self.fill("leaf", &d);
    }

    /// Đèn ông sao: a red five-pointed star with a gold rim, its frame and a
    /// candle.
    fn star_lantern(&mut self, cx: f64, cy: f64, r: f64) {
        let pts = star_points(cx, cy, r, r * 0.43);
        let frame: String = pts
            .iter()
            .step_by(2)
            .map(|(x, y)| p("M~ ~L~ ~", &[cx, cy, *x, *y]))
            .collect();
        self.add(format!(
            r#"<path fill="$red" stroke="$gold" stroke-width="1.8" stroke-linejoin="round" d="{}"/>"#,
            outline(&pts)
        ));
        self.line("red-2", "1", &frame);
        self.fill("candle", &circ(cx, cy, r * 0.24));
        let (a, b) = (pts[4], pts[6]);
        self.add(format!(
            r#"<path fill="none" stroke="$gold" stroke-width="1.4" stroke-linecap="round" d="{}"/>"#,
            p("M~ ~v~M~ ~v~", &[a.0, a.1, r * 0.5, b.0, b.1, r * 0.5])
        ));
    }
}

// ---------------------------------------------------------------- shapes

/// Point at `t` on the quadratic curve a-c-b.
fn quad(a: Point, c: Point, b: Point, t: f64) -> Point {
    let at = |a: f64, c: f64, b: f64| (1.0 - t).powi(2) * a + 2.0 * (1.0 - t) * t * c + t * t * b;
    (at(a.0, c.0, b.0), at(a.1, c.1, b.1))
}

/// Point at `t` on the garland's string.
fn on_string(t: f64) -> Point {
    quad((2.0, 3.0), (120.0, 30.0), (238.0, 3.0), t)
}

/// Five round petals.
fn flower(cx: f64, cy: f64, r: f64, turn: f64) -> String {
    (0..5)
        .map(|i| {
            let a = (turn - 90.0 + f64::from(i) * 72.0).to_radians();
            circ(cx + r * 0.95 * a.cos(), cy + r * 0.95 * a.sin(), r * 0.78)
        })
        .collect()
}

/// The ten points of a five-pointed star, outer radius `big`, inner `small`.
fn star_points(cx: f64, cy: f64, big: f64, small: f64) -> Vec<Point> {
    (0..10)
        .map(|i| {
            let a = (-90.0 + f64::from(i) * 36.0).to_radians();
            let r = if i % 2 == 0 { big } else { small };
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn outline(pts: &[Point]) -> String {
    let pts: Vec<String> = pts.iter().map(|(x, y)| p("~ ~", &[*x, *y])).collect();
    format!("M{}z", pts.join("L"))
}

fn star(cx: f64, cy: f64, big: f64, small: f64) -> String {
    outline(&star_points(cx, cy, big, small))
}

/// A closed ring of `n` round scallops (radius `bump`) around (cx, cy).
fn scallops(cx: f64, cy: f64, rx: f64, ry: f64, n: u32, bump: &str) -> String {
    let at = |i: u32| {
        let a = (f64::from(i) * 360.0 / f64::from(n)).to_radians();
        [cx + rx * a.cos(), cy + ry * a.sin()]
    };
    let arcs: String = (1..=n)
        .map(|i| format!("A{bump} {bump} 0 0 1 {}", p("~ ~", &at(i))))
        .collect();
    format!("M{}{arcs}z", p("~ ~", &at(0)))
}

struct Lantern {
    body: String,
    ribs: String,
    caps: String,
    tassel: String,
    string: String,
}

/// A round lantern, its top at (cx, top), hanging from (cx, from).
fn lantern(cx: f64, top: f64, w: f64, h: f64, from: f64) -> Lantern {
    Lantern {
        body: p(
            "M~ ~c~ 0 ~ ~ 0 ~c~ 0 ~ ~ 0 ~z",
            &[
                cx,
                top,
                w * 0.62,
                w * 0.62,
                h,
                h,
                -w * 0.62,
                -w * 0.62,
                -h,
                -h,
            ],
        ),
        ribs: p(
            "M~ ~V~M~ ~c~ ~ ~ ~ 0 ~M~ ~c~ ~ ~ ~ 0 ~",
            &[
                cx,
                top,
                top + h,
                cx - w * 0.2,
                top + 1.0,
                -w * 0.16,
                h * 0.3,
                -w * 0.16,
                h * 0.7,
                h - 2.0,
                cx + w * 0.2,
                top + 1.0,
                w * 0.16,
                h * 0.3,
                w * 0.16,
                h * 0.7,
                h - 2.0,
            ],
        ),
        caps: [top - 3.0, top + h - 1.0]
            .into_iter()
            .map(|y| p("M~ ~h~v4h~z", &[cx - w * 0.22, y, w * 0.44, -w * 0.44]))
            .collect(),
        tassel: p(
            "M~ ~v~M~ ~l-1 ~M~ ~l1 ~",
            &[
                cx,
                top + h + 3.0,
                h * 0.4,
                cx - 2.0,
                top + h + 4.0,
                h * 0.3,
                cx + 2.0,
                top + h + 4.0,
                h * 0.3,
            ],
        ),
        string: p("M~ ~V~", &[cx, from, top - 3.0]),
    }
}

/// A lantern `drop` under the string at `t`.
fn hung(t: f64, drop: f64, w: f64, h: f64) -> Lantern {
    let (x, y) = on_string(t);
    lantern(x, y + drop, w, h, y)
}

// ------------------------------------------------------------------- Tết

fn tet_hang(o: &mut Art) {
    let mut rnd = Random::new(7);
    o.string("gold", "1.4");
    // a mai sprig tied at the left end, a đào sprig at the right end
    o.line(
        "wood",
        "2.2",
        "M0 6c12 2 22 8 34 18M14 9c2 7 1 12-2 17M206 18c10-6 20-11 34-12M222 10c-1 6 1 12 5 16",
    );
    o.leaves(
        &[
            (24.0, 14.0, 40.0),
            (9.0, 22.0, 100.0),
            (214.0, 12.0, -30.0),
            (230.0, 22.0, 70.0),
        ],
        9.0,
    );
    o.blossoms(
        &mut rnd,
        &[
            (8.0, 6.0, 5.5),
            (22.0, 13.0, 6.5),
            (34.0, 24.0, 5.5),
            (12.0, 27.0, 5.0),
        ],
        "mai",
        "mai-eye",
    );
    o.blossoms(
        &mut rnd,
        &[(232.0, 6.0, 5.5), (215.0, 14.0, 6.5), (226.0, 27.0, 5.5)],
        "dao",
        "dao-eye",
    );
    // two red lanterns on the string, and a gold coin-knot in the middle
    o.lanterns(&[
        (hung(0.33, 12.0, 26.0, 22.0), "red"),
        (hung(0.67, 12.0, 26.0, 22.0), "red"),
    ]);
    let (x, y) = on_string(0.5);
    o.both(
        "gold",
        "red-2",
        "1",
        &p("M~ ~l6 6l-6 6l-6-6z", &[x, y - 1.0]),
    );
    o.line("red", "1.6", &p("M~ ~v9", &[x, y + 11.0]));
}

fn tet_corner(o: &mut Art) {
    let mut rnd = Random::new(8);
    // a mai branch rising from the corner towards the upper right, two twigs
    o.line("wood", "4", "M-4 124C30 96 64 70 112 56S180 34 214 20");
    o.line(
        "wood",
        "2.6",
        "M60 76c6-16 14-26 26-32M128 52c10 8 16 16 18 28M168 36c6-10 14-16 26-18",
    );
    o.leaves(
        &[
            (46.0, 86.0, -40.0),
            (98.0, 50.0, -70.0),
            (150.0, 44.0, 20.0),
            (190.0, 28.0, -20.0),
            (138.0, 70.0, 60.0),
        ],
        11.0,
    );
    o.blossoms(
        &mut rnd,
        &[
            (30.0, 100.0, 8.0),
            (62.0, 74.0, 8.5),
            (88.0, 44.0, 7.5),
            (118.0, 54.0, 8.0),
            (146.0, 78.0, 7.5),
            (176.0, 36.0, 8.0),
            (196.0, 18.0, 7.0),
            (214.0, 22.0, 6.5),
            (84.0, 64.0, 6.0),
        ],
        "mai",
        "mai-eye",
    );
    let buds = [
        (44.0, 90.0),
        (104.0, 50.0),
        (160.0, 42.0),
        (206.0, 14.0),
        (74.0, 58.0),
        (134.0, 62.0),
    ];
    o.line("mai", "5", &dots(&buds));
    // a red lantern hanging from the branch
    o.lanterns(&[(lantern(244.0, 40.0, 30.0, 26.0, 12.0), "red")]);
    o.line("wood", "2.2", "M212 21c12-5 22-8 32-9");
}

// ------------------------------------------------------------- Trung thu

fn trung_thu_hang(o: &mut Art) {
    o.string("string", "1.3");
    o.lanterns(&[
        (hung(0.2, 10.0, 24.0, 20.0), "red"),
        (hung(0.8, 10.0, 22.0, 19.0), "orange"),
    ]);
    let (x, y) = on_string(0.5);
    o.line("string", "1.2", &p("M~ ~v8", &[x, y]));
    o.star_lantern(x, y + 24.0, 16.0);
}

fn trung_thu_corner(o: &mut Art) {
    // a bamboo pole leaning from the corner with a star lantern; a round
    // lantern on a second stick
    o.line("wood", "3.2", "M18 124L92 30M70 124L132 64");
    o.line("gold", "1.6", "M37.5 99l5 1M57 74l5 1");
    o.star_lantern(100.0, 22.0, 20.0);
    o.lanterns(&[(lantern(150.0, 70.0, 28.0, 24.0, 60.0), "orange")]);
    o.line("wood", "2", "M132 64c6-4 12-5 18-4");
    // a small mooncake on the ground: a round box with a scalloped rim
    o.both(
        "cake",
        "cake-line",
        "1.2",
        &scallops(196.0, 108.0, 13.0, 9.0, 10, "3.6"),
    );
    o.line("cake-line", "1", &circ(196.0, 108.0, 5.0));
}

// ------------------------------------------------------------------ Noel

fn noel_hang(o: &mut Art) {
    let mut rnd = Random::new(25);
    let (mut wire, mut caps) = (String::new(), String::new());
    let mut bulbs = [const { String::new() }; 4];
    let mut k = 0;
    for a in [0.0, 80.0, 160.0] {
        let (mid, b) = (a + 40.0, a + 80.0);
        wire += &p("M~ 3Q~ 30 ~ 3", &[a, mid, b]);
        for t in [0.25, 0.5, 0.75] {
            let (x, y) = quad((a, 3.0), (mid, 30.0), (b, 3.0), t);
            caps += &p("M~ ~h4v3.5h-4z", &[x - 2.0, y]);
            bulbs[k % 4] += &p("M~ ~c4 1 4.5 8 0 11c-4.5-3-4-10 0-11z", &[x, y + 3.5]);
            k += 1;
        }
    }
    o.line("wire", "1.3", &wire);
    o.fill("wire", &caps);
    for (i, d) in bulbs.iter().enumerate() {
        o.fill(&format!("bulb-{}", i + 1), d);
    }
    let snow: String = (0..9)
        .map(|_| dot(rnd.uniform(6.0, 234.0), rnd.uniform(36.0, 68.0)))
        .collect();
    o.line_at("snow", "3", ".8", &snow);
}

fn noel_corner(o: &mut Art) {
    let mut rnd = Random::new(26);
    // a little pine: trunk, three tiers, a gold star, a few lights; snow on
    // the ground
    o.fill("wood", "M66 104h12v16h-12z");
    o.both(
        "pine",
        "pine-2",
        "1.4",
        "M72 18L104 58h-12L114 84h-14L124 108H20L44 84H30L52 58H40z",
    );
    o.line_at("snow", "2.4", ".85", "M56 56q16 6 32 0M42 82q30 8 60 0");
    o.both("bulb-2", "gold", "1", &star(72.0, 16.0, 9.0, 3.8));
    let lights = [
        (62.0, 44.0),
        (82.0, 50.0),
        (54.0, 70.0),
        (90.0, 74.0),
        (72.0, 64.0),
        (40.0, 96.0),
        (64.0, 94.0),
        (100.0, 98.0),
        (86.0, 90.0),
    ];
    for i in 0..4 {
        let d: String = lights
            .iter()
            .skip(i)
            .step_by(4)
            .map(|&(x, y)| circ(x, y, 2.6))
            .collect();
        o.fill(&format!("bulb-{}", i + 1), &d);
    }
    o.add(
        r#"<path fill="$snow" opacity=".9" d="M-4 112c40-8 90-8 150 0c40 5 70 4 110 0v12H-4z"/>"#
            .to_owned(),
    );
    let snow: String = (0..10)
        .map(|_| dot(rnd.uniform(130.0, 290.0), rnd.uniform(10.0, 96.0)))
        .collect();
    o.line_at("snow", "3.2", ".85", &snow);
}

// ----------------------------------------------------- cờ đỏ (30/4, 2/9)

fn co_do_hang(o: &mut Art) {
    o.string("string", "1.2");
    let (mut flags, mut stars) = (String::new(), String::new());
    for i in 0..7 {
        let t = 0.08 + f64::from(i) * 0.14;
        let ((x, y), (x2, y2)) = (on_string(t), on_string(t + 0.07));
        // a small flag hanging from the string, tilted with it
        let turn = p(
            "rotate(~ ~ ~)",
            &[(y2 - y).atan2(x2 - x).to_degrees(), x, y],
        );
        flags += &format!(
            r#"<path transform="{turn}" d="{}"/>"#,
            p("M~ ~h22v15c-7 2-15-2-22 0z", &[x, y])
        );
        stars += &format!(
            r#"<path transform="{turn}" d="{}"/>"#,
            star(x + 11.0, y + 7.5, 4.6, 1.9)
        );
    }
    o.add(format!(r#"<g fill="$flag">{flags}</g>"#));
    o.add(format!(r#"<g fill="$flag-star">{stars}</g>"#));
}

/// A waving flag with its hoist edge at x, top at y.
fn flag(x: f64, y: f64, w: f64, h: f64, wave: f64) -> String {
    p(
        "M~ ~c~ ~ ~ ~ ~ 0v~c~ ~ ~ ~ ~ 0z",
        &[
            x,
            y,
            w * 0.3,
            -wave,
            w * 0.6,
            wave,
            w,
            h,
            -w * 0.4,
            wave,
            -w * 0.7,
            -wave,
            -w,
        ],
    )
}

fn co_do_corner(o: &mut Art) {
    // a flag on a pole planted in the corner, and a small one beside it
    o.line("wood", "3", "M34 124L50 14M88 124l8-52");
    o.fill("gold", &(circ(50.5, 11.0, 3.4) + &circ(96.4, 69.5, 2.4)));
    let flags = flag(49.0, 16.0, 78.0, 50.0, 7.0) + &flag(95.5, 74.0, 40.0, 26.0, 4.0);
    o.both("flag", "red-2", "1", &flags);
    let stars = star(88.0, 41.0, 12.0, 4.9) + &star(115.5, 87.0, 6.4, 2.6);
    o.fill("flag-star", &stars);
}

// ----------- ông Công ông Táo (23 tháng Chạp): the carps that carry them

/// A carp swimming to the right, its middle at (x, y), `size` times 60 x 30,
/// turned by `turn` degrees.
fn carp(o: &mut Art, x: f64, y: f64, size: f64, turn: f64) {
    o.add(format!(
        r#"<g transform="translate({} {}) rotate({}) scale({size})" stroke="$carp-line" stroke-width="1.4">"#,
        f(x),
        f(y),
        f(turn)
    ));
    // tail and fins, then the body, the paler belly, scales, gill, whisker
    // and eye
    o.fill("carp-2", "M-20 0C-28-3-34-10-40-13C-38-6-37-3-34 0C-38 4-39 8-41 14C-33 11-27 5-20 0zM-6-10C-3-18 6-19 13-16C10-13 9-11 9-9zM0 9C-3 14-8 16-12 16C-11 12-9 10-7 8z");
    o.fill(
        "carp",
        "M-22 0C-12-13 14-15 27-3Q29 0 27 3C14 13-12 12-22 0z",
    );
    o.add(
        r#"<path fill="$carp-2" stroke="none" d="M-12 5.5C2 11 17 9.5 26 3.4C14 5 0 6-12 5.5z"/>"#
            .to_owned(),
    );
    o.add(r#"<path fill="none" d="M15-9q-5 8 0 16M-11-3q3 3 0 6M-4-6q3 3 0 6M-4 1q3 3 0 6M3-7q3 3 0 6M3 0q3 3 0 6M27 2q3 2 3 6"/>"#.to_owned());
    o.add(format!(
        r#"<path fill="$carp-line" stroke="none" d="{}"/></g>"#,
        circ(20.5, -3.0, 1.9)
    ));
}

/// A lucky cloud: three round heads on a flat foot.
fn cloud(x: f64, y: f64, w: f64) -> String {
    p(
        "M~ ~a~ ~ 0 0 1 ~ ~a~ ~ 0 0 1 ~ ~a~ ~ 0 0 1 ~ ~a~ ~ 0 0 1 ~ ~z",
        &[
            x,
            y,
            w * 0.16,
            w * 0.16,
            w * 0.1,
            -w * 0.3,
            w * 0.2,
            w * 0.2,
            w * 0.38,
            -w * 0.08,
            w * 0.17,
            w * 0.17,
            w * 0.32,
            w * 0.1,
            w * 0.14,
            w * 0.14,
            w * 0.06,
            w * 0.28,
        ],
    )
}

fn ong_tao_hang(o: &mut Art) {
    o.string("gold", "1.4");
    let (a, b, c) = (on_string(0.2), on_string(0.5), on_string(0.8));
    let clouds = cloud(a.0 - 17.0, a.1 + 24.0, 34.0) + &cloud(c.0 - 17.0, c.1 + 24.0, 34.0);
    o.both("cloud", "gold", "1.2", &clouds);
    o.line(
        "gold",
        "1.2",
        &p("M~ ~v8M~ ~v14M~ ~v8", &[a.0, a.1, b.0, b.1, c.0, c.1]),
    );
    carp(o, b.0 + 4.0, b.1 + 27.0, 0.95, -10.0);
}

fn ong_tao_corner(o: &mut Art) {
    // waves in the corner, a big carp leaping out of them, a small one after
    // it, lucky clouds ahead
    let clouds = cloud(196.0, 34.0, 58.0) + &cloud(140.0, 100.0, 40.0);
    o.both("cloud", "gold", "1.4", &clouds);
    carp(o, 112.0, 48.0, 1.5, -32.0);
    carp(o, 40.0, 78.0, 0.85, -44.0);
    o.add(format!(
        r#"<path fill="$wave" opacity=".9" d="M-4 124V104{}q10-10 20 2q8 8 26 18z"/>"#,
        "q8-12 17 0t17 0".repeat(4)
    ));
    o.line_at(
        "cloud",
        "1.8",
        ".9",
        "M4 113q8-9 17 0t17 0M58 114q8-9 17 0t17 0M112 113q8-9 17 0",
    );
    let drops = [(66.0, 90.0), (76.0, 80.0), (22.0, 92.0), (92.0, 92.0)];
    o.line("wave", "4", &dots(&drops));
}

// ------------------------------------------------------------- hoa (8/3)

fn hoa_hang(o: &mut Art) {
    let mut rnd = Random::new(83);
    o.string("leaf", "2");
    let pts = [0.06, 0.2, 0.35, 0.5, 0.65, 0.8, 0.94].map(on_string);
    let pairs: Vec<_> = pts
        .iter()
        .flat_map(|&(x, y)| [(x, y, 35.0), (x, y, 145.0)])
        .collect();
    o.leaves(&pairs, 13.0);
    let between = [0.13, 0.28, 0.42, 0.58, 0.72, 0.87].map(|t| {
        let (x, y) = on_string(t);
        (x, y, 90.0)
    });
    o.leaves(&between, 10.0);
    let flower = |i: usize, r: f64| (pts[i].0, pts[i].1 + 3.0, r);
    o.blossoms(
        &mut rnd,
        &[flower(1, 6.0), flower(3, 7.5), flower(5, 6.0)],
        "rose",
        "rose-eye",
    );
    o.blossoms(
        &mut rnd,
        &[0, 2, 4, 6].map(|i| flower(i, 5.0)),
        "lilac",
        "rose-eye",
    );
}

fn hoa_corner(o: &mut Art) {
    let mut rnd = Random::new(84);
    // a flower bed growing from the corner: stems, leaves, big and small
    // flowers, buds
    let stems: String = [
        (24.0, 40.0, 10.0),
        (62.0, 26.0, 18.0),
        (100.0, 52.0, 60.0),
        (136.0, 70.0, 112.0),
        (172.0, 88.0, 158.0),
        (206.0, 98.0, 200.0),
    ]
    .into_iter()
    .map(|(x, y, foot)| p("M~ 124Q~ ~ ~ ~", &[foot, foot, (y + 124.0) / 2.0, x, y]))
    .collect();
    o.line("leaf", "2.6", &stems);
    o.leaves(
        &[
            (16.0, 96.0, -50.0),
            (20.0, 84.0, -140.0),
            (44.0, 78.0, -30.0),
            (52.0, 62.0, -150.0),
            (76.0, 96.0, -40.0),
            (78.0, 88.0, -150.0),
            (118.0, 104.0, -30.0),
            (124.0, 94.0, -150.0),
            (162.0, 108.0, -30.0),
            (202.0, 112.0, -20.0),
        ],
        17.0,
    );
    o.blossoms(
        &mut rnd,
        &[(24.0, 40.0, 12.0), (100.0, 52.0, 11.5), (172.0, 88.0, 9.0)],
        "rose",
        "rose-eye",
    );
    o.blossoms(
        &mut rnd,
        &[(62.0, 26.0, 10.0), (136.0, 70.0, 9.0), (206.0, 98.0, 7.0)],
        "lilac",
        "rose-eye",
    );
    let buds = [(44.0, 78.0), (84.0, 74.0), (150.0, 98.0), (226.0, 104.0)];
    o.line("rose", "5", &dots(&buds));
}

// ------------------------------------------------------- thiếu nhi (1/6)

/// Chong chóng: four paper blades on a stick down to `foot`.
fn pinwheel(o: &mut Art, x: f64, y: f64, r: f64, foot: Point) {
    o.line("wood", "2.4", &p("M~ ~L~ ~", &[x, y, foot.0, foot.1]));
    for i in 0..4 {
        o.add(format!(
            r#"<path fill="$balloon-{}" transform="translate({} {}) rotate({})" d="{}"/>"#,
            i + 1,
            f(x),
            f(y),
            i * 90 + 12,
            p(
                "M0 0L0 ~Q~ ~ ~ ~z",
                &[-r, r * 0.9, -r * 0.8, r * 0.55, -r * 0.4]
            )
        ));
    }
    o.fill("gold", &circ(x, y, r * 0.14));
}

fn thieu_nhi_hang(o: &mut Art) {
    o.string("string", "1.3");
    // paper bunting on the string
    for i in 0..8 {
        let t = 0.05 + f64::from(i) * 0.118;
        let ((x, y), (x2, y2)) = (on_string(t), on_string(t + 0.075));
        o.fill(
            &format!("balloon-{}", i % 4 + 1),
            &p(
                "M~ ~L~ ~L~ ~z",
                &[x, y, x2, y2, (x + x2) / 2.0, (y + y2) / 2.0 + 17.0],
            ),
        );
    }
}

fn thieu_nhi_corner(o: &mut Art) {
    // a bunch of balloons tied in the corner with their knots and shine, a
    // pinwheel and a small one beside it
    let balloons = [
        (26.0, 44.0, 18.0, 3),
        (92.0, 40.0, 18.0, 4),
        (58.0, 26.0, 20.0, 1),
        (62.0, 62.0, 16.0, 2),
    ];
    let strings: String = balloons
        .iter()
        .map(|&(x, y, r, _)| {
            p(
                "M~ ~Q~ ~ 58 124",
                &[x, y + r * 1.32, x, (y + 124.0) / 2.0 + 8.0],
            )
        })
        .collect();
    o.line("string", "1.1", &strings);
    for (x, y, r, colour) in balloons {
        let body = p(
            "M~ ~C~ ~ ~ ~ ~ ~C~ ~ ~ ~ ~ ~zM~ ~l~ ~h~z",
            &[
                x,
                y - r * 1.1,
                x + r * 1.3,
                y - r * 1.1,
                x + r * 1.1,
                y + r * 0.7,
                x,
                y + r * 1.15,
                x - r * 1.1,
                y + r * 0.7,
                x - r * 1.3,
                y - r * 1.1,
                x,
                y - r * 1.1,
                x,
                y + r * 1.1,
                r * 0.2,
                r * 0.24,
                -r * 0.4,
            ],
        );
        o.fill(&format!("balloon-{colour}"), &body);
    }
    let shine: String = balloons
        .iter()
        .map(|&(x, y, r, _)| {
            p(
                "M~ ~q0 ~ ~ ~",
                &[x - r * 0.5, y - r * 0.2, -r * 0.4, r * 0.3, -r * 0.5],
            )
        })
        .collect();
    o.line_at("shine", "2", ".7", &shine);
    pinwheel(o, 148.0, 62.0, 27.0, (140.0, 124.0));
    pinwheel(o, 200.0, 90.0, 17.0, (204.0, 124.0));
}

// ----------------------------------------------------- Halloween (31/10)

/// A round pumpkin with ribs and a stem, and a smiling lantern face.
fn pumpkin(o: &mut Art, x: f64, y: f64, r: f64, face: bool) {
    let rib = |dx: f64, rx: f64| {
        p(
            "M~ ~a~ ~ 0 1 0 ~ 0a~ ~ 0 1 0 ~ 0z",
            &[
                x + dx - rx,
                y,
                rx,
                r * 0.82,
                2.0 * rx,
                rx,
                r * 0.82,
                -2.0 * rx,
            ],
        )
    };
    o.line(
        "leaf",
        &f((r * 0.18).max(2.0)),
        &p(
            "M~ ~q0 ~ ~ ~",
            &[x, y - r * 0.78, -r * 0.3, r * 0.28, -r * 0.38],
        ),
    );
    o.add(format!(
        r#"<g fill="$pumpkin" stroke="$pumpkin-line" stroke-width="1.2"><path d="{}{}"/><path d="{}"/></g>"#,
        rib(-r * 0.52, r * 0.5),
        rib(r * 0.52, r * 0.5),
        rib(0.0, r * 0.55)
    ));
    if !face {
        return;
    }
    let eye = |at: f64| {
        p(
            "M~ ~l~ ~l~ ~z",
            &[at, y - r * 0.05, r * 0.2, -r * 0.32, r * 0.2, r * 0.32],
        )
    };
    let mouth = p(
        "M~ ~q~ ~ ~ 0q~ ~ ~ ~t~ ~z",
        &[
            x - r * 0.6,
            y + r * 0.18,
            r * 0.6,
            r * 0.28,
            r * 1.2,
            -r * 0.22,
            r * 0.46,
            -r * 0.6,
            r * 0.46,
            -r * 0.6,
            -r * 0.46,
        ],
    );
    let face = eye(x - r * 0.55) + &eye(x + r * 0.15) + &mouth;
    o.both("pumpkin-glow", "pumpkin-line", ".8", &face);
}

/// A bat seen from the front, 52 `s` wide.
fn bat(x: f64, y: f64, s: f64) -> String {
    let half = [
        (3.0, -5.0),
        (4.0, -9.0),
        (6.0, -5.0),
        (12.0, -8.0),
        (19.0, -9.0),
        (26.0, -3.0),
        (20.0, -2.0),
        (17.0, 3.0),
        (12.0, 0.0),
        (7.0, 4.0),
    ];
    let middle = [(0.0, -4.0)];
    let foot = [(0.0, 9.0)];
    let mirrored = half.iter().rev().map(|(a, b)| (-a, *b));
    let pts: Vec<Point> = (middle.iter().chain(&half).chain(&foot).copied())
        .chain(mirrored)
        .map(|(a, b)| (x + a * s, y + b * s))
        .collect();
    outline(&pts)
}

fn halloween_hang(o: &mut Art) {
    o.string("bat", "1.3");
    let at = [0.14, 0.32, 0.5, 0.68, 0.86].map(on_string);
    let strings: String = at.iter().map(|(x, y)| p("M~ ~v9", &[*x, *y])).collect();
    o.line("bat", "1.2", &strings);
    for (i, r) in [(0, 10.0), (2, 12.0), (4, 10.0)] {
        pumpkin(o, at[i].0, at[i].1 + 20.0, r, true);
    }
    let bats = bat(at[1].0, at[1].1 + 14.0, 0.62) + &bat(at[3].0, at[3].1 + 14.0, 0.62);
    o.fill("bat", &bats);
}

fn halloween_corner(o: &mut Art) {
    // a bare branch from the corner with a bat over it, two lantern pumpkins
    // on the ground
    o.line("wood", "3.6", "M-4 74C16 60 30 46 44 18");
    o.line(
        "wood",
        "2.2",
        "M16 59C34 54 48 52 64 40M32 40C28 30 20 24 14 12M48 50q10 0 16 8",
    );
    let bats = bat(128.0, 26.0, 1.05) + &bat(206.0, 54.0, 0.7) + &bat(86.0, 14.0, 0.55);
    o.fill("bat", &bats);
    pumpkin(o, 62.0, 92.0, 28.0, true);
    pumpkin(o, 122.0, 102.0, 18.0, true);
    pumpkin(o, 160.0, 109.0, 11.0, false);
}

// ------------------------------------------------ rain and the moon ring

/// A pattern tile that fills any box at a constant size.
fn rain() -> String {
    let mut rnd = Random::new(11);
    let mut lines = String::new();
    for _ in 0..14 {
        let (x, y) = (rnd.uniform(0.0, 180.0), rnd.uniform(0.0, 180.0));
        let len = rnd.uniform(12.0, 24.0);
        let mut drop = |x: f64, y: f64| lines += &p("M~ ~l~ ~", &[x, y, -len * 0.28, len]);
        drop(x, y);
        // wrap copies so the tile seams vanish
        if y + len > 180.0 {
            drop(x, y - 180.0);
        }
        if x - len * 0.28 < 0.0 {
            drop(x + 180.0, y);
        }
    }
    format!(
        r##"<svg {HEAD} width="100%" height="100%">
<defs><pattern id="qd-rain" width="180" height="180" patternUnits="userSpaceOnUse"><path fill="none" stroke="$rain" stroke-width="1.3" stroke-linecap="round" opacity=".5" d="{lines}"/></pattern></defs>
<rect id="deco-rain" width="100%" height="100%" fill="url(#qd-rain)"/>
</svg>
"##
    )
}

/// The Trung thu ring around the moon: a scalloped edge like a bánh nướng
/// mould, a dotted ring, a soft gradient band.
fn moon_ring() -> String {
    let dotted: String = (0..24)
        .map(|i| {
            let a = (f64::from(i) * 15.0 + 7.5).to_radians();
            dot(45.0 * a.cos(), 45.0 * a.sin())
        })
        .collect();
    format!(
        r##"<svg {HEAD} viewBox="-50 -50 100 100">
<defs>
<radialGradient id="qd-ttglow"><stop offset=".5" stop-color="$glow" stop-opacity="0"/><stop offset=".74" stop-color="$glow" stop-opacity=".22"/><stop offset="1" stop-color="$glow" stop-opacity="0"/></radialGradient>
<symbol id="trungthu-ring" viewBox="-50 -50 100 100"><circle r="50" fill="url(#qd-ttglow)"/><path fill="none" stroke="$gold" stroke-width="1.2" opacity=".55" d="{}"/><path fill="none" stroke="$gold" stroke-width="1.8" stroke-linecap="round" opacity=".5" d="{dotted}"/></symbol>
</defs>
<use href="#trungthu-ring" x="-50" y="-50" width="100" height="100"/>
</svg>
"##,
        scallops(0.0, 0.0, 38.0, 38.0, 16, "7.6")
    )
}
