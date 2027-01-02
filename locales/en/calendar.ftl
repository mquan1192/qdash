# qdash UI strings, English (complete, never a stub): calendar.ftl.
# Calendar card (B1a, B1b): month grid, day details, almanac vocabularies.
# Owner: R1-10. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/calendar.ftl.

cal-title = Month calendar
cal-about = The lunar date sits under each day; “1/11” is the first day of lunar month 11. A gold dot marks an auspicious day, a red number a day off. A holiday has its name or a red line at the foot of the cell.
cal-about-days = Auspicious day: the old books find it fit for most things. Inauspicious day: they advise against big plans. The year in the can chi line changes at the solar term Start of Spring (Lập xuân), not on the first day of Tết.
# $month: 1 to 12; $year: "2026" (text, no grouping).
cal-month = { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
} { $year }
cal-prev = Previous month
cal-next = Next month
cal-today = Today
cal-open = Open calendar
# Weekday column heads, Sunday first ($day: 0 = Sunday … 6 = Saturday).
cal-wd = { $day ->
    [0] Sun
    [1] Mon
    [2] Tue
    [3] Wed
    [4] Thu
    [5] Fri
   *[6] Sat
}
cal-wd-long = { $day ->
    [0] Sunday
    [1] Monday
    [2] Tuesday
    [3] Wednesday
    [4] Thursday
    [5] Friday
   *[6] Saturday
}
# Name of a grid day for screen readers: "17 December, lunar 9/11".
# $day, $month: the solar day; $label: the lunar day (cal-lunar).
cal-cell = { $day } { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
}, lunar { $label }
# $day, $month: the lunar day; $leap: yes or no.
cal-lunar = { $day }/{ $month }{ $leap ->
    [yes] {" "}(leap month)
   *[no] {""}
}
cal-legend-good = Auspicious day
# After the red word "Red": "Red: day off, holiday"; where the cells are too
# narrow for a name, a sample of the red line stands before "holiday".
cal-legend-red = Red:
cal-legend-off = day off,
cal-legend-holiday = holiday
cal-legend-lunar = Lunar month start
# Short names of the holidays (qdash_data::sources::holidays), for the month's
# cells: at most 10 letters, and short where holidays follow each other (Tết).
# $name: the slug; the default is a day off of the config.
cal-hol-short = { $name ->
    [dem-giang-sinh] Xmas Eve
    [giao-thua] Tết Eve
    [gio-to-hung-vuong] Hùng Kings
    [le-giang-sinh] Christmas
    [le-phat-dan] Vesak
    [le-tinh-nhan] Valentine
    [le-vu-lan] Vu Lan
    [mung-2-tet] Tết 2
    [mung-3-tet] Tết 3
    [ngay-giai-phong-mien-nam] Unity Day
    [ngay-nha-giao-viet-nam] Teachers
    [ngay-phu-nu-viet-nam] VN Women
    [ngay-thanh-lap-dang-cong-san-viet-nam] Party Day
    [ngay-thanh-lap-quan-doi-nhan-dan-viet-nam] Army Day
    [ngay-van-hoa-viet-nam] Culture
    [ong-cong-ong-tao] Ông Táo
    [quoc-khanh] National
    [quoc-te-lao-dong] Labour Day
    [quoc-te-phu-nu] Women
    [quoc-te-thieu-nhi] Children
    [ram-thang-gieng] Full Moon
    [tet-doan-ngo] Đoan Ngọ
    [tet-duong-lich] New Year
    [tet-nguyen-dan-mung-1] Tết 1
    [tet-trung-thu] Mid-Autumn
   *[other] Day off
}
cal-loading = Loading the month…
cal-failed = Could not load this month.

# The selected day's card (B1b).
# $prefix: "mung" for days 1 to 10, else "ngay"; $leap: yes or no.
cal-lunar-long = Day { $day } of { $leap ->
    [yes] leap month
   *[no] month
} { $month }
cal-day-missing = No “good for” and “avoid” for today yet.
cal-day-none = Not available
# $label: cal-lunar-long; $year: can chi of the lunar year.
cal-day-lunar-line = { $label }, lunar year { $year }
cal-day-canchi = Sexagenary (can chi)
# $first: day, $second: month, $year: year (can chi names, never translated).
cal-canchi = Day { $first }, month { $second }, year { $year }
# $label: almanac-quality; $name: the day's god (almanac-god).
cal-quality-line = { $label } ({ $name })
cal-day-truc = Day officer (Trực)
# $name: almanac-truc; $label: almanac-truc-meaning.
cal-truc-line = { $name }: { $label }
cal-day-good = Good for
cal-day-avoid = Avoid
cal-day-dirs = Good directions
# $first, $second, $name: directions of the gods of joy, wealth and fortune.
cal-dirs-line = Joy { $first } · Wealth { $second } · Fortune { $name }
cal-day-element = Element
# $first: almanac-element; $second: almanac-nap-am.
cal-element-line = { $first }, nạp âm { $second }
cal-day-hours = Good hours
cal-day-note = From QMystic, for reference
cal-day-tomorrow = Tomorrow
cal-day-folk = Note
# The source line when QMystic's own note is not shown.
cal-note = Compiled by QMystic; for cultural reference only.

