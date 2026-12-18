# qdash UI strings, Vietnamese: the reference language.
# Skeleton keys from task R0-04 (the i18n tests need real files); R0-05 writes
# the strings of the R0 slice. Terms follow docs/brief/08-GLOSSARY.md.
# Rules: one message per piece of UI; Rust passes numbers and enum keys,
# wording and order live here. Every key also exists in locales/en/.

-brand = QHome

site-title = { -brand }

lang-switch = English
    .aria-label = Xem trang bằng tiếng Anh

group-apps = Ứng dụng

theme-light = Sáng
theme-dark = Tối
theme-auto = Tự động
effects = Hiệu ứng

status-up = Đang hoạt động
status-slow = Chậm
status-down = Ngừng
status-unknown = Chưa rõ

data-stale = Cũ
# $ago: a ready relative time from qplat_web::fmt::relative ("8 ngày trước").
checked-ago = Kiểm tra { $ago }

# Vietnamese has one plural form.
apps-count = { $count } ứng dụng
amount-vnd = { NUMBER($amount, style: "currency", currency: "VND") }

not-found-title = Không tìm thấy trang
