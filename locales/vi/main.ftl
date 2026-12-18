# qdash UI strings, Vietnamese: the reference language.
# Keys of the R0 slice (R0-09, R0-12). Terms follow docs/brief/08-GLOSSARY.md.
# Rules: one message per piece of UI; Rust passes numbers and enum keys,
# wording and order live here. Every key also exists in locales/en/.
# Variables named after a placeholder in braces ("{up}") also feed the
# script strings: the server formats them with the placeholder as the value.

-brand = QHome

site-title = { -brand }
site-description = { -brand }: trang nhà của gia đình. Âm lịch, thời tiết, giá cả, ứng dụng và tin tức.

skip-link = Bỏ qua tới nội dung

nav-label = Các mục
nav-overview = Tổng quan
nav-apps = Ứng dụng
nav-markets = Thị trường
nav-calendar = Lịch
nav-news = Tin tức

lang-switch = English
    .aria-label = Xem trang bằng tiếng Anh
lang-switch-short = EN

group-apps = Ứng dụng

theme-menu = Giao diện
    .aria-label = Chọn giao diện sáng, tối hoặc tự động
theme-light = Sáng
theme-dark = Tối
theme-auto = Tự động
theme-auto-note = theo mặt trời ở { $place }

controls = Điều khiển
    .aria-label = Mở bảng điều khiển
effects = Hiệu ứng
effects-note = Tắt để dừng mọi chuyển động trang trí.

# Header chip (A10). $up and $total: numbers.
svc-chip = Dịch vụ: { $up }/{ $total } đang chạy
svc-chip-short = { $up }/{ $total }
svc-chip-label = Xem trạng thái các ứng dụng

today-label = Hôm nay
# $period: morning, noon, afternoon, evening (from the local hour).
greeting = { $period ->
    [morning] Chào buổi sáng
    [noon] Chào buổi trưa
    [afternoon] Chào buổi chiều
   *[evening] Chào buổi tối
}
# $prefix: "mung" for days 1 to 10, else "ngay"; $leap: yes or no.
lunar-date = { $prefix ->
    [mung] Mùng { $day }
   *[ngay] Ngày { $day }
} tháng { $month }{ $leap ->
    [yes] {" "}nhuận
   *[no] {""}
} âm lịch
lunar-short = { $day }/{ $month } âm
# $year: the can chi name of the lunar year ("Bính Ngọ"), never translated.
lunar-year = năm { $year }
# $time: "17:34".
sun-set = Mặt trời lặn { $time }
sun-rise = Mặt trời mọc { $time }
sun-rise-tomorrow = Mặt trời mọc ngày mai { $time }

soon = Sắp có
soon-today = Thời tiết, ngày tốt xấu và ngày lễ sẽ hiện ở đây.
soon-markets = Giá vàng, USD, xăng và video Đu đỉnh mới nhất sẽ hiện ở đây.
soon-calendar = Lịch tháng có ngày âm và dự báo mưa sẽ hiện ở đây.
soon-news = Tin trong nước và thế giới sẽ hiện ở đây.

door-title = Cửa chính
door-about = Ứng dụng và lối tắt của cả nhà. Máy chủ kiểm tra trạng thái mỗi { $s } giây.
group-own = QHome
group-own-note = Ứng dụng nhà tự viết
group-selfhost = Tiện ích
group-selfhost-note = Cài từ dự án mã nguồn mở
# $first, $second: two group names from config ("AI", "Đu đỉnh").
group-pair = { $first } & { $second }

# Front-door status line. $names: app names joined by the server; $n: a number.
door-status-ok = Cả nhà đều ổn
door-status-slow = Hơi chậm: { $names }
door-status-down = Đang ngừng: { $names }
door-status-unknown = Chưa rõ trạng thái: { $n }
door-count = { $up }/{ $total } đang chạy

status-up = Đang hoạt động
status-slow = Chậm
status-down = Ngừng
status-unknown = Chưa rõ
# $label: one of the four words above; $ms: a number.
status-with-latency = { $label } · { $ms } ms
legend-up = phản hồi dưới { $ms } ms
legend-slow = từ { $ms } ms
legend-down = không phản hồi
legend-unknown = chưa kiểm, hoặc quá { $s } giây không có kết quả
legend-every = Máy chủ kiểm tra mỗi { $s } giây

data-stale = Cũ
# $ago: a ready relative time from qplat_web::fmt::relative ("8 ngày trước").
checked-ago = Kiểm tra { $ago }

# $name: an app or link name from config.
about-button = Giới thiệu
    .aria-label = Giới thiệu { $name }
open-link = Mở { $name }
close = Đóng

# Vietnamese has one plural form.
apps-count = { $count } ứng dụng
amount-vnd = { NUMBER($amount, style: "currency", currency: "VND") }

footer-maintained = Duy trì bởi { $name }
footer-source = Mã nguồn qdash
footer-version = Phiên bản { $version }

not-found-title = Không tìm thấy trang
not-found-text = Trang này không có trong { -brand }. Liên kết có thể đã cũ hoặc gõ sai.
not-found-home = Về trang chủ
