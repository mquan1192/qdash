# qdash UI strings, English: complete, never a stub (CLAUDE.md rule 6).
# Keys of the R0 slice (R0-09, R0-12). Terms follow docs/brief/08-GLOSSARY.md.
# Every key also exists in locales/vi/.

-brand = QHome

site-title = { -brand }
site-description = { -brand }: our family's home page. Lunar calendar, weather, prices, apps and news.

skip-link = Skip to content

nav-label = Sections
nav-overview = Overview
nav-apps = Apps
nav-markets = Markets
nav-calendar = Calendar
nav-news = News

lang-switch = Tiếng Việt
    .aria-label = View this page in Vietnamese
lang-switch-short = VI

group-apps = Apps

theme-menu = Theme
    .aria-label = Choose a light, dark or automatic theme
theme-light = Light
theme-dark = Dark
theme-auto = Auto
theme-auto-note = by the sun in { $place }

controls = Controls
    .aria-label = Open the controls
effects = Effects
effects-note = Turn off to stop every decorative motion.

svc-chip = Services: { $up }/{ $total } up
svc-chip-short = { $up }/{ $total }
svc-chip-label = See the status of the apps

today-label = Today
greeting = { $period ->
    [morning] Good morning
    [noon] Hello
    [afternoon] Good afternoon
   *[evening] Good evening
}
# Never "9/11" under a Gregorian date: it reads as one.
lunar-date = Lunar date: day { $day }, { $leap ->
    [yes] leap month
   *[no] month
} { $month }
lunar-short = lunar { $day }/{ $month }
# Can chi names are never translated; "(can chi)" on first use (glossary).
lunar-year = { $year } year (can chi)
sun-set = Sunset { $time }
sun-rise = Sunrise { $time }
sun-rise-tomorrow = Sunrise tomorrow { $time }

soon = Coming soon
soon-today = Weather, auspicious days and holidays will appear here.
soon-markets = Gold, USD and petrol prices and the latest Đu đỉnh video will appear here.
soon-calendar = A month calendar with lunar dates, and the rain forecast, will appear here.
soon-news = Domestic and world news will appear here.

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

data-stale = Stale
# $ago: a ready relative time from qplat_web::fmt::relative ("8 days ago").
checked-ago = Checked { $ago }

about-button = About
    .aria-label = About { $name }
open-link = Open { $name }
close = Close

apps-count = { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
amount-vnd = { NUMBER($amount, style: "currency", currency: "VND") }

footer-maintained = Maintained by { $name }
footer-source = qdash source code
footer-version = Version { $version }

shortcuts-title = Shortcuts

not-found-title = Page not found
not-found-text = This page is not part of { -brand }. The link may be old or mistyped.
not-found-home = Back to the home page
