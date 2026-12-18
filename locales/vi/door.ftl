# qdash UI strings, Vietnamese (the reference language): door.ftl.
# Front door (C1–C9, B5, A10, A16): groups, status words, legend.
# Owner: R1-14. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/door.ftl.

group-apps = Ứng dụng

door-title = Cửa chính
door-about = Ứng dụng và lối tắt của cả nhà. Máy chủ kiểm tra trạng thái mỗi { $s } giây.
# Heading of the app list in the door's about box (every app, its status).
door-apps = Trạng thái ứng dụng
group-own = QHome
group-own-note = Ứng dụng nhà tự viết
group-selfhost = Tiện ích
group-selfhost-note = Cài từ dự án mã nguồn mở
# $first, $second: two group names from config ("AI", "Đu đỉnh").
group-pair = { $first } & { $second }

# Front-door status line, with the status words of the legend (glossary).
# $names: app names joined by the server; $n: a number.
door-status-ok = Cả nhà đều ổn
door-status-slow = Chậm: { $names }
door-status-down = Ngừng: { $names }
# Both at once. $down, $slow: the two lines above, ready.
door-status-both = { $down } · { $slow }
door-status-unknown = Chưa rõ: { $n } ứng dụng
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
legend-unknown = chưa kiểm tra, hoặc quá { $s } giây không có kết quả
legend-every = Máy chủ kiểm tra mỗi { $s } giây
# Title of the full legend; also read before the one-line legend.
legend-title = Chú giải trạng thái
# Tooltip of an app tile. $first: the app's subtitle from config; $second:
# its status word, with the latency when known.
tile-tip = { $first } · { $second }
