# qdash UI strings, Vietnamese (the reference language): chrome.ftl.
# Header and controls (A2–A6, A8, A10, A12–A14): sections, language, theme, effects, service chip.
# Owner: R1-15. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/chrome.ftl.

nav-label = Các mục
# .words: other words that find the page in the search box (never shown).
nav-overview = Tổng quan
    .words = giờ, thời tiết, ứng dụng
nav-markets = Thị trường
    .words = giá, vàng, SJC, USD, đô la, xăng, E10, chứng khoán, Đu đỉnh
nav-calendar = Lịch & Thời tiết
    .words = âm lịch, ngày lễ, tiết khí, hoàng đạo, mưa, Windy
nav-news = Tin tức
    .words = báo, trong nước, thế giới

lang-menu = Ngôn ngữ

theme-menu = Giao diện
theme-light = Sáng
theme-dark = Tối
theme-auto = Tự động
theme-auto-note = theo mặt trời ở { $place }
# Joins the label and the note for screen readers: "Tự động, theo mặt trời…".
theme-auto-join = ,

controls = Điều khiển
    .aria-label = Mở bảng điều khiển
effects = Hiệu ứng
effects-note = Tắt để dừng mọi chuyển động trang trí.
big-text = Chữ to
big-text-note = Chữ lớn hơn, chỉ trên máy này.

# Search (A3, A8, A12): Google only (owner, 18/12/2026).
search = Tìm kiếm
search-open = Mở tìm kiếm
search-short = Tìm
search-title = Tìm trên { $name }
search-hint = Kết quả mở ở tab mới.
# In place of the line above while the browser has no connection.
search-offline = Đang mất mạng, chưa tìm được trên Google.
search-submit = Tìm
search-group-apps = Ứng dụng
search-group-links = Lối tắt
# Command palette (R2-07): its other groups, the result count read out after
# a pause, and the line of a typed date.
search-group-sections = Mục
search-group-days = Ngày
search-group-commands = Lệnh
search-group-web = Web
search-count = { $n } kết quả
search-day = Xem trên lịch

# Control sheet (A12, A13).
mascot = Linh vật
mascot-note = Con giáp của năm
# The mascot's tooltip (R2-11; owner 20/12/2026: inside the Today card, a tap
# opens it): the day's greeting, the hello, a search tip by input kind, close.
mascot-open = Linh vật: lời chào và mẹo
mascot-hi-ngo = Em là bé Ngọ, linh vật của năm.
mascot-hi-mui = Em là bé Mùi, linh vật của năm.
mascot-tip-key = Bấm Ctrl K để tìm nhanh.
mascot-tip-key-mac = Bấm ⌘K để tìm nhanh.
mascot-tip-touch = Chạm kính lúp để tìm nhanh.
mascot-hint-close = Đóng lời chào
# Replays the occasion effect of the day (R2-11; also a palette command).
fx-replay = Xem lại hiệu ứng
refresh = Làm mới dữ liệu
refresh-done = Đã làm mới dữ liệu.
to-top = Lên đầu trang

# Header chip (A10). $up and $total: numbers.
svc-chip = Dịch vụ: { $up }/{ $total } đang chạy
svc-chip-short = { $up }/{ $total }
# Until every app has had its first check, a count would read as failures.
svc-chip-checking = Dịch vụ: đang kiểm tra…
svc-chip-checking-short = –/–
# While the page cannot reach the server.
svc-chip-offline = Dịch vụ: mất kết nối
svc-chip-label = Xem trạng thái các ứng dụng
