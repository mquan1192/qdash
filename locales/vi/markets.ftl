# qdash UI strings, Vietnamese (the reference language): markets.ftl.
# Markets group (B4, B6, B7, B8, B8a): prices card and strip, ticker, brokers, Đu đỉnh.
# Owner: R1-12. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/markets.ftl.

## Prices card and the first-screen strip (B8, B8a)

prices-title = Giá trong nước
strip-title = Xem chi tiết giá trong nước
prices-about = USD bán: tỷ giá tiền mặt Vietcombank. Vàng miếng SJC: giá PNJ niêm yết. Xăng E10 RON 95-V: giá Petrolimex vùng 1. Phần trăm là mức đổi so với ngày đầu của đường 30 ngày. Bấm một dòng để xem mức đổi trong ngày (xăng: so với kỳ trước), nguồn và giờ cập nhật riêng của dòng đó.
prices-about-limits = USD và vàng hiện nhãn “Cũ” sau 6 giờ, xăng sau 8 ngày. Quá 3 ngày (xăng 30 ngày) dòng đó hiện “—”; bấm vào vẫn có biểu đồ và liên kết nguồn.

price-usd = USD bán
price-usd-short = USD
price-gold = Vàng miếng SJC
price-gold-short = SJC
price-fuel = Xăng E10 RON 95-V
price-fuel-short = E10
price-per-luong = /lượng
price-per-litre = /lít

# $amount: a formatted amount ("25.880 ₫").
price-buy = mua { $amount }
# $date: day and month the petrol price came into force.
price-term = kỳ { $date }
# The change in percent since the first day of the chart: "▼ 1,8%" "từ 23/12".
price-trend-since = từ { $date }
# The parts of the card's age line after "Cập nhật 3 phút trước,": gold only
# when its age is not that of USD, and petrol.
price-gold-ago = vàng { $ago }
price-fuel-ago = xăng { $ago }
prices-hint = Bấm một dòng để xem biểu đồ lớn
price-up = ▲ { $amount }
price-down = ▼ { $amount }
price-flat = Không đổi
price-since-open = từ đầu ngày
# $label: day and month of the last price change ("11/12").
price-since-change = so với kỳ { $label }
price-since-last = so với kỳ trước
# $name: the row's name; $amount: its value.
price-sr = { $name }: { $amount }
price-none = { $name }: chưa có giá

price-just-changed = Vừa điều chỉnh
price-fuel-95-iii = E10 RON 95-III
price-fuel-e5 = E5 RON 92

## The 30-day chart of a price (views/history.rs)

# $name: the row's name.
price-chart-title = { $name }, 30 ngày qua
# While fewer than 30 days are recorded. $date: the first one ("23/12").
price-chart-since = { $name }, từ { $date }
price-chart-open = Xem biểu đồ giá
# $from, $to: day and month; $high, $low: formatted amounts.
price-chart-label = Giá từ { $from } đến { $to }: cao nhất { $high }, thấp nhất { $low }.
price-chart-high = Cao nhất { $amount }
price-chart-low = Thấp nhất { $amount }
# $date: day and month; $amount: that day's last price.
price-chart-day = { $date }: { $amount }
price-chart-wait = Chưa đủ dữ liệu: trang ghi giá mỗi ngày, biểu đồ hiện khi có ít nhất hai ngày.

# $n: millions of đồng, already formatted ("135,5"); "tr" = triệu.
amount-million = { $n } tr ₫
amount-million-short = { $n } tr

## Đu đỉnh (B7)

# $ago: "2 giờ trước".
dudinh-latest = Mới nhất · { $ago }
dudinh-age-h12 = Rất mới
dudinh-age-h24 = Mới
dudinh-age-h48 = Gần đây
dudinh-age-h72 = Vài ngày
dudinh-age-older = Đã lâu
# $name: the channel name.
dudinh-open-channel = Mở kênh { $name }
dudinh-warning = Chỉ để tham khảo, không phải lời khuyên đầu tư.
# The overview's small card from 1000 px: "Video mới nhất, 2 giờ trước · chỉ để
# tham khảo" (dudinh-zone-latest, the age, dudinh-zone-ref).
dudinh-zone-latest = Video mới nhất,
dudinh-zone-ref = chỉ để tham khảo
dudinh-empty = Chưa đọc được video mới nhất.
# Shown in the about box while the channel could not be read again. $time: "7 giờ".
dudinh-unread = Chưa đọc lại được kênh từ { $time } trước
dudinh-about-age = Nhãn màu theo tuổi video: dưới 12 giờ là “Rất mới”, dưới 24 giờ “Mới”, dưới 48 giờ “Gần đây”, dưới 72 giờ “Vài ngày”, lâu hơn thì không có nhãn. Video mới chớp sáng một lần trên máy này.

## Brokers (B6)

