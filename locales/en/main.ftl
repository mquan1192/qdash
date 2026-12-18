# qdash UI strings, English: complete, never a stub (CLAUDE.md rule 6).
# Skeleton keys from task R0-04; R0-05 writes the strings of the R0 slice.
# Terms follow docs/brief/08-GLOSSARY.md. Every key also exists in locales/vi/.

-brand = QHome

site-title = { -brand }

lang-switch = Tiếng Việt
    .aria-label = View this page in Vietnamese

group-apps = Apps

theme-light = Light
theme-dark = Dark
theme-auto = Auto
effects = Effects

status-up = Up
status-slow = Slow
status-down = Down
status-unknown = Unknown

data-stale = Stale
# $ago: a ready relative time from qplat_web::fmt::relative ("8 days ago").
checked-ago = Checked { $ago }

apps-count = { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
amount-vnd = { NUMBER($amount, style: "currency", currency: "VND") }

not-found-title = Page not found
