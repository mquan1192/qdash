# qdash UI strings, English (complete, never a stub): rain.ftl.
# Rain card (B3, B3a): six-hour sentence, days, hourly bars, Windy frame.
# Owner: R1-11. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/rain.ftl.

# $place: "Ho Chi Minh City".
rain-title = Rain forecast, { $place }
rain-about = Rain for the next 6 hours, 3 days and by hour, from Open-Meteo. Windy map, ECMWF model.
# The six-hour sentence by the highest hourly chance: under 20 %, under 50 %, else.
rain-6h-unlikely = Rain unlikely in the next 6 hours
rain-6h-possible = Rain possible in the next 6 hours
rain-6h-likely = Rain likely in the next 6 hours
# $n: a chance in percent.
rain-pct = { $n }%
# $n: the hour, 0–23, local.
rain-hour = { $n ->
    [0] 00:00
   *[other] { $n }:00
}
# $first: rain-pct; $second: rain-hour.
rain-peak = Peak { $first } at { $second }
rain-today = Today
rain-tomorrow = Tomorrow
# $first: high, $second: low (°C, formatted).
rain-temps = { $first }° / { $second }°
# $label: rain-pct.
rain-day-pct = Rain { $label }
rain-caption = Chance of rain by hour (%)
# The current hour's bar, in place of its hour.
rain-now = Now
# Screen readers, one day. $name: rain-today, rain-tomorrow or a weekday;
# $first: high, $second: low; $label: rain-pct.
rain-sr-day = { $name }: high { $first }°, low { $second }°, rain { $label }
# Screen readers, the bars. $n: hours; $time: the first hour;
# $first: the peak (rain-pct); $second: its hour.
rain-sr-hours = { $n } hours from { $time }: peak { $first } at { $second }
rain-expired = The rain forecast is out of date; no new one yet.
rain-empty = No rain forecast yet.
# The frame's title, and its placeholder while it loads and when it fails.
rain-map = Windy rain map
rain-map-loading = Loading the rain map…
rain-map-failed = The rain map did not load.
