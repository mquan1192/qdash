# qdash UI strings, Vietnamese (the reference language): markets.ftl.
# Markets group (B4, B6, B7, B8, B8a): prices card and strip, ticker, brokers, Đu đỉnh.
# Owner: R1-12. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/markets.ftl.

## Prices card and the first-screen strip (B8, B8a)

prices-title = Giá trong nước
strip-title = Xem chi tiết giá trong nước
prices-about = USD bán: tỷ giá tiền mặt Vietcombank. Vàng miếng SJC: giá PNJ niêm yết. Xăng E10 RON 95-V: giá Petrolimex vùng 1. Mỗi dòng có nguồn và giờ cập nhật riêng; USD và vàng so với đầu ngày, xăng so với kỳ điều chỉnh trước.
prices-about-limits = USD và vàng hiện nhãn “Cũ” sau 6 giờ, xăng sau 8 ngày. Quá 3 ngày (xăng 30 ngày) dòng đó hiện “—” kèm liên kết nguồn.

price-usd = USD bán
price-usd-short = USD
price-usd-note = tiền mặt
price-gold = Vàng miếng SJC
price-gold-short = SJC
price-gold-note = giá niêm yết
price-fuel = Xăng E10 RON 95-V
price-fuel-short = E10
price-fuel-note = vùng 1
price-per-luong = /lượng
price-per-litre = /lít

# $amount: a formatted amount ("25.880 ₫").
price-buy = Mua { $amount }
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
dudinh-empty = Chưa đọc được video mới nhất.
dudinh-about-age = Nhãn màu theo tuổi video: dưới 12 giờ là “Rất mới”, dưới 24 giờ “Mới”, dưới 48 giờ “Gần đây”, dưới 72 giờ “Vài ngày”, lâu hơn là “Đã lâu”. Video mới chớp sáng một lần trên máy này.

## Brokers (B6)


## World prices frame (B4): the page qdash serves for it (/embed/tv)

embed-tv-title = Biểu đồ giá thế giới từ TradingView
embed-tv-wait = Đang chờ TradingView… Nếu biểu đồ chưa hiện, hãy mở TradingView bên dưới.
