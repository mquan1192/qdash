# qdash UI strings, English (complete, never a stub): today.ftl.
# Today card (A1, B1, B2, B2a): greeting, dates, sun, weather, day quality, countdown.
# Owner: R1-09. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/today.ftl.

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
soon-today = Weather, auspicious days and holidays will appear here.