# Closed vocabularies of the almanac (R1-PAYLOADS § 2.1). $name is the stable
# key of qdash_data::sources::almanac; the default branch never shows for a
# valid answer. Also used by the Today card (R1-09).
# Names of gods (thần), Trực and nạp âm stay Vietnamese, like can chi (glossary);
# elements, directions and solar terms are translated.
almanac-quality = { $name ->
    [hoang-dao] Auspicious day
   *[hac-dao] Inauspicious day
}
almanac-meaning = { $name ->
    [hoang-dao] A good star rules the day; the old books find it fit for most things.
   *[hac-dao] A bad star rules the day; the old books advise against big plans.
}
almanac-god = { $name ->
    [thanh-long] Thanh Long
    [minh-duong] Minh Đường
    [kim-quy] Kim Quỹ
    [bao-quang] Bảo Quang
    [ngoc-duong] Ngọc Đường
    [tu-menh] Tư Mệnh
    [thien-hinh] Thiên Hình
    [chu-tuoc] Chu Tước
    [bach-ho] Bạch Hổ
    [thien-lao] Thiên Lao
    [huyen-vu] Huyền Vũ
   *[cau-tran] Câu Trần
}
almanac-truc = { $name ->
    [kien] Kiến
    [tru] Trừ
    [man] Mãn
    [binh] Bình
    [dinh] Định
    [chap] Chấp
    [pha] Phá
    [nguy] Nguy
    [thanh] Thành
    [thu] Thu
    [khai] Khai
   *[be] Bế
}
almanac-truc-meaning = { $name ->
    [kien] heads the month
    [tru] clear the old, welcome the new
    [man] full, and what is full spills
    [binh] levels what is full
    [dinh] settled, in tune with the month
    [chap] keep what is done
    [pha] clashes with the month
    [nguy] knows the danger and holds on
    [thanh] success, things come together
    [thu] gather in
    [khai] opens, brings life
   *[be] closes
}
almanac-element = { $name ->
    [kim] Metal
    [moc] Wood
    [thuy] Water
    [hoa] Fire
   *[tho] Earth
}
almanac-direction = { $name ->
    [bac] north
    [dong-bac] north-east
    [dong] east
    [dong-nam] south-east
    [nam] south
    [tay-nam] south-west
    [tay] west
   *[tay-bac] north-west
}
almanac-folk = { $name ->
    [tam-nuong] Tam Nương day (folk: avoid big plans)
   *[nguyet-ky] Nguyệt Kỵ day (folk: avoid big plans)
}
almanac-nap-am = { $name ->
    [hai-trung-kim] Hải Trung Kim
    [lu-trung-hoa] Lư Trung Hỏa
    [dai-lam-moc] Đại Lâm Mộc
    [lo-bang-tho] Lộ Bàng Thổ
    [kiem-phong-kim] Kiếm Phong Kim
    [son-dau-hoa] Sơn Đầu Hỏa
    [gian-ha-thuy] Giản Hạ Thủy
    [thanh-dau-tho] Thành Đầu Thổ
    [bach-lap-kim] Bạch Lạp Kim
    [duong-lieu-moc] Dương Liễu Mộc
    [tuyen-trung-thuy] Tuyền Trung Thủy
    [oc-thuong-tho] Ốc Thượng Thổ
    [tich-lich-hoa] Tích Lịch Hỏa
    [tung-bach-moc] Tùng Bách Mộc
    [truong-luu-thuy] Trường Lưu Thủy
    [sa-trung-kim] Sa Trung Kim
    [son-ha-hoa] Sơn Hạ Hỏa
    [binh-dia-moc] Bình Địa Mộc
    [bich-thuong-tho] Bích Thượng Thổ
    [kim-bach-kim] Kim Bạch Kim
    [phu-dang-hoa] Phú Đăng Hỏa
    [thien-ha-thuy] Thiên Hà Thủy
    [dai-trach-tho] Đại Trạch Thổ
    [thoa-xuyen-kim] Thoa Xuyến Kim
    [tang-do-moc] Tang Đố Mộc
    [dai-khe-thuy] Đại Khê Thủy
    [sa-trung-tho] Sa Trung Thổ
    [thien-thuong-hoa] Thiên Thượng Hỏa
    [thach-luu-moc] Thạch Lựu Mộc
   *[dai-hai-thuy] Đại Hải Thủy
}
# Solar terms, keys of qplat_astro::terms::SolarTerm::key.
almanac-term = { $name ->
    [tieu-han] Minor Cold
    [dai-han] Major Cold
    [lap-xuan] Start of Spring
    [vu-thuy] Rain Water
    [kinh-trap] Awakening of Insects
    [xuan-phan] Spring Equinox
    [thanh-minh] Clear and Bright
    [coc-vu] Grain Rain
    [lap-ha] Start of Summer
    [tieu-man] Grain Buds
    [mang-chung] Grain in Ear
    [ha-chi] Summer Solstice
    [tieu-thu] Minor Heat
    [dai-thu] Major Heat
    [lap-thu] Start of Autumn
    [xu-thu] End of Heat
    [bach-lo] White Dew
    [thu-phan] Autumn Equinox
    [han-lo] Cold Dew
    [suong-giang] Frost's Descent
    [lap-dong] Start of Winter
    [tieu-tuyet] Minor Snow
    [dai-tuyet] Major Snow
   *[dong-chi] Winter Solstice
}
