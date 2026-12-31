# qplat-astro

Pure calendar and sun arithmetic for QHome apps: Vietnamese lunar dates,
can chi, the 24 solar terms, sunrise and sunset, moon phase. No I/O, no
dependencies, no `unsafe`. Valid range: Gregorian years 1900 to 2100.

## API

| Item | What it gives |
|---|---|
| `SolarDate` | Gregorian date; `new(y, m, d)`, `from_jdn`, `jdn`, `weekday`, `add_days` |
| `LocalTime::from_unix(secs, offset_min)` | local date and time of an instant |
| `lunar::lunar_from_solar(date, offset_min)` | `LunarDate { year, month, day, leap }` |
| `lunar::solar_from_lunar(lunar, offset_min)` | the Gregorian date, `None` for a day or leap month that does not exist |
| `lunar::month_grid(year, month, offset_min)` | one `GridDay { solar, lunar, term }` per day of a Gregorian month |
| `lunar::tet(year, offset_min)` | the Gregorian date of 1 Giêng of the lunar year that starts in that Gregorian year |
| `lunar::leap_month(year, offset_min)`, `lunar::lunar_month_days(…)` | the leap month of a lunar year; 29 or 30 |
| `canchi::{year_stem_branch, month_stem_branch, day_stem_branch}` | `StemBranch { stem, branch }`, `name_vi()` such as "Bính Ngọ" |
| `canchi::auspicious_hours(branch)`, `Branch::hours()` | the six auspicious double hours (giờ hoàng đạo) of a day, from Tý on; a double hour as clock hours (Tý: 23 to 1) |
| `terms::SolarTerm` | the 24 terms in calendar order, `key()` (ASCII, for Fluent), `name_vi()`, `longitude()` |
| `terms::{solar_term_on, solar_term_of, solar_term_date}` | term that starts on a day, term in force on a day, start day of a term |
| `sun::sun_times(date, lat, lon, offset_min)` | sunrise, solar noon, sunset as seconds after local midnight (`None` for polar day or night) |
| `moon::moon_phase(unix, offset_min)` | age, illuminated fraction, one of eight phase names |
| `moon::next_principal_phase(unix)`, `moon::principal_phases_between(from, to)` | new moon, first quarter, full moon, last quarter, to the second |

`VN_OFFSET_MIN = 420` (UTC+7) and `HCMC = (10.7769, 106.7009)` are provided.

## Method (written for this crate, in our own words)

### Lunar calendar rules

1. Every civil day is counted in local time at the given offset. Vietnam uses
   UTC+7; China uses UTC+8, which is why the two calendars sometimes differ.
2. A lunar month starts on the local day that contains the instant of a new
   moon (conjunction) and ends the day before the next such day. A month has
   29 or 30 days.
3. The month whose days contain the local day of the December solstice (sun at
   270°) is month 11.
4. Between one month 11 and the next there are 12 or 13 new moons. With 13,
   one month is a leap month: the first month after the first month 11 whose
   days contain no principal solar term (sun at a multiple of 30°). It takes
   the number of the month before it and the flag "leap".
5. The lunar year starts with month 1 (tháng Giêng), the second month after
   month 11 (third if month 11 or 12 is followed by a leap month).

### Astronomy

- Julian day number of a Gregorian date: the standard integer formula.
- New moons and the other principal phases: mean phase plus the periodic
  corrections and the fourteen planetary arguments of Meeus, chapter 49.
  Result in dynamical time; converted to UT with ΔT (below).
- Sun's apparent longitude: geometric mean longitude, mean anomaly, equation of
  the centre, then the nutation and aberration correction (Meeus, chapter 25,
  lower-accuracy method, about 0.01°). A solar term starts on the local day in
  which the longitude crosses its multiple of 15°. Principal terms are the
  multiples of 30°.
- ΔT: the polynomial expressions of Espenak and Meeus for 1860 to 2150.
- Sunrise and sunset: iterate on the event time; each step takes the sun's
  right ascension and declination, Greenwich mean sidereal time (Meeus,
  chapter 12) and the hour angle at which the sun's centre is 0.8333° below the
  horizon (refraction 34′ plus the semi-diameter 16′; Meeus, chapter 15).
