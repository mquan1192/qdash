//! A small reader for the holiday calendar (RFC 5545 subset, R1-PAYLOADS
//! § 3): CRLF or LF lines, unfolding, `VEVENT`s with all-day `DTSTART` /
//! `DTEND`, `UID`, `SUMMARY` (text escapes), `CATEGORIES`. No `RRULE`, no
//! time zones; an event with a time of day is skipped. Hand-written, no
//! dependency. Task R1-04 builds it.

use jiff::civil::Date;

use crate::http::{ErrorKind, FetchError};

/// One all-day event as written in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub uid: String,
    pub start: Date,
    /// `DTEND`: exclusive.
    pub end: Date,
    /// Unescaped.
    pub summary: String,
    pub categories: Vec<String>,
}

/// The events of a calendar body; `parse` when it is not a `VCALENDAR`
/// (stub until R1-04).
pub fn parse(_body: &str) -> Result<Vec<Event>, FetchError> {
    Err(FetchError::new(
        ErrorKind::Parse,
        "ICS reader not built yet",
    ))
}
