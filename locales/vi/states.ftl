# qdash UI strings, Vietnamese (the reference language): states.ftl.
# Card states shared by every live card (A7): loading, stale badge, error, empty, offline.
# Owner: R1-02. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/states.ftl.

data-stale = Cũ
# $ago: a ready relative time from qplat_web::fmt::relative ("8 ngày trước").
checked-ago = Kiểm tra { $ago }
updated-ago = Cập nhật { $ago }
# The badge of a stale value: "Cũ · 2 giờ". $time: one of age-minutes, age-hours, age-days.
stale-badge = { data-stale } · { $time }
age-minutes = { $n } phút
age-hours = { $n } giờ
age-days = { $n } ngày

state-loading = Đang tải…
state-expired = Dữ liệu đã quá cũ, chưa có bản mới.
state-empty = Chưa có dữ liệu.
retry = Thử lại
# $name: the publisher ("Open-Meteo.com").
source-link = Nguồn: { $name }

offline = Mất kết nối. Đang hiện dữ liệu đã lưu.
offline-retry = Thử kết nối lại

# $name: what the frame shows ("Bản đồ mưa").
embed-loading = Đang tải { $name }…
embed-failed = Chưa tải được { $name }.
# On the layer over a loaded frame: until a press the wheel turns the page.
embed-hint = Bấm để dùng khung này

# The kit's test card (test build only).
kit-demo-label = Thẻ mẫu của bộ trạng thái
kit-demo-title = Thẻ mẫu: { $label }
kit-demo-note = Giá mẫu, không phải số liệu thật.
kit-demo-about = Thẻ này chỉ có ở bản thử, để xem mọi trạng thái của một thẻ.
kit-demo-embed = Khung mẫu
