//! A small reader for the holiday calendar (RFC 5545 subset, R1-PAYLOADS
//! § 3): CRLF or LF lines, unfolding, `VEVENT`s with all-day `DTSTART` /
//! `DTEND` (or `DURATION` in days or weeks), `UID`, `SUMMARY` (text
//! escapes), `CATEGORIES`. No `RRULE`, no time zones: an event with a time of
//! day is skipped, and so is one without a `UID`, a `SUMMARY` or a valid
//! start. Hand-written, no dependency.
//!
//! The body must be one `VCALENDAR` with `VERSION:2.0`; anything else is a
//! `parse` error. Lines after `END:VCALENDAR` are ignored.

use jiff::civil::Date;

use crate::http::{ErrorKind, FetchError};

/// One all-day event as written in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub uid: String,
    pub start: Date,
    /// `DTEND`: exclusive (the day after `start` when the file gives none).
    pub end: Date,
    /// Unescaped.
    pub summary: String,
    /// Unescaped, in file order, from every `CATEGORIES` line.
    pub categories: Vec<String>,
}

/// The events of one calendar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Calendar {
    pub events: Vec<Event>,
    /// `VEVENT`s left out: a time of day, or no usable `UID`, start or
    /// `SUMMARY`.
    pub skipped: usize,
}

fn parse_err(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Parse, detail)
}

/// Reads a calendar body (bytes, so that a line folded inside a UTF-8
/// character still reads); `parse` when it is not a `VCALENDAR`.
pub fn parse(body: impl AsRef<[u8]>) -> Result<Calendar, FetchError> {
    let text = unfold(body.as_ref())?;
    let mut lines = text.lines().map(|l| l.strip_suffix('\r').unwrap_or(l));
    // The first non-blank line opens the calendar.
    let first = lines.by_ref().find(|l| !l.trim().is_empty());
    if !first.is_some_and(|l| l.trim_end().eq_ignore_ascii_case("BEGIN:VCALENDAR")) {
        return Err(parse_err("not an iCalendar body (no BEGIN:VCALENDAR)"));
    }
    let mut stack: Vec<String> = vec!["VCALENDAR".to_owned()];
    let mut version: Option<String> = None;
    let mut cal = Calendar::default();
    let mut event: Option<Draft> = None;
    let mut closed = false;
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let prop = Property::split(line)
            .ok_or_else(|| parse_err(format!("not a content line: {:.40}", line)))?;
        match prop.name.as_str() {
            "BEGIN" => {
                let name = prop.value.trim().to_ascii_uppercase();
                if name == "VEVENT" && stack.len() == 1 {
                    event = Some(Draft::default());
                }
                stack.push(name);
            }
            "END" => {
                let name = prop.value.trim().to_ascii_uppercase();
                if stack.last() != Some(&name) {
                    return Err(parse_err(format!(
                        "END:{name} does not close the open block"
                    )));
                }
                stack.pop();
                if name == "VEVENT" && stack.len() == 1 {
                    match event.take().and_then(Draft::finish) {
                        Some(e) => cal.events.push(e),
                        None => cal.skipped += 1,
                    }
                }
                if stack.is_empty() {
                    closed = true;
                    break;
                }
            }
            _ if stack.len() == 1 => {
                if prop.name == "VERSION" {
                    version = Some(prop.value.trim().to_owned());
                }
            }
            _ if stack.len() == 2 && stack[1] == "VEVENT" => {
                if let Some(e) = event.as_mut() {
                    e.take(prop);
                }
            }
            // Properties of nested blocks (VALARM, VTIMEZONE, …).
            _ => {}
        }
    }
    if !closed {
        return Err(parse_err("calendar is cut short (no END:VCALENDAR)"));
    }
    match version.as_deref() {
        Some("2.0") => Ok(cal),
        Some(v) => Err(parse_err(format!("VERSION {v:.10} is not 2.0"))),
        None => Err(parse_err("no VERSION")),
    }
}

/// Joins folded lines (a line break followed by one space or tab) and
/// decodes UTF-8.
fn unfold(body: &[u8]) -> Result<String, FetchError> {
    let body = body.strip_prefix(b"\xef\xbb\xbf").unwrap_or(body);
    let mut out = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        let crlf = body[i] == b'\r' && body.get(i + 1) == Some(&b'\n');
        let brk = if crlf {
            2
        } else if body[i] == b'\n' {
            1
        } else {
            0
        };
        if brk > 0 && matches!(body.get(i + brk), Some(b' ' | b'\t')) {
            i += brk + 1;
            continue;
        }
        out.push(body[i]);
        i += 1;
    }
    String::from_utf8(out).map_err(|_| parse_err("calendar is not UTF-8"))
}

/// One content line: `NAME;PARAM=V;…:value`.
struct Property {
    /// Upper case.
    name: String,
    /// `(NAME, value)`, names upper case, quotes removed.
    params: Vec<(String, String)>,
    value: String,
}

impl Property {
    fn split(line: &str) -> Option<Self> {
        let end_name = line.find([';', ':'])?;
        let name = line[..end_name].trim().to_ascii_uppercase();
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return None;
        }
        let mut params = Vec::new();
        let mut rest = &line[end_name..];
        while let Some(after) = rest.strip_prefix(';') {
            // A parameter runs to the next `;` or `:` outside double quotes.
            let mut quoted = false;
            let stop = after.char_indices().find_map(|(i, c)| match c {
                '"' => {
                    quoted = !quoted;
                    None
                }
                ';' | ':' if !quoted => Some(i),
                _ => None,
            })?;
            let (k, v) = after[..stop]
                .split_once('=')
                .unwrap_or((&after[..stop], ""));
            params.push((
                k.trim().to_ascii_uppercase(),
                v.trim().trim_matches('"').to_owned(),
            ));
            rest = &after[stop..];
        }
        let value = rest.strip_prefix(':')?.to_owned();
        Some(Self {
            name,
            params,
            value,
        })
    }

    fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

