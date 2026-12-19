# qdash UI strings, Vietnamese (the reference language): rain.ftl.
# Rain card (B3, B3a): six-hour sentence, days, hourly bars, Windy frame.
# Owner: R1-11. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/rain.ftl.

# $place: "TP.HCM".
rain-title = Dự báo mưa { $place }
rain-about = Mưa 6 giờ tới, 3 ngày và theo giờ, từ Open-Meteo. Bản đồ Windy, mô hình ECMWF.
# The six-hour sentence by the highest hourly chance: under 20 %, under 50 %, else.
rain-6h-unlikely = Ít khả năng mưa trong 6 giờ tới
rain-6h-possible = Có thể mưa trong 6 giờ tới
rain-6h-likely = Nhiều khả năng mưa trong 6 giờ tới
# $n: a chance in percent.
rain-pct = { $n }%
# $n: the hour, 0–23, local.
rain-hour = { $n }h
# $first: rain-pct; $second: rain-hour.
rain-peak = Cao nhất { $first } lúc { $second }
rain-today = Hôm nay
rain-tomorrow = Ngày mai
# $first: high, $second: low (°C, formatted).
rain-temps = { $first }° / { $second }°
# $label: rain-pct.
rain-day-pct = Mưa { $label }
rain-caption = Khả năng mưa theo giờ (%)
# The current hour's bar, in place of its hour.
rain-now = Bây giờ
# Screen readers, one day. $name: rain-today, rain-tomorrow or a weekday;
# $first: high, $second: low; $label: rain-pct.
rain-sr-day = { $name } cao { $first }°, thấp { $second }°, mưa { $label }
# Screen readers, the bars. $n: hours; $time: the first hour;
# $first: the peak (rain-pct); $second: its hour.
rain-sr-hours = { $n } giờ từ { $time }: cao nhất { $first } lúc { $second }
rain-expired = Dự báo mưa đã cũ, chưa có bản mới.
rain-empty = Chưa có dự báo mưa.
# The frame's title, and its placeholder while it loads and when it fails.
rain-map = Bản đồ mưa Windy
rain-map-loading = Đang tải bản đồ mưa…
rain-map-failed = Chưa tải được bản đồ mưa.
