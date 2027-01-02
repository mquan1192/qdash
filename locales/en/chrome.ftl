# qdash UI strings, English (complete, never a stub): chrome.ftl.
# Header and controls (A2–A6, A8, A10, A12–A14): sections, language, theme, effects, service chip.
# Owner: R1-15. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/chrome.ftl.

nav-label = Sections
# .words: other words that find the page in the search box (never shown).
nav-overview = Overview
    .words = clock, weather, apps
nav-markets = Markets
    .words = prices, gold, SJC, USD, dollar, petrol, E10, stocks, Đu đỉnh, giá, vàng, xăng
nav-calendar = Calendar & Weather
    .words = lunar, holidays, solar term, auspicious, rain, Windy, âm lịch, mưa
nav-news = News
    .words = headlines, domestic, world, báo

lang-menu = Language

theme-menu = Theme
theme-light = Light
theme-dark = Dark
theme-auto = Auto
theme-auto-note = by the sun in { $place }
theme-auto-join = ,

controls = Controls
    .aria-label = Open the controls
effects = Effects
effects-note = Turn off to stop every decorative motion.
big-text = Big text
big-text-note = Larger text, on this device only.

search = Search
search-open = Open search
search-short = Search
search-title = Search { $name }
search-hint = Results open in a new tab.
# In place of the line above while the browser has no connection.
search-offline = You are offline, so Google cannot be searched now.
search-submit = Search
search-group-apps = Apps
search-group-links = Shortcuts
search-group-sections = Sections
search-group-days = Dates
search-group-commands = Commands
search-group-web = Web
search-count = { $n ->
    [one] { $n } result
   *[other] { $n } results
}
search-day = Show on the calendar

mascot = Mascot
mascot-note = The animal of the year
mascot-open = Mascot: greeting and tips
mascot-hi-ngo = I'm Ngọ, the foal of the year.
mascot-hi-mui = I'm Mùi, the kid goat of the year.
mascot-tip-key = Press Ctrl K to search fast.
mascot-tip-key-mac = Press ⌘K to search fast.
mascot-tip-touch = Tap the magnifier to search fast.
mascot-hint-close = Close the greeting
fx-replay = Replay the effect
refresh = Refresh data
refresh-done = Data refreshed.
to-top = Back to top

svc-chip = Services: { $up }/{ $total } up
svc-chip-short = { $up }/{ $total }
svc-chip-checking = Services: checking…
svc-chip-checking-short = –/–
# While the page cannot reach the server.
svc-chip-offline = Services: offline
svc-chip-label = See the status of the apps