- Moon phase: illuminated fraction from the phase angle of Meeus chapter 48
  (lower-accuracy form, from the elongation and the mean anomalies of chapter
  47); the name comes from the principal phases around the instant: the
  principal name on the local day it occurs, otherwise crescent or gibbous.

### Can chi

- Year (lunar year `y`): stem `(y + 6) mod 10`, branch `(y + 8) mod 12`
  (1984 = Giáp Tý).
- Month, as the Vietnamese almanac counts it, by lunar month: month 1 is a Dần
  month; the stem of month 1 follows the year stem (Giáp or Kỷ year → Bính Dần,
  Ất or Canh → Mậu Dần, Bính or Tân → Canh Dần, Đinh or Nhâm → Nhâm Dần, Mậu or
  Quý → Giáp Dần), then each month advances one stem and one branch. A leap
  month carries the can chi of the month it repeats. (A second convention
  counts months from the solar terms, a new month at each Lập xuân, Kinh
  trập, …; ARCHITECTURE-D0 does not ask for it, so it is not implemented.)
- Day: from the Julian day number, stem `(jdn + 9) mod 10`, branch
  `(jdn + 1) mod 12` (17/12/2026 = Ất Sửu).

## Accuracy and known limits

- Compared over 1900–2100 with the same rules computed from PyEphem: every
  lunar month start, number and leap flag agrees at UTC+7 except one: the new
  moon of 8/7/1967 falls 3 s after local midnight (PyEphem 17:00:03 UT), and
  the Meeus series puts it a few seconds before, so the crate starts that
  month on 7/7/1967. At UTC+8 the same comparison also agrees.
- Solar-term days: 10 of the 4,824 terms in 1900–2100 fall within about 15
  minutes of local midnight and land one day off (the lower-accuracy solar
  longitude is good to about 0.01°). None changes a month 11 or a leap month.
- Sunrise and sunset for Ho Chi Minh City are within 5 s of PyEphem over the
  whole range.
- Northern Vietnam counted the lunar calendar at UTC+8 until 1967 (hence Tết
  Mậu Thân on 29/1/1968 in the North and 30/1/1968 at UTC+8); the caller
  chooses the offset. qdash uses UTC+7, and UTC+8 only for Tết before 1968 in
  the table of birth years (`views/account.rs`).
- ICU gives 7/2/2027 for Tết; this crate gives 6/2/2027 at both UTC+7 and
  UTC+8 (the new moon is at 15:56 UTC on 6/2/2027), so ICU's date is not a
  time-zone effect as RQ-10 inferred.

## Sources (clean room; no code was read or copied)

| Source | Used for | Licence / status |
|---|---|---|
| Jean Meeus, *Astronomical Algorithms*, 2nd ed., Willmann-Bell, 1998 (ch. 7, 12, 15, 22, 25, 47, 48, 49) | Julian day, sidereal time, rise and set, solar longitude, moon phases | published formulas (facts and methods; the book's text is not copied) |
| Hồ Ngọc Đức, "Computing the Vietnamese lunar calendar", <https://www.informatik.uni-leipzig.de/~duc/amlich/calrules_en.html> | the rules above (UTC+7, month 11, leap month); not reachable from the build container, rules taken from ARCHITECTURE-D0 § 4.5 and RQ-03, which describe it | method description only; its program code is under a non-commercial licence and was not opened |
| F. Espenak and J. Meeus, "Polynomial expressions for Delta T", NASA Eclipse Web Site, <https://eclipse.gsfc.nasa.gov/SEhelp/deltatpoly2004.html> | ΔT | US government work, public domain |
| US Naval Observatory, "Phases of the Moon 2026", <https://aa.usno.navy.mil/calculated/moon/phases?year=2026> | test vectors (moon phases) | US government work, public domain |
| Owner's public holiday calendar `qhome-holidays.ics` (2025–2035), published by the old home page until release 1.4.0 | test vectors (lunar holidays) | owner's data |
| Public Vietnamese calendars and news pages cited in `tests/vectors.rs` | test vectors (Tết dates, leap months) | facts |

Checks during development (not shipped, not a dependency): PyEphem 4.2.1
(<https://rhodesmill.org/pyephem/>, MIT) was used as an independent oracle in a
scratch directory to compare new-moon and solar-term days and sunrise times;
only its numeric output was compared.
