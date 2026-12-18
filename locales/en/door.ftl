# qdash UI strings, English (complete, never a stub): door.ftl.
# Front door (C1–C9, B5, A10, A16): groups, status words, legend.
# Owner: R1-14. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/door.ftl.

group-apps = Apps

door-title = Front door
door-about = The whole family's apps and shortcuts. The server checks their status every { $s } seconds.
door-apps = App status
group-own = QHome
group-own-note = Apps built at home
group-selfhost = Utilities
group-selfhost-note = Installed from open-source projects
group-pair = { $first } & { $second }

door-status-ok = All good
door-status-slow = Slow: { $names }
door-status-down = Down: { $names }
door-status-both = { $down } · { $slow }
door-status-unknown = { $n ->
    [one] Unknown: { $n } app
   *[other] Unknown: { $n } apps
}
door-count = { $up }/{ $total } up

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
tile-tip = { $first } · { $second }
