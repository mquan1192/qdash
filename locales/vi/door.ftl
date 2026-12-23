# qdash UI strings, Vietnamese (the reference language): door.ftl.
# Apps card (C1–C9, B5, A10, A16): groups, status words, legend.
# Owner: R1-14. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/door.ftl.

group-apps = Ứng dụng

door-about = Các ứng dụng của cả nhà. Máy chủ kiểm tra trạng thái mỗi { $s } giây. Ứng dụng chậm hoặc ngừng có huy hiệu nhỏ trên biểu tượng.
# Heading of the app list in the door's about box (every app, its status).
door-apps = Trạng thái ứng dụng
group-own = QHome
group-selfhost = Tiện ích

status-up = Đang hoạt động
status-slow = Chậm
status-down = Ngừng
status-unknown = Chưa rõ
# $label: one of the four words above; $ms: a number.
status-with-latency = { $label } · { $ms } ms
legend-up = phản hồi dưới { $ms } ms
legend-slow = từ { $ms } ms
legend-down = không phản hồi
legend-unknown = chưa kiểm tra, hoặc quá { $s } giây không có kết quả
legend-every = Máy chủ kiểm tra mỗi { $s } giây
# Title of the status legend in the apps card's about box.
legend-title = Chú giải trạng thái
# Line in an app's tooltip when its site asks for a sign-in first (site list `access`).
tip-sign-in = Cần đăng nhập
# Badge on the title line of an app's large tooltip, by its group.
tip-badge-own = QHome
tip-badge-selfhost = Tiện ích