/// A `DTSTART` / `DTEND` value.
enum When {
    Day(Date),
    /// A date with a time of day: the event is skipped.
    Timed,
    Bad,
}

fn when(prop: &Property) -> When {
    let v = prop.value.trim();
    let timed = v.contains('T')
        || prop
            .param("VALUE")
            .is_some_and(|p| p.eq_ignore_ascii_case("DATE-TIME"));
    if timed {
        return When::Timed;
    }
    match date8(v) {
        Some(d) => When::Day(d),
        None => When::Bad,
    }
}

/// `YYYYMMDD`.
pub(crate) fn date8(s: &str) -> Option<Date> {
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let y: i16 = s[..4].parse().ok()?;
    let m: i8 = s[4..6].parse().ok()?;
    let d: i8 = s[6..].parse().ok()?;
    Date::new(y, m, d).ok()
}

/// `DURATION` in whole days or weeks (`P3D`, `P1W`); other forms, and a
/// count that overflows, `None`. Taken apart by its last character, so a
/// value that ends inside a multi-byte character is just not a duration.
fn duration_days(s: &str) -> Option<i64> {
    let s = s.trim();
    let body = s.strip_prefix('+').unwrap_or(s).strip_prefix('P')?;
    if let Some(n) = body.strip_suffix('D') {
        n.parse().ok()
    } else {
        n_weeks(body.strip_suffix('W')?)
    }
}

fn n_weeks(n: &str) -> Option<i64> {
    n.parse::<i64>().ok()?.checked_mul(7)
}

/// Undoes the TEXT escapes `\\`, `\;`, `\,`, `\n` / `\N`.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => out.push('\n'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// Splits a list value at commas that are not escaped, then unescapes.
fn split_list(s: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                cur.push(c);
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            ',' => items.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    items.push(cur);
    items
        .iter()
        .map(|i| unescape(i.trim()))
        .filter(|i| !i.is_empty())
        .collect()
}

#[derive(Default)]
struct Draft {
    uid: Option<String>,
    start: Option<When>,
    end: Option<When>,
    duration: Option<Option<i64>>,
    summary: Option<String>,
    categories: Vec<String>,
}

impl Draft {
    fn take(&mut self, prop: Property) {
        match prop.name.as_str() {
            "UID" => self.uid = Some(prop.value.trim().to_owned()),
            "DTSTART" => self.start = Some(when(&prop)),
            "DTEND" => self.end = Some(when(&prop)),
            "DURATION" => self.duration = Some(duration_days(&prop.value)),
            "SUMMARY" => self.summary = Some(unescape(&prop.value)),
            "CATEGORIES" => self.categories.extend(split_list(&prop.value)),
            _ => {}
        }
    }

    fn finish(self) -> Option<Event> {
        let uid = self.uid.filter(|u| !u.is_empty())?;
        let summary = self.summary?;
        let When::Day(start) = self.start? else {
            return None;
        };
        let end = match (self.end, self.duration) {
            (Some(When::Day(end)), _) => end,
            (Some(_), _) => return None,
            // `try_days`: a count outside jiff's span range is skipped, not a panic.
            (None, Some(Some(days))) => start
                .checked_add(jiff::Span::new().try_days(days).ok()?)
                .ok()?,
            (None, Some(None)) => return None,
            (None, None) => start.tomorrow().ok()?,
        };
        Some(Event {
            uid,
            start,
            end,
            summary,
            categories: self.categories,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_lines_split_with_quoted_parameters() {
        let p = Property::split(r#"DTSTART;VALUE=DATE;X-A="a:b;c":20270206"#).unwrap();
        assert_eq!(p.name, "DTSTART");
        assert_eq!(p.param("VALUE"), Some("DATE"));
        assert_eq!(p.param("X-A"), Some("a:b;c"));
        assert_eq!(p.value, "20270206");
        assert!(Property::split("no colon here").is_none());
        assert!(Property::split(":value").is_none());
    }

    #[test]
    fn durations_in_days_and_weeks() {
        assert_eq!(duration_days("P3D"), Some(3));
        assert_eq!(duration_days("P1W"), Some(7));
        assert_eq!(duration_days("PT1H"), None);
        assert_eq!(duration_days("P"), None);
    }

    /// R1-21 M1 (a), (b), (c): each of these used to panic.
    #[test]
    fn odd_durations_are_refused_not_a_panic() {
        assert_eq!(duration_days("P1é"), None);
        assert_eq!(duration_days("Pé"), None);
        assert_eq!(duration_days("P9223372036854775807W"), None);
        assert_eq!(duration_days("P99999999D"), Some(99_999_999));
        let event = |dur: &str| {
            let body = format!(
                "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a\r\n\
                 DTSTART;VALUE=DATE:20270206\r\nDURATION:{dur}\r\nSUMMARY:x\r\n\
                 END:VEVENT\r\nEND:VCALENDAR\r\n"
            );
            parse(body).unwrap()
        };
        for dur in [
            "P1é",
            "P99999999D",
            "P-99999999D",
            "P9223372036854775807W",
            "P9223372036854775807D",
            "P-9223372036854775808D",
        ] {
            let cal = event(dur);
            assert_eq!((cal.events.len(), cal.skipped), (0, 1), "{dur}");
        }
        assert_eq!(event("P2D").events.len(), 1);
    }
}
