# qdash UI strings, English (complete, never a stub): main.ftl.
# Shared strings: brand, page title and description, words every card uses.
# Owner: R1-01 (coordinator-owned). Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/main.ftl.

-brand = QHome

site-title = { -brand }
site-description = { -brand }: our family's home page. Lunar calendar, weather, prices, apps and news.

skip-link = Skip to content

soon = Coming soon

about-button = About
    .aria-label = About { $name }
open-link = Open { $name }
close = Close

apps-count = { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
amount-vnd = { NUMBER($amount, style: "currency", currency: "VND") }
