# qdash UI strings, English (complete, never a stub): door.ftl.
# Apps card (C1–C9, B5, A10, A16): groups, status words, legend.
# Owner: R1-14. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/door.ftl.

group-apps = Apps

door-about = The family's apps. The server checks their status every { $s } seconds. A slow or down app gets a small badge on its icon.
door-apps = App status
group-own = QHome
group-selfhost = Utilities

status-up = Up
status-slow = Slow
status-down = Down
status-unknown = Unknown
status-with-latency = { $label } · { $ms } ms
legend-up = answers in under { $ms } ms
legend-slow = { $ms } ms or more
legend-down = no answer
legend-unknown = not checked, or no result for { $s } seconds
legend-every = Checked by the server every { $s } seconds
legend-title = Status legend
tip-sign-in = Needs sign-in
# Badge on the title line of an app's large tooltip, by its group.
tip-badge-own = QHome
tip-badge-selfhost = Selfhost
