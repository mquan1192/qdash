//! What lives and stands in the yard of the night scene: the car, the
//! motorcycle, the dog, the chickens and their coop, each with its foot at y
//! 0. They follow the shapes the owner named (a boxy off-road car, a tall
//! boxer motorcycle); no maker's badge or name is drawn.

use super::brush::{d, disc, fill, line, rect};

/// A wheel with six spokes: middle x, radius.
fn wheel(x: f64, r: f64) -> String {
    let spokes: String = (0..6)
        .map(|i| {
            let a = std::f64::consts::PI * f64::from(i) / 3.0 + 0.3;
            d!(
                "M{} {}L{} {}",
                x,
                -r,
                x + a.cos() * r * 0.6,
                -r + a.sin() * r * 0.6
            )
        })
        .collect();
    fill("$tyre", "", &disc(x, -r, r))
        + &fill("$rim", "", &disc(x, -r, r * 0.64))
        + &fill("$tyre", r#"opacity=".75""#, &disc(x, -r, r * 0.54))
        + &line("$rim", r * 0.15, "", &spokes)
        + &fill("$rim", "", &disc(x, -r, r * 0.14))
}

/// A boxy off-road car from the side, its nose to the left; 1 unit is 1 cm.
pub fn car() -> String {
    // the body, the dark roof and the glass
    fill("$car", "", "M6 -60L3 -106Q3 -118 14 -119L160 -128L198 -179Q203 -185 214 -185L446 -185Q466 -184 472 -174L485 -122L491 -96V-50Q490 -40 480 -38H20Q8 -42 6 -60z")
        + &fill("$tyre", "", "M169 -128L204 -175Q208 -179 214 -179H444Q459 -179 464 -170L473 -128z")
        + &fill("url(#@cg)", "", "M184 -130L213 -170H286V-130zM294 -130V-170H372L378 -130zM387 -130L381 -170H446Q454 -170 456 -163L462 -130z")
        + &line("$carhi", 4.0, "", "M200 -179Q204 -185 214 -185H446Q466 -184 472 -174")
        + &line("$tyre", 5.0, "", "M228 -193H428M240 -185v-8M330 -185v-8M418 -185v-8")
        // the light on its shoulder, doors and handles
        + &line("$carhi", 4.0, r#"opacity=".9""#, "M8 -117L160 -126H482")
        + &line("$tyre", 2.4, r#"opacity=".7""#, "M172 -124V-52M290 -128V-44M384 -126Q372 -84 352 -78")
        + &line("$tyre", 4.0, "", "M262 -108h18M352 -108h18")
        + &line("$carsh", 6.0, r#"opacity=".7""#, "M150 -72H330")
        // arches, sill and step
        + &fill("$tyre", "", "M38 -40V-62L58 -90H128L148 -62V-38zM322 -38V-62L342 -90H414L434 -62V-40z")
        + &fill("$tyre", "", "M146 -48H324V-36H146zM434 -56H491V-46Q490 -38 480 -36H430zM6 -62H40V-38H24Q8 -42 6 -62z")
        + &line("$rim", 4.0, "", "M152 -30H318")
        // lamps, grille and mirror
        + &fill("$rim", "", "M5 -104L44 -107L40 -96L6 -92z")
        + &fill("$tail", "", "M484 -124L491 -98H474L470 -124z")
        + &line("$tyre", 3.0, "", "M7 -88V-64M13 -88V-64M19 -88V-64")
        + &fill("$tyre", "", "M160 -143h17v14h-14z")
        + &wheel(93.0, 42.0)
        + &wheel(378.0, 42.0)
}

/// A wheel with wire spokes.
fn wire_wheel(x: f64, r: f64) -> String {
    let wires: String = (0..8)
        .map(|i| {
            let a = std::f64::consts::PI * f64::from(i) / 8.0;
            let (dx, dy) = (a.cos() * r * 0.72, a.sin() * r * 0.72);
            d!("M{} {}L{} {}", x - dx, -r - dy, x + dx, -r + dy)
        })
        .collect();
    line("$rim", 1.2, "", &wires)
        + &line("$tyre", 8.5, "", &disc(x, -r, r - 4.0))
        + &line("$gold", 2.0, "", &disc(x, -r, r - 9.0))
        + &fill("$rim", "", &disc(x, -r, 6.0))
}

/// A tall touring motorcycle with side cases, its nose to the left; cm.
pub fn motorcycle() -> String {
    wire_wheel(33.0, 33.0)
        + &wire_wheel(185.0, 32.0)
        + &line("$rim", 6.0, "", "M33 -33L64 -108")
        + &line("$tyre", 9.0, "", "M120 -46L185 -32")
        + &line("$tyre", 5.0, "", "M14 -60Q34 -78 56 -58")
        // the engine and its exhaust
        + &fill("$tyre", "", "M74 -74L128 -80L140 -42L122 -26H84L70 -46z")
        + &fill("$rim", "", "M78 -62h34l5 8v14l-5 7H80l-7 -7v-15z")
        + &line("$tyre", 2.0, "", "M82 -56h28M81 -50h32M81 -44h32")
        + &line("$rim", 5.0, "", "M84 -32Q118 -22 142 -46")
        + &line("$rim", 11.0, "", "M146 -52L196 -72")
        // tank and beak, seat and case
        + &fill("$moto", "", "M6 -92L44 -112L66 -122Q96 -128 116 -112L122 -90L84 -80L62 -92L40 -96z")
        + &fill("$moto2", "", "M6 -92L44 -106L70 -100L60 -92L40 -96zM84 -112L116 -110L120 -94L92 -90z")
        + &fill("$tyre", "", "M114 -108Q130 -96 146 -102L196 -108L204 -102L196 -94H140L120 -88z")
        + &fill("$rim", "", &rect(150.0, -96.0, 46.0, 36.0))
        + &line("$tyre", 2.0, "", "M150 -84H196M162 -96v36M184 -96v36")
        // screen, bars and lamps
        + &fill("$carhi", r#"opacity=".55""#, "M44 -112L58 -152Q66 -152 70 -144L72 -122z")
        + &fill("$tyre", "", "M84 -134l14 2l-2 9l-12 -2z")
        + &line("$tyre", 4.0, "", "M66 -122L88 -130L96 -126M80 -128L78 -142")
        + &fill("$tyre", "", "M70 -148h14v8h-14z")
        + &fill("$rim", "", "M36 -112L50 -108L46 -99L34 -102z")
        + &fill("$tail", "", &rect(198.0, -106.0, 7.0, 5.0))
}

/// A village dog sitting, its tail curled.
pub fn dog() -> String {
    fill(
        "$dog",
        "",
        "M4 0H22Q23 -3 19 -4L18 -18Q22 -20 23 -24L31 -26Q33 -29 29 -31L24 -34L22 -41L18 -35Q12 -34 11 -27Q9 -20 4 -14Q0 -8 0 -3z",
    ) + &fill(
        "$dog2",
        "",
        "M14 -18Q20 -16 18 -8L17 -4H13Q12 -12 14 -18zM24 -28L31 -27Q33 -29 29 -31z",
    ) + &line("$dog", 4.0, "", "M1 -4Q-9 -5 -8 -13Q-6 -18 -2 -14")
        + &fill(
            "$tyre",
            "",
            &(disc(24.5, -30.5, 1.1) + &disc(31.3, -28.0, 1.3)),
        )
        + &line("$sail", 2.4, "", "M14 -21Q17 -18 21 -20")
        + &line(
            "$win",
            1.0,
            r#"opacity=".5""#,
            "M18 -35Q12 -34 11 -27Q9 -20 4 -14",
        )
}

pub fn rooster() -> String {
    fill(
        "$hen1",
        "",
        "M4 -10Q-10 -12 -9 -24Q-4 -20 2 -17Q-7 -22 -5 -29Q2 -24 7 -17Q12 -17 14 -24Q14 -31 19 -31L24 -28L20 -26Q21 -12 12 -7Q6 -6 4 -10z",
    ) + &fill(
        "$leaf2",
        "",
        "M-9 -24Q-4 -20 2 -17Q-7 -22 -5 -29Q2 -24 7 -17L5 -11Q-8 -12 -9 -24z",
    ) + &fill(
        "$comb",
        "",
        "M14 -30Q13 -35 16 -33Q17 -37 19 -33Q22 -35 21 -30zM20 -26q3 1 1 4q-3 0 -3 -3z",
    ) + &line("$beak", 1.4, "", "M10 -7V0h3M14 -8V0h3")
        + &fill("$beak", "", "M22 -29l4 1.5l-4 1z")
}

pub fn hen() -> String {
    fill(
        "$hen2",
        "",
        "M0 -18Q2 -12 8 -13Q11 -14 12 -20Q13 -25 17 -24L21 -21.5L18 -19Q19 -7 10 -5Q0 -5 0 -18z",
    ) + &fill(
        "$comb",
        "",
        "M14 -24q1 -4 3 -2q2 -1 2 3zM18 -19q2 1 1 3q-2 0 -2 -2z",
    ) + &fill("$beak", "", "M20 -22l3 1.2l-3 1z")
        + &line("$beak", 1.3, "", "M8 -5V0h3M12 -5V0h3")
}

pub fn chick() -> String {
    fill("$fly", "", &(disc(4.0, -4.0, 3.4) + &disc(7.5, -7.5, 2.3)))
        + &fill("$beak", "", "M9.5 -8l2.2 .8l-2.2 .8z")
        + &line("$beak", 0.9, "", "M3.5 -1V0M5.5 -1V0")
}

/// The coop, its door open on a lit room.
pub fn coop() -> String {
    fill("$thatch", "", "M0 -20h34v16h-34z")
        + &fill("$tl1", "", "M-5 -18L6 -33H29L39 -18z")
        + &line("$tl3", 1.5, "", "M6 -33H29")
        + &fill("url(#@wi)", "", "M5 -4v-9a5 5 0 0 1 10 0v9z")
        + &line(
            "$wood",
            1.5,
            "",
            "M3 -4V1M31 -4V1M19 -16v10M23 -16v10M27 -16v10M19 -11h11",
        )
        + &line("$stone", 2.0, "", "M10 -4L2 2")
}
