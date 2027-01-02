//! Writes the paths of a drawing as short as they can be: whole units (one is
//! under a pixel on the page), relative numbers, no letter that repeats, no
//! space that is not needed. The rounding never adds up: every point is
//! rounded from its own place, not from the one before it.

/// `svg` with every `d="…"` written short.
pub fn tidy(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len() / 2);
    let mut rest = svg;
    while let Some(at) = rest.find(" d=\"") {
        let (head, tail) = rest.split_at(at + 4);
        out.push_str(head);
        let end = tail.find('"').expect("a closed d attribute");
        // a fill closes its shape by itself; a line needs the z
        let tag = &head[head.rfind('<').unwrap_or(0)..];
        out.push_str(&path(&tail[..end], tag.contains("stroke")));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// The numbers and letters of a path. Flags of an arc are numbers of one
/// digit here: the drawings write them apart.
fn read(d: &str) -> Vec<(char, Vec<f64>)> {
    let mut out: Vec<(char, Vec<f64>)> = Vec::new();
    let mut number = String::new();
    let close = |number: &mut String, out: &mut Vec<(char, Vec<f64>)>| {
        if !number.is_empty() {
            let v = number.parse().expect("a number in a path");
            out.last_mut().expect("a letter first").1.push(v);
            number.clear();
        }
    };
    for c in d.chars() {
        match c {
            '0'..='9' => number.push(c),
            '.' => {
                if number.contains('.') {
                    close(&mut number, &mut out);
                }
                number.push(c);
            }
            '-' => {
                close(&mut number, &mut out);
                number.push(c);
            }
            ' ' | ',' => close(&mut number, &mut out),
            _ => {
                close(&mut number, &mut out);
                out.push((c, Vec::new()));
            }
        }
    }
    close(&mut number, &mut out);
    out
}

/// Numbers one after the other, with a space only where two would join.
fn join(numbers: &[i64]) -> String {
    let mut out = String::new();
    for v in numbers {
        if !out.is_empty() && *v >= 0 {
            out.push(' ');
        }
        out.push_str(&v.to_string());
    }
    out
}

fn path(d: &str, close: bool) -> String {
    let whole = |v: f64| v.round() as i64;
    let mut out = String::new();
    // the pen as the numbers say it and as the written path has it, and the
    // start of the shape both ways
    let (mut pen, mut start) = ((0.0, 0.0), (0.0, 0.0));
    let (mut at, mut from) = ((0_i64, 0_i64), (0_i64, 0_i64));
    let mut last = ' ';
    // the last curve's handle, which a T mirrors
    let mut handle = (0.0, 0.0);
    for (letter, numbers) in read(d) {
        let up = letter.to_ascii_uppercase();
        if up == 'Z' {
            pen = start;
            if close {
                out.push('z');
                (at, last) = (from, 'z');
            }
            continue;
        }
        let size = match up {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'Q' => 4,
            'C' => 6,
            'A' => 7,
            _ => panic!("no command {letter} in a path"),
        };
        assert!(
            !numbers.is_empty() && numbers.len() % size == 0,
            "{letter} in {d}"
        );
        for (i, n) in numbers.chunks(size).enumerate() {
            let o = if letter.is_ascii_lowercase() {
                pen
            } else {
                (0.0, 0.0)
            };
            // the points of the command, in place
            let points: Vec<(f64, f64)> = match up {
                'H' => vec![(o.0 + n[0], pen.1)],
                'V' => vec![(pen.0, o.1 + n[0])],
                'T' => vec![
                    (2.0 * pen.0 - handle.0, 2.0 * pen.1 - handle.1),
                    (o.0 + n[0], o.1 + n[1]),
                ],
                _ => n[if up == 'A' { 5 } else { 0 }..]
                    .chunks(2)
                    .map(|c| (o.0 + c[0], o.1 + c[1]))
                    .collect(),
            };
            pen = points[points.len() - 1];
            let to = (whole(pen.0), whole(pen.1));
            let (x, y) = (to.0 - at.0, to.1 - at.1);
            let (c, v) = match up {
                'M' if i == 0 => {
                    start = pen;
                    from = to;
                    // the first one is absolute, whatever its letter
                    ('m', vec![x, y])
                }
                'A' => {
                    let mut v: Vec<i64> = n[..5].iter().map(|v| whole(*v)).collect();
                    v.extend([x, y]);
                    ('a', v)
                }
                'Q' | 'T' | 'C' => {
                    handle = points[points.len() - 2];
                    let v = points
                        .iter()
                        .flat_map(|p| [whole(p.0) - at.0, whole(p.1) - at.1])
                        .collect();
                    (if up == 'C' { 'c' } else { 'q' }, v)
                }
                // a dot is a line of no length
                _ if y == 0 => ('h', vec![x]),
                _ if x == 0 => ('v', vec![y]),
                _ => ('l', vec![x, y]),
            };
            let body = join(&v);
            if c != last || c == 'm' {
                out.push(c);
            } else if !body.starts_with('-') {
                out.push(' ');
            }
            out.push_str(&body);
            (last, at) = (c, to);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_written_short_and_stays_in_place() {
        for (long, short) in [
            ("M10 20L30 20L30 45.4z", "m10 20h20v25z"),
            ("M0 0Q5 5 10 0Q15 -5 20 0", "m0 0q5 5 10 0 5-5 10 0"),
            ("M100 100a2.5 2.5 0 1 0 5 0", "m100 100a3 3 0 1 0 5 0"),
            ("M1 1h0M5 1h0", "m1 1h0m4 0h0"),
            ("M10 10L20 10zL12 12", "m10 10h10zl2 2"),
            ("M0 0Q2 -4 5 0T10 0", "m0 0q2-4 5 0 3 4 5 0"),
        ] {
            assert_eq!(path(long, true), short, "{long}");
        }
        assert_eq!(path("M0 0h4v4zM9 9h1", false), "m0 0h4v4m5 5h1");
        // a third of a unit ten times is 3, not ten thirds rounded to none
        let steps = "l0.33 2".repeat(10);
        let end: f64 = read(&path(&format!("M0 0{steps}"), true))
            .iter()
            .filter(|c| c.0 == 'l')
            .flat_map(|c| c.1.chunks(2).map(|p| p[0]).collect::<Vec<_>>())
            .sum();
        assert!((end - 3.0).abs() < 1e-9, "{end}");
    }

    #[test]
    fn a_fill_needs_no_z() {
        assert_eq!(
            tidy(r#"<path fill="a" d="M0 0h4v4z"/><path stroke="a" d="M0 0h4v4z"/>"#),
            r#"<path fill="a" d="m0 0h4v4"/><path stroke="a" d="m0 0h4v4z"/>"#
        );
    }
}
