# qdash UI strings, Vietnamese (the reference language): today.ftl.
# Today card (A1, B1, B2, B2a): greeting, dates, sun, weather, day quality, countdown.
# Owner: R1-09. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/today.ftl. The almanac's closed words
# (almanac-god, almanac-truc, almanac-term) live in calendar.ftl.

today-label = Hôm nay
# $period: morning, noon, afternoon, evening (from the local hour).
greeting = { $period ->
    [morning] Chào buổi sáng
    [noon] Chào buổi trưa
    [afternoon] Chào buổi chiều
   *[evening] Chào buổi tối
}
# $prefix: "mung" for days 1 to 10, else "ngay"; $leap: yes or no.
# Month 1 is "tháng Giêng", month 12 "tháng Chạp" (glossary).
lunar-date = { $prefix ->
    [mung] Mùng { $day }
   *[ngay] Ngày { $day }
} tháng { $month ->
    [1] Giêng
    [12] Chạp
   *[other] { $month }
}{ $leap ->
    [yes] {" "}nhuận
   *[no] {""}
} âm lịch
lunar-short = { $day }/{ $month } âm
# $year: the can chi name of the lunar year ("Bính Ngọ"), never translated.
lunar-year = Năm { $year }
# Can chi of the day, month and year (names never translated).
today-can-chi = Ngày { $first } · tháng { $second } · năm { $year }
# The sun beside its arc: three sentences, the next one in bold (owner,
# 02/01/2027). $time: "17:34".
today-sun = Mặt trời
today-sun-rise = Mọc lúc { $time }
today-sun-set = Lặn lúc { $time }
today-sun-tomorrow = Ngày mai mọc lúc { $time }
# The phone's button that opens the whole card.
today-more = Chi tiết hôm nay
# About popover; $place: "TP.HCM".
today-about = Giờ, ngày dương và âm, can chi, ngày tốt xấu từ QMystic, thời tiết { $place } và các ngày lễ sắp tới.
today-about-sky = Mặt trời, mặt trăng, tiết khí và mùa do trang tự tính.
# The about popover's groups (owner, 21/12/2026 20:30).
today-about-lunar = Âm lịch
today-about-season = Mùa và tiết khí
today-about-hours = Giờ hoàng đạo
today-about-moon = Mặt trăng
today-about-air = Không khí
# One auspicious double hour; $name: its branch ("Dần", never translated),
# $first and $second: its clock hours ("3", "5").
today-lucky-hour = { $name } ({ $first }–{ $second }h)

# Day quality (almanac, QMystic). $name: hoang-dao or hac-dao.
today-quality = { $name ->
    [hoang-dao] Hoàng đạo
   *[hac-dao] Hắc đạo
}
# $first: Trực (almanac-truc), $second: the day's god (almanac-god).
today-day-god = Trực { $first } · { $second }
today-almanac-missing = Chưa có dữ liệu ngày hôm nay
today-good-for = Hợp
today-avoid = Kỵ
today-yiji-missing = Chưa có danh sách việc hợp, kỵ.
# $name: almanac-term (solar term in force).
today-term = Tiết { $name }

# Weather now (B2, B2a). $name: the sky key of the WMO code.
today-sky = { $name ->
    [clear] Trời quang
    [partly-cloudy] Ít mây
    [cloudy] Nhiều mây
    [fog] Sương mù
    [drizzle] Mưa phùn
    [rain] Mưa
    [showers] Mưa rào
    [thunder] Dông
   *[other] Chưa có thời tiết
}
# Under the weather now: today's low ($first) and high ($second) from the
# forecast, and the feels-like ($label: "32°"), alone without a forecast.
today-range = { $first }° đến { $second }° · cảm giác { $label }
today-feels = Cảm giác { $label }
# The labels of the tiles.
today-air = Không khí (AQI)
today-uv-index = Tia UV
today-humidity = Độ ẩm
today-wind = Gió
# The rain row (owner, 02/01/2027): "Hầu như không mưa" + "trong 6 giờ tới",
# the wettest hour at its end; the columns under it only when it is "rain".
# $name: none, hardly (under 0.5 mm in all), rain, missing.
today-rain = { $name ->
    [none] Không mưa
    [hardly] Hầu như không mưa
    [missing] Chưa có dự báo mưa
   *[rain] Có mưa
}
# $n: the hours the forecast covers, 6 at most.
today-rain-in = trong { $n } giờ tới
# $n: the peak, one decimal at most ("0,4"); $time: the hour (rain-hour).
today-rain-peak = nhiều nhất { $n } mm lúc { $time }
today-weather-missing = Chưa có dữ liệu thời tiết
# $name: the publisher (config credit), "Open-Meteo.com".
today-weather-source = Dữ liệu thời tiết: { $name }
# Air (US AQI, US EPA categories in the Vietnamese AQI words).
today-aqi-level = { $name ->
    [good] Tốt
    [moderate] Trung bình
    [sensitive] Kém
    [unhealthy] Xấu
    [very-unhealthy] Rất xấu
   *[other] Nguy hại
}
today-air-missing = Chưa có AQI
# The AQI's stale badge when its age differs from the weather's (one badge
# for both otherwise). $time: one of age-minutes, age-hours, age-days.
today-air-stale = AQI cũ · { $time }
# Today's peak of the UV index, rounded.
today-uv-max = cao nhất { $n }
# $label: "7"; $first: PM2.5, $second: PM10 (µg/m³).
today-uv = Chỉ số UV { $label }
today-pm = Bụi mịn PM2.5 { $first } · PM10 { $second } µg/m³

# Moon and season (computed). $name: phase key.
today-moon = { $name ->
    [new-moon] Trăng mới
    [waxing-crescent] Trăng lưỡi liềm đầu tháng
    [first-quarter] Trăng thượng huyền
    [waxing-gibbous] Trăng gần tròn
    [full-moon] Trăng tròn
    [waning-gibbous] Trăng khuyết dần
    [last-quarter] Trăng hạ huyền
   *[other] Trăng lưỡi liềm cuối tháng
}
# $n: illuminated share in %.
today-moon-lit = Sáng { $n }%
# The moon beside the date (owner, 20/12/2026): its button's name and the
# last line of its tooltip. $date: day and month ("24/12").
today-moon-label = Trăng hôm nay
today-moon-full = Trăng tròn tiếp theo: { $date }
today-moon-full-today = Hôm nay trăng tròn
today-season = { $name ->
    [rainy] Mùa mưa
   *[other] Mùa khô
}

# Countdown (B1). $n: whole days left. The tile of Tết prints the number
# large before its words (owner, 02/01/2027); no number on the day itself.
today-countdown = Ngày sắp tới
today-tet-left = { $n ->
    [0] Hôm nay là Tết
   *[other] ngày nữa đến Tết
}
# $date: "06/02".
today-tet-date = Mùng 1 là { $date }
today-days-left = { $n ->
    [0] hôm nay
   *[other] còn { $n } ngày
}
# Built-in name of Tết when the config names none.
today-tet = Tết Nguyên Đán
