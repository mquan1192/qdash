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
today-sun = The sun
today-sun-rise = Sunrise at { $time }
today-sun-set = Sunset at { $time }
today-sun-tomorrow = Sunrise tomorrow at { $time }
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
# Under the weather now: today's low ($first) and high ($second) from the
# forecast, and the feels-like ($label: "32°"), alone without a forecast.
today-range = { $first }° to { $second }° · feels like { $label }
today-feels = Feels like { $label }
# The labels of the tiles.
today-air = Air (AQI)
today-uv-index = UV index
today-humidity = Humidity
today-wind = Wind
# The rain row (owner, 02/01/2027): "Hardly any rain" + "in the next 6
# hours", the wettest hour at its end; the columns under it only when it is
# "rain". $name: none, hardly (under 0.5 mm in all), rain, missing.
today-rain = { $name ->
    [none] No rain
    [hardly] Hardly any rain
    [missing] No rain forecast yet
   *[rain] Rain
}
# $n: the hours the forecast covers, 6 at most.
today-rain-in = { $n ->
    [one] in the next hour
   *[other] in the next { $n } hours
}
# $n: the peak, one decimal at most ("0.4"); $time: the hour (rain-hour).
today-rain-peak = at most { $n } mm at { $time }
today-weather-missing = No weather data yet
today-weather-source = Weather data: { $name }
today-aqi-level = { $name ->
    [good] Good
    [moderate] Moderate
    [sensitive] Poor
    [unhealthy] Unhealthy
    [very-unhealthy] Very unhealthy
   *[other] Hazardous
}
today-air-missing = No AQI yet
today-air-stale = AQI stale · { $time }
# Today's peak of the UV index, rounded.
today-uv-max = max { $n }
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
today-tet-left = { $n ->
    [0] Today is Tết
    [one] day to Tết
   *[other] days to Tết
}
# $date: "6 Feb".
today-tet-date = First day: { $date }
today-days-left = { $n ->
    [0] today
    [one] in { $n } day
   *[other] in { $n } days
}
today-tet = Tết (Lunar New Year)
