# qdash UI strings, English (complete, never a stub): states.ftl.
# Card states shared by every live card (A7): loading, stale badge, error, empty, offline.
# Owner: R1-02. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/states.ftl.

data-stale = Stale
# $ago: a ready relative time from qplat_web::fmt::relative ("8 days ago").
checked-ago = Checked { $ago }
updated-ago = Updated { $ago }
# The badge of a stale value: "Stale · 2 h". $time: one of age-minutes, age-hours, age-days.
stale-badge = { data-stale } · { $time }
# Short units: one form for every number.
age-minutes = { $n } min
age-hours = { $n } h
age-days = { $n } d

state-loading = Loading…
state-expired = The data is too old; no newer copy yet.
state-empty = No data yet.
retry = Try again
# $name: the publisher ("Open-Meteo.com").
source-link = Source: { $name }

offline = No connection. Showing saved data.
offline-retry = Reconnect

# $name: what the frame shows ("Rain map").
embed-loading = Loading { $name }…
embed-failed = { $name } did not load.
# On the layer over a loaded frame: until a press the wheel turns the page.
embed-hint = Press to use this frame

# The kit's test card (test build only).
kit-demo-label = Sample cards of the state kit
kit-demo-title = Sample card: { $label }
kit-demo-note = A sample price, not real data.
kit-demo-about = This card exists only in the test build, to show every state of a card.
kit-demo-embed = Sample frame
