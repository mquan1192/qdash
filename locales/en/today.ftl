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
today-can-chi = Day { $first } · month { $second } · year { $year } (can chi)
sun-set = Sunset { $time }
sun-rise = Sunrise { $time }
sun-rise-tomorrow = Sunrise tomorrow { $time }
today-sun-times = Sunrise { $first } · sunset { $second }
today-more = Today's details
today-about = Time, solar and lunar date, can chi, day quality from QMystic, { $place } weather and the coming holidays.
today-about-sky = Sun, moon, solar term and season are computed by the page.
# The about popover's groups (owner, 21/12/2026 20:30).
today-about-lunar = Lunar date
today-about-season = Season and solar term
today-about-hours = Auspicious hours
today-about-moon = Moon
today-about-air = Air
# One auspicious double hour; $name: its branch ("Dần", never translated),
# $first and $second: its clock hours ("03:00", "05:00").
today-lucky-hour = { $name } ({ $first }–{ $second })

today-quality = { $name ->
    [hoang-dao] Auspicious
   *[hac-dao] Inauspicious
}
today-day-god = Trực { $first } · { $second }
today-almanac-missing = No almanac for today yet
today-good-for = Good for
today-avoid = Avoid
today-yiji-missing = The good-for and avoid lists are not available yet.
today-term = Solar term: { $name }

today-sky = { $name ->
    [clear] Clear
    [partly-cloudy] Partly cloudy
    [cloudy] Cloudy
    [fog] Fog
    [drizzle] Drizzle
    [rain] Rain
    [showers] Showers
    [thunder] Thunderstorm
   *[other] Sky unknown
}
today-feels = Feels like { $label }
today-humidity = Humidity { $label }
today-wind = Wind { $label }
# Today's high and low from the forecast; $first: high, $second: low.
today-hi-lo = High { $first }° · low { $second }°
# The rain chart: one column per hour for the next six hours, rain in mm
# (owner, 21/12/2026 20:30).
today-hours = Rain, next 6 hours (mm)
# $n: the peak, one decimal at most ("0.4").
today-rain-mm = { $n } mm
today-rain-dry = No rain
today-rain-dry-sr = No rain in the next 6 hours.
# $amount: today-rain-mm; $time: the hour (rain-hour).
today-rain-sr = Most rain { $amount } at { $time }.
today-weather-missing = No weather data yet
today-weather-source = Weather data: { $name }
today-aqi = AQI { $n } · { $label }
today-aqi-level = { $name ->
    [good] Good
    [moderate] Moderate
    [sensitive] Unhealthy for sensitive groups
    [unhealthy] Unhealthy
    [very-unhealthy] Very unhealthy
   *[other] Hazardous
}
today-air-missing = No AQI yet
today-air-stale = AQI stale · { $time }
# UV index now, rounded ($first) and today's peak ($second).
today-uv-now = UV { $first }
today-uv-max = UV { $first } · max { $second }
today-uv = UV index { $label }
today-pm = PM2.5 { $first } · PM10 { $second } µg/m³

today-moon = { $name ->
    [new-moon] New moon
    [waxing-crescent] Waxing crescent
    [first-quarter] First quarter
    [waxing-gibbous] Waxing gibbous
    [full-moon] Full moon
    [waning-gibbous] Waning gibbous
    [last-quarter] Last quarter
   *[other] Waning crescent
}
today-moon-lit = { $n }% lit
today-moon-label = The moon today
today-moon-full = Next full moon: { $date }
today-moon-full-today = Full moon today
today-season = { $name ->
    [rainy] Rainy season
   *[other] Dry season
}

today-countdown = Coming days
today-days-left = { $n ->
    [0] Today
    [one] In { $n } day
   *[other] In { $n } days
}
today-tet = Tết (Lunar New Year)
