# qdash UI strings, English (complete, never a stub): rain.ftl.
# Rain card (B3, B3a): six-hour sentence, days, Windy frame.
# Owner: R1-11. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/rain.ftl.

# $place: "Ho Chi Minh City".
rain-title = Rain forecast, { $place }
rain-about = Rain for the next 6 hours and 3 days, from Open-Meteo. Windy map, ECMWF model.
# The six-hour sentence by the highest hourly chance: under 20 %, under 50 %, else.
rain-6h-unlikely = Rain unlikely in the next 6 hours
rain-6h-possible = Rain possible in the next 6 hours
rain-6h-likely = Rain likely in the next 6 hours
# $n: a chance in percent.
rain-pct = { $n }%
# $n: the hour, 0–23, local; $hh: the same in two digits, as every time in
# English ("09:00").
rain-hour = { $hh }:00
# $first: rain-pct; $second: rain-hour.
rain-peak = Peak { $first } at { $second }
rain-today = Today
rain-tomorrow = Tomorrow
# $first: high, $second: low (°C, formatted).
rain-temps = { $first }° / { $second }°
# $label: rain-pct.
rain-day-pct = Chance of rain { $label }
# The Today card's rain column of the current hour, in place of its hour.
rain-now = Now
# Screen readers, one day. $name: rain-today, rain-tomorrow or a weekday;
# $first: high, $second: low; $label: rain-pct.
rain-sr-day = { $name }: high { $first }°, low { $second }°, chance of rain { $label }
rain-expired = The rain forecast is out of date; no new one yet.
rain-empty = No rain forecast yet.
# The frame's title, and its placeholder while it loads and when it fails.
rain-map = Windy rain map
rain-map-loading = Loading the rain map…
rain-map-failed = The rain map did not load.
