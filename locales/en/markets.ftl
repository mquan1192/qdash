# qdash UI strings, English (complete, never a stub): markets.ftl.
# Markets group (B4, B6, B7, B8, B8a): prices card and strip, ticker, brokers, Đu đỉnh.
# Owner: R1-12. Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/vi/markets.ftl.

## Prices card and the first-screen strip (B8, B8a)

prices-title = Domestic prices
strip-title = See domestic prices in detail
prices-about = USD (sell): the Vietcombank cash rate. SJC gold bar: the price listed by PNJ. E10 RON 95-V petrol: the Petrolimex region 1 price. Each line has its own source and update time; USD and gold against this morning, petrol against the previous price change.
prices-about-limits = USD and gold are marked “Stale” after 6 hours, petrol after 8 days. After 3 days (petrol 30 days) the line shows “—” with its source link.

price-usd = USD (sell)
price-usd-short = USD
price-usd-note = cash rate
price-gold = SJC gold bar
price-gold-short = SJC
price-gold-note = listed price
price-fuel = E10 RON 95-V petrol
price-fuel-short = E10
price-fuel-note = region 1
price-per-luong = /tael
price-per-litre = /litre

# $amount: a formatted amount ("25,880 VND").
price-buy = Buy { $amount }
price-up = ▲ { $amount }
price-down = ▼ { $amount }
price-flat = Unchanged
price-since-open = since this morning
# $label: day and month of the last price change ("11 Dec").
price-since-change = since the { $label } change
price-since-last = since the last change
# $name: the row's name; $amount: its value.
price-sr = { $name }: { $amount }
price-none = { $name }: no price yet

price-just-changed = Just changed
price-fuel-95-iii = E10 RON 95-III
price-fuel-e5 = E5 RON 92

## The 30-day chart of a price (views/history.rs)

# $name: the row's name.
price-chart-title = { $name }, last 30 days
# While fewer than 30 days are recorded. $date: the first one ("23 Dec").
price-chart-since = { $name }, since { $date }
price-chart-open = See the price chart
# $from, $to: day and month; $high, $low: formatted amounts.
price-chart-label = Price from { $from } to { $to }: highest { $high }, lowest { $low }.
price-chart-high = Highest { $amount }
price-chart-low = Lowest { $amount }
# $date: day and month; $amount: that day's last price.
price-chart-day = { $date }: { $amount }
price-chart-wait = Not enough data yet: the page records the price each day, and the chart needs at least two days.

# $n: millions of đồng, already formatted ("135.5").
amount-million = { $n }M VND
amount-million-short = { $n }M

## Đu đỉnh (B7)

# $ago: "2 hours ago".
dudinh-latest = Latest · { $ago }
dudinh-age-h12 = Just out
dudinh-age-h24 = New
dudinh-age-h48 = Recent
dudinh-age-h72 = A few days
dudinh-age-older = A while ago
# $name: the channel name.
dudinh-open-channel = Open the { $name } channel
dudinh-warning = For reference only, not investment advice.
# The overview's small card from 1000 px: "Latest video, 2 hours ago · for
# reference only" (dudinh-zone-latest, the age, dudinh-zone-ref).
dudinh-zone-latest = Latest video,
dudinh-zone-ref = for reference only
dudinh-empty = The latest video could not be read yet.
# Shown in the about box while the channel could not be read again. $time: "7 h".
dudinh-unread = The channel was last read { $time } ago
dudinh-about-age = The label follows the video's age: under 12 hours “Just out”, under 24 hours “New”, under 48 hours “Recent”, under 72 hours “A few days”, older has no label. A new video glows once on this device.

## Brokers (B6)

