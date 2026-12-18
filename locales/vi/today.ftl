# qdash UI strings, Vietnamese (the reference language): today.ftl.
# Today card (A1, B1, B2, B2a): greeting, dates, sun, weather, day quality, countdown.
# Owner: R1-09. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/today.ftl.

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
# $time: "17:34".
sun-set = Mặt trời lặn { $time }
sun-rise = Mặt trời mọc { $time }
sun-rise-tomorrow = Mặt trời mọc ngày mai { $time }
soon-today = Thời tiết, ngày hoàng đạo và ngày lễ sẽ hiện ở đây.
