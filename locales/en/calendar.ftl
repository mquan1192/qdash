# qdash UI strings, English (complete, never a stub): calendar.ftl.
# Calendar card (B1a, B1b): month grid, day details, almanac vocabularies.
# Owner: R1-10. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/calendar.ftl.

soon-calendar = A month calendar with lunar dates, and the rain forecast, will appear here.
cal-title = Month calendar
cal-about = The lunar date sits under each solar date; "1/11" is the first day of lunar month 11. Holidays are underlined, days off are red. Day details come from QMystic.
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
cal-legend-holiday = Holiday
cal-legend-off = Day off
cal-legend-lunar = Lunar month start
cal-loading = Loading the month…
cal-failed = Could not load this month.

# Day details (B1b): the inline summary and the panel.
cal-day-title = Day details
cal-day-open = See day details
# $time: the short solar date ("17 Dec"); $label: the lunar day (cal-lunar).
cal-day-head = Today { $time }, lunar { $label }
# $prefix: "mung" for days 1 to 10, else "ngay"; $leap: yes or no.
cal-lunar-long = Day { $day } of { $leap ->
    [yes] leap month
   *[no] month
} { $month }
cal-day-missing = No day details for today yet.
cal-day-none = Not available
cal-day-lunar = Lunar date
# $label: cal-lunar-long; $year: can chi of the lunar year.
cal-day-lunar-line = { $label }, { $year } year
cal-day-canchi = Sexagenary (can chi)
# $first: day, $second: month, $year: year (can chi names, never translated).
cal-canchi = Day { $first }, month { $second }, year { $year }
cal-day-quality = Day quality
# $label: almanac-quality; $name: the day's god (almanac-god).
cal-quality-line = { $label } ({ $name })
cal-day-truc = Day officer (Trực)
# $name: almanac-truc; $label: almanac-truc-meaning.
cal-truc-line = { $name }: { $label }
cal-truc-short = Officer: { $name }
cal-day-good = Good for
cal-day-avoid = Avoid
cal-day-dirs = Good directions
# $first, $second, $name: directions of the gods of joy, wealth and fortune.
cal-dirs-line = Joy { $first } · Wealth { $second } · Fortune { $name }
cal-day-element = Element
# $first: almanac-element; $second: almanac-nap-am.
cal-element-line = { $first }, nạp âm { $second }
cal-day-tomorrow = Tomorrow
cal-day-term = Solar term
cal-day-folk = Note
cal-day-meaning = Meaning
# The source line when QMystic's own note is not shown.
cal-note = Compiled by QMystic from classical almanacs; for cultural reference only.

# Closed vocabularies of the almanac (R1-PAYLOADS § 2.1). $name is the stable
# key of qdash_data::sources::almanac; the default branch never shows for a
# valid answer. Also used by the Today card (R1-09).
almanac-quality = { $name ->
    [hoang-dao] Auspicious day
   *[hac-dao] Inauspicious day
}
almanac-meaning = { $name ->
    [hoang-dao] A good star rules the day; the old books find it fit for most things.
   *[hac-dao] A bad star rules the day; the old books advise against big plans.
}
almanac-god = { $name ->
    [thanh-long] Azure Dragon
    [minh-duong] Bright Hall
    [kim-quy] Golden Coffer
    [bao-quang] Precious Light
    [ngoc-duong] Jade Hall
    [tu-menh] Life Keeper
    [thien-hinh] Heavenly Punishment
    [chu-tuoc] Vermilion Bird
    [bach-ho] White Tiger
    [thien-lao] Heavenly Prison
    [huyen-vu] Black Tortoise
   *[cau-tran] Hooked Array
}
almanac-truc = { $name ->
    [kien] Establish
    [tru] Remove
    [man] Full
    [binh] Balance
    [dinh] Settle
    [chap] Hold
    [pha] Break
    [nguy] Danger
    [thanh] Success
    [thu] Receive
    [khai] Open
   *[be] Close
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
    [thanh] complete, a full triad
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
    [hai-trung-kim] Gold in the Sea
    [lu-trung-hoa] Furnace Fire
    [dai-lam-moc] Great Forest Wood
    [lo-bang-tho] Roadside Earth
    [kiem-phong-kim] Sword-Edge Metal
    [son-dau-hoa] Mountain-Top Fire
    [gian-ha-thuy] Brook Water
    [thanh-dau-tho] City-Wall Earth
    [bach-lap-kim] White Wax Metal
    [duong-lieu-moc] Willow Wood
    [tuyen-trung-thuy] Spring Water
    [oc-thuong-tho] Rooftop Earth
    [tich-lich-hoa] Thunderbolt Fire
    [tung-bach-moc] Pine and Cypress Wood
    [truong-luu-thuy] Long River Water
    [sa-trung-kim] Gold in the Sand
    [son-ha-hoa] Fire below the Mountain
    [binh-dia-moc] Flatland Wood
    [bich-thuong-tho] Earth on the Wall
    [kim-bach-kim] Gold Leaf Metal
    [phu-dang-hoa] Lamp Fire
    [thien-ha-thuy] Heavenly River Water
    [dai-trach-tho] Great Station Earth
    [thoa-xuyen-kim] Hairpin Metal
    [tang-do-moc] Mulberry Wood
    [dai-khe-thuy] Great Stream Water
    [sa-trung-tho] Sand Earth
    [thien-thuong-hoa] Sky Fire
    [thach-luu-moc] Pomegranate Wood
   *[dai-hai-thuy] Great Sea Water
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
