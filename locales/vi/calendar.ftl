# qdash UI strings, Vietnamese (the reference language): calendar.ftl.
# Calendar card (B1a, B1b): month grid, day details, almanac vocabularies.
# Owner: R1-10. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/calendar.ftl.

cal-title = Lịch tháng
cal-about = Ngày âm nằm dưới ngày dương; “1/11” là mùng 1 tháng 11 âm. Ngày lễ có vạch đỏ ở chân ô, ngày nghỉ tô đỏ. Chi tiết ngày lấy từ QMystic.
# $month: 1 to 12; $year: "2026" (text, no grouping).
cal-month = Tháng { $month }/{ $year }
cal-prev = Tháng trước
cal-next = Tháng sau
cal-today = Hôm nay
cal-open = Mở lịch
# Weekday column heads, Sunday first ($day: 0 = Sunday … 6 = Saturday).
cal-wd = { $day ->
    [0] CN
    [1] T2
    [2] T3
    [3] T4
    [4] T5
    [5] T6
   *[6] T7
}
# The same words as the Today card's weekday (qplat_web::fmt::weekday_name).
cal-wd-long = { $day ->
    [0] Chủ Nhật
    [1] Thứ Hai
    [2] Thứ Ba
    [3] Thứ Tư
    [4] Thứ Năm
    [5] Thứ Sáu
   *[6] Thứ Bảy
}
# Name of a grid day for screen readers: "17 tháng 12, âm lịch 9/11".
# $day, $month: the solar day; $label: the lunar day (cal-lunar).
cal-cell = { $day } tháng { $month }, âm lịch { $label }
# $day, $month: the lunar day; $leap: yes or no.
cal-lunar = { $day }/{ $month }{ $leap ->
    [yes] {" "}nhuận
   *[no] {""}
}
cal-legend-holiday = Ngày lễ
cal-legend-off = Ngày nghỉ
cal-legend-lunar = Mùng 1 âm
cal-loading = Đang tải tháng…
cal-failed = Chưa tải được tháng này.

# Day details (B1b): the inline summary and the panel.
cal-day-title = Chi tiết ngày
cal-day-open = Xem chi tiết ngày
# $time: the short solar date ("17/12"); $label: the lunar day (cal-lunar).
cal-day-head = Hôm nay { $time }, âm lịch { $label }
# $prefix: "mung" for days 1 to 10, else "ngay"; $leap: yes or no.
cal-lunar-long = { $prefix ->
    [mung] Mùng { $day }
   *[ngay] Ngày { $day }
} tháng { $month ->
    [1] Giêng
    [12] Chạp
   *[other] { $month }
}{ $leap ->
    [yes] {" "}nhuận
   *[no] {""}
}
cal-day-missing = Chưa có dữ liệu ngày hôm nay.
cal-day-none = Chưa có
cal-day-lunar = Âm lịch
# $label: "Mùng 9 tháng 11"; $year: can chi of the lunar year.
cal-day-lunar-line = { $label }, năm { $year }
cal-day-canchi = Can chi
# $first: day, $second: month, $year: year (can chi names, never translated).
cal-canchi = Ngày { $first }, tháng { $second }, năm { $year }
cal-day-quality = Tốt xấu
# $label: almanac-quality; $name: the day's god (almanac-god).
cal-quality-line = { $label } ({ $name })
cal-day-truc = Trực
# $name: almanac-truc; $label: almanac-truc-meaning.
cal-truc-line = { $name }: { $label }
cal-truc-short = Trực { $name }
cal-day-good = Hợp
cal-day-avoid = Kỵ
cal-day-dirs = Hướng tốt
# $first, $second, $name: directions of Hỷ thần, Tài thần, Phúc thần.
cal-dirs-line = Hỷ thần { $first } · Tài thần { $second } · Phúc thần { $name }
cal-day-element = Ngũ hành
# $first: almanac-element; $second: almanac-nap-am.
cal-element-line = { $first }, nạp âm { $second }
cal-day-tomorrow = Ngày mai
cal-day-term = Tiết khí
cal-day-folk = Lưu ý
cal-day-meaning = Ý nghĩa
# The source line when QMystic's own note is not shown.
cal-note = Thông tin tổng hợp từ QMystic, chỉ để tham khảo văn hóa.

# Closed vocabularies of the almanac (R1-PAYLOADS § 2.1). $name is the stable
# key of qdash_data::sources::almanac; the default branch never shows for a
# valid answer. Also used by the Today card (R1-09).
almanac-quality = { $name ->
    [hoang-dao] Ngày hoàng đạo
   *[hac-dao] Ngày hắc đạo
}
almanac-meaning = { $name ->
    [hoang-dao] Ngày có sao tốt chiếu, sách xưa cho là hợp làm nhiều việc.
   *[hac-dao] Ngày có sao xấu chiếu, sách xưa khuyên tránh việc lớn.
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
    [kien] đứng đầu tháng
    [tru] trừ cũ, đón mới
    [man] đầy, đầy thì tràn
    [binh] san bằng chỗ đầy
    [dinh] yên định, hợp với tháng
    [chap] giữ cái đã thành
    [pha] xung với tháng
    [nguy] biết nguy mà giữ
    [thanh] thành công, việc gì cũng nên
    [thu] thu về
    [khai] mở, sinh khí
   *[be] đóng lại
}
almanac-element = { $name ->
    [kim] Kim
    [moc] Mộc
    [thuy] Thủy
    [hoa] Hỏa
   *[tho] Thổ
}
almanac-direction = { $name ->
    [bac] Bắc
    [dong-bac] Đông Bắc
    [dong] Đông
    [dong-nam] Đông Nam
    [nam] Nam
    [tay-nam] Tây Nam
    [tay] Tây
   *[tay-bac] Tây Bắc
}
almanac-folk = { $name ->
    [tam-nuong] Ngày Tam Nương
   *[nguyet-ky] Ngày Nguyệt Kỵ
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
    [tieu-han] Tiểu hàn
    [dai-han] Đại hàn
    [lap-xuan] Lập xuân
    [vu-thuy] Vũ thủy
    [kinh-trap] Kinh trập
    [xuan-phan] Xuân phân
    [thanh-minh] Thanh minh
    [coc-vu] Cốc vũ
    [lap-ha] Lập hạ
    [tieu-man] Tiểu mãn
    [mang-chung] Mang chủng
    [ha-chi] Hạ chí
    [tieu-thu] Tiểu thử
    [dai-thu] Đại thử
    [lap-thu] Lập thu
    [xu-thu] Xử thử
    [bach-lo] Bạch lộ
    [thu-phan] Thu phân
    [han-lo] Hàn lộ
    [suong-giang] Sương giáng
    [lap-dong] Lập đông
    [tieu-tuyet] Tiểu tuyết
    [dai-tuyet] Đại tuyết
   *[dong-chi] Đông chí
}
