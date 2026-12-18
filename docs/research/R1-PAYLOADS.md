# R1-PAYLOADS. Upstream payloads, validation ranges and fixtures

Task R1-00 of [R1-PLAN](R1-PLAN.md), tier T2, 2026-12-18. Records the shape of the six upstream payloads that the R1 adapters read (`almanac`, `holidays`, `weather`, `markets`, `dudinh`, `news`), the range each adapter must enforce, and the synthetic fixtures in `tests/fixtures/upstream/<source>/`.

Labels: **VERIFIED** = read in source at the commit named below; **INFERRED** = follows from that source or from a public format, not seen on the wire; **PROPOSED** = a range or rule for qdash that the producer does not enforce; **UNKNOWN** = needs a check this container cannot run.

## Evidence and limits

| Source of evidence | Commit | Read |
|---|---|---|
| Owner's dashboard configuration repository (read-only): the news + weather generator, the prices generator, the Đu đỉnh generator, the holidays ICS builder, the public feed server, the browser modules that read the feeds | `8d3a514` | field names, types, units, checks, write format, cache headers |
| QMystic source repository (Apache-2.0, read-only): the `lich-ngay` module, the month calendar it draws on, the HTTP server | `507084b` | response fields, closed vocabularies, error body, cache headers |
| Two `lich-ngay` responses recorded in the dashboard repository's tests | `8d3a514` | field presence and JSON types only (no values copied) |

No request reached `qhome.cloud` or `feeds.qhome.cloud` (the proxy answers 403), and no browser with internet access was available. Every statement about a live response is therefore INFERRED from the code that writes it. Nothing was copied from either repository: names and types are described here, the fixtures were written from scratch with invented values.

## 1. Rules common to all sources

| Item | Finding | Label |
|---|---|---|
| Feed file format | One line: `globalThis.__<NAME>__=<JSON>;` then `\n`. Names: `QHOME_WEATHER`, `QHOME_VN_MARKETS`, `QHOME_DU_DINH`, `QHOME_NEWS_INDEX`. JSON is UTF-8 with literal Vietnamese (no `\u` escapes). | VERIFIED |
| JSON spacing | Weather, markets, Đu đỉnh: compact (`,` and `:`). News: default spacing (`, ` and `: `). A parser must not care. | VERIFIED |
| Timestamps | Python `isoformat()`: numeric offset, never `Z`. UTC fields end in `+00:00`, local fields in `+07:00`. Most carry microseconds (`2026-12-17T03:05:12.483920+00:00`); `quotedAt`, Open-Meteo times and Atom times have whole seconds. The adapter's RFC 3339 parser must accept a fraction of 0 to 6 digits and a numeric offset. | VERIFIED |
| Writes | Each generator writes a temporary file and renames it, so a reader never sees half a file from the producer. A truncated body can still come from the network or the edge. | VERIFIED (producer); network INFERRED |
| Feed server | Serves only an allowlist of file names at the root of `https://feeds.qhome.cloud/`; anything else is 404; a file that was never generated is also 404. `GET /health` answers `{"status":"ok"}`. | VERIFIED |
| Cache headers | data `.js`: `public, max-age=1800, must-revalidate`; `.ics`: `public, max-age=3600`; ticker page: `public, max-age=86400`. No `ETag` logic of its own (the stock static handler sends `Last-Modified`). | VERIFIED (headers set in code); `Last-Modified` INFERRED |
| Content-Type of `.js` and `.ics` | Chosen by the stock static handler from the extension (`text/javascript`, `text/calendar` on current Python). The adapter must not depend on it. | INFERRED |
| Frame headers on the feed host | The feed server sets `X-Content-Type-Options`, `Referrer-Policy: no-referrer`, `Cross-Origin-Resource-Policy: cross-origin`, `Cache-Control`; no `X-Frame-Options`, no CSP. Whether the edge adds any is UNKNOWN. | VERIFIED (origin) |
| Job cadence | Each job runs every 30 minutes; the scheduler itself was not inspected (RQ-03). | OBSERVED in RQ-03, not re-checked |
| Size | Largest file is the ICS (64,195 bytes at `8d3a514`); the others are under 10 KB. The 1 MiB cap of the shared client leaves a wide margin. PROPOSED: no per-source cap below 1 MiB. | VERIFIED (sizes of committed or recorded files) |

Reference clock of every fixture: `2026-12-17T03:12:00Z` (10:12 at +07:00), the value of `NOW` in `tests/browser/lib/fixture.mjs`. "Old" fixtures are old relative to that instant.

## 2. `almanac`: QMystic `GET https://qhome.cloud/khk/api/lich-ngay`

Transport (VERIFIED): no access code, no query; answers `200` with `application/json; charset=utf-8`, a strong `ETag` (32 hex characters in quotes, a hash of the body) and `Cache-Control: public, max-age=<min(300, seconds to the next local midnight)>`; `If-None-Match` with the same tag gives `304` with the same two headers. The per-address rate limit of the whole server applies, so a burst can return `429`. Errors use one body: `{"ok":false,"error":{"code":"…","message":"…"},"ask_user":[]}` with `429 RATE_LIMIT`, `422` (`DATE_OUT_OF_RANGE` outside 1901–2100, or a calendar engine error), `500` (`INTERNAL`, `CALENDAR_INCOMPLETE`, `CALENDAR_MISMATCH`). The server's `503 BUSY` limit applies to `POST` only. The answer for a day is computed once and kept, so it does not change during the day except in the partial case below.

Partial answer (VERIFIED): when the activity engine fails, QMystic still answers `200` with `hop: null`, `ky: null` and one entry in `warnings` that starts with `YIJI_UNAVAILABLE:`. It does not keep that version, so a later request returns the full one with a new `ETag`.

### Fields

Every field below is VERIFIED in the module that builds the answer, and its JSON type is VERIFIED in the two recorded answers. "Read" marks the fields an adapter reads for B1 and B1b.

| Field | Type | Range the adapter enforces | Read | Notes |
|---|---|---|---|---|
| `ok` | bool | must be `true` | yes | `false` = error body above |
| `schema` | string | must equal `KHK_LICH_NGAY_V1` | yes | |
| `date` | string `YYYY-MM-DD` | must equal today at +07:00 | yes | the day the answer is for |
| `weekday` | int | 1–7, ISO (Monday = 1), must match `date` | check only | |
| `utc_offset` | number (`7.0`) | must equal 7 | check only | |
| `lunar.day` | int | 1–30 | yes | |
| `lunar.month` | int | 1–12 | yes | |
| `lunar.is_leap` | bool | — | yes | |
| `lunar.year` | int | `date` year or the year before | yes | lunar year number |
| `lunar.year_ganzhi` | string, 2 Han characters | one of the 60 pairs | key | stable key |
| `lunar.year_vi` | string | non-empty, ≤ 32 characters | vi text | e.g. "Bính Ngọ" |
| `ganzhi.day`, `ganzhi.month`, `ganzhi.year` | `{han, vi}` | `han` one of the 60 pairs; `vi` non-empty | yes | month and year change at the solar terms, not at the lunar month |
| `nap_am` | `{han, vi, element}` | `han` one of 30 (§ 2.1); `element` one of 5 | yes | ngũ hành of the day is `element` |
| `truc` | `{han, vi, nghia, tot}` or `null` | `han` one of 12; `tot` bool; `nghia` one of 12 phrases | yes | `null` is allowed by the code (never seen) |
| `than` | `{han, vi, hoang_dao}` | `han` one of 12; `hoang_dao` bool | yes | the day's god |
| `quality` | `{key, vi}` | `key` ∈ `hoang-dao`, `hac-dao`; must agree with `than.hoang_dao` | yes | |
| `y_nghia` | string | one of 2 sentences | yes | meaning line, Vietnamese only |
| `hop`, `ky` | array of string, or `null` | each item one of the 26 activities; 0–26 items; the two lists disjoint | yes | Vietnamese only, no key per item |
| `huong.hy_than`, `huong.tai_than`, `huong.phuc_than` | `{han, vi}` | `han` one of 8 trigrams | yes | three directions |
| `folk` | array of `{code, vi}` | 0–2 items; `code` ∈ `TAM_NUONG`, `NGUYET_KY` | yes | |
| `alt` | `null` or `{month_branch, truc:{han,vi}, than:{han,vi,hoang_dao}}` | `month_branch` one of 12 branches; same sets as above | yes | only on a day when a solar term begins: the printed-almanac reading with the new month |
| `ngay_mai` | `{date, than:{han,vi,hoang_dao}, quality:{key,vi}}` | `date` = `date` + 1 day; same sets | yes | tomorrow |
| `note` | string | non-empty, ≤ 300 characters | yes | source note, one fixed sentence, Vietnamese only |
| `ruleset.viec` | array of `{han, vi}` | 26 items | yes | the activity list with Han keys: the adapter maps `hop` and `ky` through it |
| `ruleset.calendar`, `.yiji`, `.hoang_dao`, `.truc`, `.huong` | strings and objects | not checked | no | method and classical quotations |
| `boundaries` | object of 4 fields | not checked | no | |
| `warnings` | array of string | 0–n; a `YIJI_UNAVAILABLE:` entry means `hop` and `ky` are `null` | yes | |

PROPOSED acceptance rule for R1-03 (replaces "missing field" for this source): accept when `ok`, `schema`, `date`, `lunar`, `ganzhi`, `nap_am`, `than`, `quality`, `huong` and `ngay_mai` pass; accept `hop`/`ky` = `null` only together with a `YIJI_UNAVAILABLE` warning, show the designed "not available" line for Hợp and Kỵ, and retry on the short steps (1, 2, 5, 10 min) instead of waiting for the hourly revalidation. Reject the whole answer on any other violation.

Not in the answer (VERIFIED): the solar term of the day. The month module computes it for the month view, but `lich-ngay` does not return it. See § 8.

### 2.1 Closed vocabularies

All VERIFIED from the QMystic modules at `507084b`. Han strings are the stable keys; the Vietnamese strings are what QMystic sends.

| Set | Size | Values (Han → Vietnamese) |
|---|---|---|
| Trực (`truc.han`) | 12 | 建 Kiến, 除 Trừ, 滿 Mãn, 平 Bình, 定 Định, 執 Chấp, 破 Phá, 危 Nguy, 成 Thành, 收 Thu, 開 Khai, 閉 Bế |
| Trực meaning (`truc.nghia`) and good flag (`truc.tot`) | 12 | Kiến "đứng đầu tháng" (no), Trừ "trừ cũ, đón mới" (yes), Mãn "đầy, đầy thì tràn" (no), Bình "san bằng chỗ đầy" (no), Định "yên định, hợp với tháng" (yes), Chấp "giữ cái đã thành" (yes), Phá "xung với tháng" (no), Nguy "biết nguy mà giữ" (yes), Thành "thành, đủ tam hợp" (yes), Thu "thu về" (no), Khai "mở, sinh khí" (yes), Bế "đóng lại" (no) |
| Day god (`than.han`) | 12 | hoàng đạo: 青龍 Thanh Long, 明堂 Minh Đường, 金匱 Kim Quỹ, 寶光 Bảo Quang, 玉堂 Ngọc Đường, 司命 Tư Mệnh; hắc đạo: 天刑 Thiên Hình, 朱雀 Chu Tước, 白虎 Bạch Hổ, 天牢 Thiên Lao, 元武 Huyền Vũ, 勾陳 Câu Trần |
| Quality (`quality.key`) | 2 | `hoang-dao` "Hoàng đạo", `hac-dao` "Hắc đạo" |
| Meaning (`y_nghia`) | 2 | one sentence for a hoàng đạo day, one for a hắc đạo day (selected by `than.hoang_dao`) |
| Heavenly stems | 10 | 甲 Giáp, 乙 Ất, 丙 Bính, 丁 Đinh, 戊 Mậu, 己 Kỷ, 庚 Canh, 辛 Tân, 壬 Nhâm, 癸 Quý |
| Earthly branches | 12 | 子 Tý, 丑 Sửu, 寅 Dần, 卯 Mão, 辰 Thìn, 巳 Tỵ, 午 Ngọ, 未 Mùi, 申 Thân, 酉 Dậu, 戌 Tuất, 亥 Hợi |
| Can chi (`ganzhi.*.han`, `lunar.year_ganzhi`) | 60 | stem + branch of the same parity; `vi` is the two readings with a space ("Ất Sửu") |
| Nạp âm (`nap_am`) | 30 | Hải Trung Kim, Lư Trung Hỏa, Đại Lâm Mộc, Lộ Bàng Thổ, Kiếm Phong Kim, Sơn Đầu Hỏa, Giản Hạ Thủy, Thành Đầu Thổ, Bạch Lạp Kim, Dương Liễu Mộc, Tuyền Trung Thủy, Ốc Thượng Thổ, Tích Lịch Hỏa, Tùng Bách Mộc, Trường Lưu Thủy, Sa Trung Kim, Sơn Hạ Hỏa, Bình Địa Mộc, Bích Thượng Thổ, Kim Bạch Kim, Phú Đăng Hỏa, Thiên Hà Thủy, Đại Trạch Thổ, Thoa Xuyến Kim, Tang Đố Mộc, Đại Khê Thủy, Sa Trung Thổ, Thiên Thượng Hỏa, Thạch Lựu Mộc, Đại Hải Thủy (each with its Han name in `han`) |
| Ngũ hành (`nap_am.element`) | 5 | Kim, Mộc, Thủy, Hỏa, Thổ (Vietnamese words, no separate key) |
| Directions (`huong.*.han`) | 8 | 坎 "Bắc (Khảm)", 艮 "Đông Bắc (Cấn)", 震 "Đông (Chấn)", 巽 "Đông Nam (Tốn)", 離 "Nam (Ly)", 坤 "Tây Nam (Khôn)", 兌 "Tây (Đoài)", 乾 "Tây Bắc (Càn)" |
| Folk days (`folk[].code`) | 2 | `TAM_NUONG` "Tam Nương" (lunar days 3, 7, 13, 18, 22, 27), `NGUYET_KY` "Nguyệt Kỵ" (lunar days 5, 14, 23) |
| Activities (`hop`, `ky`, `ruleset.viec`) | 26 | 祭祀 Cúng tế, 祈福 Cầu phúc, 出行 Xuất hành, 會親友 Gặp họ hàng, 嫁娶 Cưới gả, 納采問名 Dạm hỏi, 移徙 Chuyển nhà, 開市 Khai trương, 交易 Giao dịch, 立券 Ký kết, 納財 Thu tiền, 修造動土 Sửa nhà, 興造動土 Động thổ, 豎柱上梁 Cất nóc, 安牀 Kê giường, 入學 Nhập học, 求醫療病 Chữa bệnh, 裁衣 Cắt may, 剃頭 Cắt tóc, 掃舍宇 Dọn nhà, 栽種 Trồng trọt, 納畜 Mua gia súc, 求嗣 Cầu con, 上官赴任 Nhậm chức, 破土 Phá thổ, 安葬 An táng |

Vietnamese-only text in the answer: every `vi` field, `y_nghia`, `truc.nghia`, `hop`, `ky`, `note`, `warnings` and the `ruleset` texts. All of them except `note`, `warnings` and `ruleset` belong to the closed sets above, so the English page can be complete from Fluent keys. PROPOSED stable keys: the unaccented Vietnamese reading in kebab case (`tru`, `bao-quang`, `hai-trung-kim`, `dong-bac`, `cung-te`), looked up by the Han string (by the `ruleset.viec` pair for `hop` and `ky`). A Han string outside a set is a rejected answer for Trực, god, can chi, nạp âm and directions; an unknown activity is shown in Vietnamese with `lang="vi"` and logged once (R1-PLAN § 6). `note` stays Vietnamese with `lang="vi"`; English carries its own translated source line.

### 2.2 Fixtures

| File | Content | Expected adapter result |
|---|---|---|
| `almanac/ok.json` | full answer for 2026-12-17 (lunar 9/11 Bính Ngọ, Ất Sửu, Trừ, Bảo Quang, hoàng đạo; Hợp and Kỵ invented) | accepted, `fresh` |
| `almanac/old.json` | same shape for 2026-12-16 | rejected (date ≠ today); with no previous value: `empty` |
| `almanac/partial.json` | 2026-12-17 with `hop`/`ky` = `null` and a `YIJI_UNAVAILABLE` warning | accepted without Hợp and Kỵ; short retry |
| `almanac/empty.json` | error body (`ok: false`, `RATE_LIMIT`) | failed attempt (`http`); keeps the old value |
| `almanac/bad.json` | `lunar.day` 31, `quality.key` "tot", `hop` a string, `hy_than.han` 北 | rejected (`invalid`), old value kept |
| 304 case | no file: the mock answers `304` with the `ETag` of `ok.json` | value kept, `checked_at` moves |

Can chi, lunar date, nạp âm, Trực, god and directions of the two dated fixtures follow the published rules for those days, so the R1-03 cross-check with `qplat-astro` finds no mismatch. Hợp, Kỵ and the `ruleset` texts are invented.

## 3. `holidays`: `https://feeds.qhome.cloud/qhome-holidays.ics`

Producer (VERIFIED): a builder script writes the file once and it is committed; the feed server only serves it. Events cover 2025-01-01 to 2035-12-31: 14 fixed solar days, 10 lunar days and Giao thừa per year (converted at UTC+7), plus the days off the Government announces each year, kept by hand (at `8d3a514`: Tết, in-lieu days and Quốc khánh ranges up to 2027-09-03). 281 events, 29 distinct summaries, 64,195 bytes. The file changes only when someone rebuilds it, so it is never stale by age (R1-PLAN § 4).

| Element | Format | Range the adapter enforces | Read | Label |
|---|---|---|---|---|
| Line ending, folding | CRLF; lines folded at 75 octets (continuation starts with one space), never inside a UTF-8 character | unfold before parsing; reject a body without `BEGIN:VCALENDAR` … `END:VCALENDAR` | yes | VERIFIED |
| Calendar properties | `VERSION:2.0`, `PRODID`, `CALSCALE:GREGORIAN`, `METHOD:PUBLISH`, `X-WR-CALNAME`, `X-WR-TIMEZONE:Asia/Ho_Chi_Minh` | `VERSION` must be 2.0; others ignored | check only | VERIFIED |
| `UID` | `<YYYYMMDD>-<ascii-slug>@qhome.cloud` | unique; slug `[a-z0-9-]+` | yes (holiday id) | VERIFIED |
| `DTSTAMP` | fixed `20261028T000000Z` | ignored | no | VERIFIED |
| `DTSTART;VALUE=DATE` | `YYYYMMDD` | valid date, 2000–2100 | yes | VERIFIED |
| `DTEND;VALUE=DATE` | `YYYYMMDD`, exclusive | after `DTSTART`, span ≤ 15 days | yes | VERIFIED (builder rejects ranges over 15 days) |
| `SUMMARY` | text, escapes `\\` `\;` `\,` `\n` | non-empty after unescape, ≤ 200 characters | yes | VERIFIED |
| `CATEGORIES` | one of `Nghỉ lễ` (day off), `Kỷ niệm` (observance), `Âm lịch` (lunar observance) | unknown value → event kept, category `other`, logged once (PROPOSED) | yes | VERIFIED |
| `TRANSP:TRANSPARENT` | constant | ignored | no | VERIFIED |
| No `RRULE`, no time-of-day events, no `VTIMEZONE` | | an event with a time-of-day `DTSTART` is skipped (PROPOSED) | | VERIFIED (builder writes none) |

Several events can share a date (Tết Mùng 1 inside the "Nghỉ Tết Nguyên Đán" range). Summaries are Vietnamese only. 25 of the 29 summaries come from the builder's fixed tables and can map to Fluent keys by the UID slug; the 4 hand-kept day-off summaries ("Nghỉ Tết Nguyên Đán", "Nghỉ bù …", "Nghỉ lễ Quốc khánh") can change each year, so the English page shows an unknown slug in Vietnamese with `lang="vi"` (PROPOSED).

| File | Content | Expected adapter result |
|---|---|---|
| `holidays/ok.ics` | 14 events from 2026-12-22 to 2027-05-03, including Tết Mùng 1 on 2027-02-06, a 7-day range, and one fixture-only event whose long summary with `\,` and `\;` is folded over two lines | accepted; next holiday and countdown from the test clock |
| `holidays/old.ics` | 3 events, all in 2025 | rejected: no event in the next 400 days |
| `holidays/empty.ics` | valid calendar, no event | rejected as an update; with no previous value: `empty` |
| `holidays/bad.ics` | an HTML error page | rejected (`parse`) |

## 4. `weather` and air: `https://feeds.qhome.cloud/qhome-weather.js`

Producer (VERIFIED): the news + weather job calls the Open-Meteo forecast API (point 10.7769 N, 106.7009 E, Celsius, km/h, mm, local time zone, `past_days=1`, `forecast_days=3`) and, as a second request, the Open-Meteo air-quality API (CAMS model). The file is replaced only when the forecast part validates. The 3-day forecast, the 12-hour rain chart, the two calendar days and the air block are each optional: when one fails, the rest still publishes; a failed air request keeps the previous air block with its own older `generatedAt`. Global name `__QHOME_WEATHER__`, compact JSON.

| Field | Type, unit | Range the adapter enforces | Read | Label |
|---|---|---|---|---|
| `generatedAt` | UTC timestamp | ≤ now + 5 min; `as_of` of `weather` | yes | VERIFIED |
| `observedAt` | local timestamp, or `""` when Open-Meteo sent no time | `""` or ≤ `generatedAt` + 15 min and ≥ `generatedAt` − 3 h (PROPOSED) | yes | VERIFIED (may be empty) |
| `code` | int, WMO weather code | 0–99 integer; a code outside the WMO list maps to sky `unknown`, not a rejection (PROPOSED) | yes | VERIFIED type; range not checked by the producer for `current` |
| `location`, `timezone` | strings `TP.HCM`, `Asia/Ho_Chi_Minh` | `timezone` must equal `Asia/Ho_Chi_Minh` (PROPOSED); `location` ignored | check only | VERIFIED |
| `temperatureC`, `apparentTemperatureC` | number, °C, 1 decimal | finite, −20 to 60 (PROPOSED; producer checks finite only) | yes | VERIFIED |
| `humidityPct` | int, % | 0–100 | yes | VERIFIED |
| `precipitationMm`, `rainMm`, `showersMm` | number, mm, 1 decimal | 0–500 (lower bound VERIFIED, upper PROPOSED) | `precipitationMm` | VERIFIED |
| `windKmh` | number, km/h, 1 decimal | 0–300 (lower VERIFIED, upper PROPOSED) | yes | VERIFIED |
| `rainForecastHours` | array of `{time, probabilityPct, precipitationMm, code}` | exactly 6; hourly steps, first ≥ `observedAt` hour; `probabilityPct` int 0–100; `precipitationMm` ≥ 0; `code` int 0–99 | yes (six-hour sentence) | VERIFIED |
| `solarDays` | array of `{date, sunrise, sunset}`, local | ≥ 3 (4 in practice: yesterday to +2); `sunrise` < `sunset`, both on `date`; sunrise 05:00–07:30, sunset 17:00–19:00 local or the computed times win (PROPOSED) | today's entry | VERIFIED; count of 4 INFERRED |
| `moon` | `{phase, illumination, index, label}` | `phase` 0 ≤ x < 1, `illumination` 0–1, `index` int 0–7, `label` one of 8 Vietnamese phase names | `index` | VERIFIED |
| `dailyForecast` | optional array of `{date, code, maxC, minC, rainPct, rainMm}` | absent allowed; when present exactly 3, from today; `code` 0–99; `maxC`, `minC` int with `minC` ≤ `maxC`; `rainPct` 0–100; `rainMm` ≥ 0 | yes (B3a) | VERIFIED |
| `rainChartHours` | optional array of `{time, probabilityPct, precipitationMm}` | absent allowed; when present exactly 12, hourly; same ranges | yes (hourly bars) | VERIFIED |
| `calendarDays` | optional array of `{date, lunarDay, lunarMonth, lunarLeap, occasion, season}` | not read (qdash computes these) | no | VERIFIED |
| `air` | optional object | absent allowed; validated on its own | yes | VERIFIED |
| `air.generatedAt` | UTC timestamp | ≤ now + 5 min; `as_of` of `air` (stale 90 min) | yes | VERIFIED |
| `air.observedAt`, `air.uvMaxAt` | local timestamps | parseable | `observedAt` | VERIFIED |
| `air.usAqi` | int, US AQI | 0–999 | yes (category computed by qdash from the US EPA breakpoints) | VERIFIED |
| `air.pm25`, `air.pm10` | number, µg/m³ | 0–1000 (lower VERIFIED, upper PROPOSED) | details only | VERIFIED |
| `air.uvIndex`, `air.uvMaxToday` | number | 0–20 (lower VERIFIED, upper PROPOSED) | yes | VERIFIED |
| `air.source` | string `Open-Meteo (CAMS)` | ignored; attribution comes from config | no | VERIFIED |

The eight moon labels (index 0–7, VERIFIED): Trăng non, Lưỡi liềm đầu tháng, Thượng huyền, Khuyết lớn dần, Trăng tròn, Khuyết nhỏ dần, Hạ huyền, Lưỡi liềm cuối tháng. The feed has no sky word, AQI category or "rain in the next 6 hours" sentence: qdash derives them from `code`, `usAqi` and `rainForecastHours` (INFERRED from ARCHITECTURE-D0 § 4.3, which lists them as value fields).

| File | Content | Expected adapter result |
|---|---|---|
| `weather/ok.js` | generated 03:05:12Z, observed 10:00 local, all optional blocks present, air generated 03:05:14Z | `weather` and `air` `fresh` |
| `weather/old.js` | generated 01:00:09Z (2 h 12 min before the test clock), air likewise | both `stale`; not expired |
| `weather/air-old.js` | weather as `ok.js`; air block generated 00:35:02Z | `weather` `fresh`, `air` `stale` |
| `weather/empty.js` | valid prefix, `{}` (the producer never writes this; stands for an emptied file at the edge, INFERRED) | rejected (`invalid`); no value: `empty` |
| `weather/bad.js` | `humidityPct` 140, `temperatureC` as a string, 5 entries in `rainForecastHours`, `generatedAt` 78 min ahead | rejected (`invalid`), old value kept |

## 5. `markets`: `https://feeds.qhome.cloud/qhome-vn-markets.js`

Producer (VERIFIED): the prices job reads three upstreams on its own (Vietcombank exchange-rate XML; PNJ's price list, SJC bar row; the zone-1 Petrolimex table on giaxanghomnay.com, re-read at most every 3 hours). Each row is validated alone; a failed row keeps its previous section with the old `fetchedAt`, while `generatedAt` is always the run time. The job writes nothing when neither USD nor gold has ever been valid. Global name `__QHOME_VN_MARKETS__`, compact JSON. Money is whole đồng.

| Field | Type, unit | Range the adapter enforces | Read | Label |
|---|---|---|---|---|
| `generatedAt` | UTC timestamp | ≤ now + 5 min; not an `as_of` | check only | VERIFIED |
| `staleAfterHours` | int, `6` | ignored: qdash uses its own row limits | no | VERIFIED |
| `usd` | object or `null` | `null` = row has no value | yes | VERIFIED |
| `usd.buy`, `usd.transfer`, `usd.sell` | int, VND per USD | 10,000 ≤ buy ≤ transfer ≤ sell ≤ 100,000 | buy, sell | VERIFIED |
| `usd.quotedAt` | local timestamp, whole seconds | ≤ `fetchedAt` + 5 min and ≥ `fetchedAt` − 7 days (PROPOSED; weekend quotes are old) | yes (bank "as of") | VERIFIED |
| `usd.fetchedAt` | local timestamp | ≤ now + 5 min; `as_of` of the USD row (stale 6 h, expired 72 h) | yes | VERIFIED |
| `gold` | object or `null` | | yes | VERIFIED |
| `gold.buy`, `gold.sell` | int, VND per lượng (PNJ quotes thousand VND per chỉ, × 10,000) | 10,000,000 ≤ buy ≤ sell ≤ 1,000,000,000 | yes | VERIFIED |
| `gold.product` | string | ≤ 80 characters; shown in the about text only | optional | VERIFIED |
| `gold.fetchedAt` | local timestamp | as for USD | yes | VERIFIED |
| `fuel` | object or `null` | | yes | VERIFIED |
| `fuel.ron95v`, `fuel.ron95`, `fuel.e5ron92` | int, VND per litre | each 10,000–60,000; `ron95v` required (an older shape without it is an invalid row) | `ron95v` | VERIFIED |
| `fuel.zone` | int `1` | must equal 1 | check only | VERIFIED |
| `fuel.staleAfterHours` | int `192` | ignored | no | VERIFIED |
| `fuel.fetchedAt` | local timestamp | `as_of` of the fuel row (stale 8 days, expired 30 days); up to 3 h old even on a good run | yes | VERIFIED |
| `*.source`, `*.url` | strings: `Vietcombank`, `PNJ`, `Petrolimex (giaxanghomnay.com)` and the three public pages | not trusted for links: the source line and link come from config (PROPOSED) | no | VERIFIED |
| `dayOpen` | `{date, usdSell?, goldBuy?, goldSell?}` | `date` = today local, else no change is shown; values in the row ranges | yes (change basis `day-open`) | VERIFIED |
| `history` | array of `{date, usdSell?, goldSell?, ron95?, ron95v?}` | ≤ 8, dates ascending; a day can carry no price | no (7-day trend not in R1) | VERIFIED |
| `fuelPrevious` | optional `{ron95v, changedOn}` | `ron95v` 10,000–60,000; `changedOn` ≤ today | yes (fuel change and its date) | VERIFIED |

Change values (INFERRED from the browser module that reads the file): USD change = `usd.sell − dayOpen.usdSell`; gold change = `gold.sell − dayOpen.goldSell`; fuel change = `fuel.ron95v − fuelPrevious.ron95v`, dated `fuelPrevious.changedOn`. No change is shown when the basis is missing.

| File | Content | Expected adapter result |
|---|---|---|
| `markets/ok.js` | three valid rows, USD and gold fetched 10:00:02 local, fuel 08:30 local; `dayOpen` and `fuelPrevious` present | all rows `fresh`; USD change +30 |
| `markets/old.js` | fresh `generatedAt`; USD and gold fetched 01:00 local (9 h 12 min old), fuel 2026-12-08 (9 days); `dayOpen` without prices | USD and gold `stale`, fuel `stale`; none expired |
| `markets/usd-old.js` | only the USD row old | USD `stale`, gold and fuel `fresh` |
| `markets/fuel-old.js` | only the fuel row old | fuel `stale`, others `fresh` |
| `markets/gold-bad.js` | gold buy above sell; other rows valid | gold row rejected (old value kept), USD and fuel accepted |
| `markets/empty.js` | all three rows `null` (the producer never writes this; INFERRED edge case) | no row value; never loaded: `empty` |
| `markets/bad.js` | wrong global name and a body cut after 180 characters | whole file rejected (`parse`) |

## 6. `dudinh`: feed `https://feeds.qhome.cloud/qhome-du-dinh.js` and native Atom

Channel (VERIFIED): YouTube channel id **`UCKDEaSuvVRCaQ6VzwMoQuLQ`**, a public identifier written in the Đu đỉnh generator; channel page `https://www.youtube.com/@autuchungkhoan-uinhbanay9798/videos` (already in `config/example/qdash.toml`). Native URL: `https://www.youtube.com/feeds/videos.xml?channel_id=UCKDEaSuvVRCaQ6VzwMoQuLQ`. Whether this id still resolves to that channel today is UNKNOWN (needs internet).

### 6.1 Feed mode

Producer (VERIFIED): reads the Atom feed, takes the first `<entry>`, and rewrites the file only when the content changes. A run that fails writes nothing. Global name `__QHOME_DU_DINH__`, compact JSON.

| Field | Type | Range the adapter enforces | Read | Label |
|---|---|---|---|---|
| `title` | string | non-empty, ≤ 300 characters, text only | yes | VERIFIED |
| `link` | string URL | `https`; host `www.youtube.com` or `youtube.com`; video id from `v=` (`[A-Za-z0-9_-]{11}`) or a `/shorts/<id>` path (INFERRED form) | yes | VERIFIED; falls back to the channel page when the entry has no link |
| `published` | UTC timestamp, whole seconds | ≤ now + 5 min; ≥ 2005-01-01 | yes (age class) | VERIFIED |
| `alertHours`, `hotHours`, `freshHours`, `recentHours` | int: 12, 24, 48, 72 | ignored: the age classes are qdash's constants (RQ-03) | no | VERIFIED |

The payload has no time of its own besides the video's: `as_of` is the last good read (R1-PLAN § 1). A link that is the channel page (no `v=`) is a valid "no video id" case for feed mode (PROPOSED: accept, no pulse).

### 6.2 Native mode (YouTube Atom)

The generator reads only `entry/title`, `entry/published` and `entry/link@href` (VERIFIED). The rest of the document follows YouTube's public Atom format (INFERRED, not seen on the wire here): namespaces Atom, `yt` (`http://www.youtube.com/xml/schemas/2015`) and `media` (`http://search.yahoo.com/mrss/`); feed `<yt:channelId>`; about 15 entries, newest first, each with `<yt:videoId>`, `<title>`, `<link rel="alternate">`, `<published>`, `<updated>` and `<media:group>`.

PROPOSED reads: the entry with the latest `published` (not only the first); `yt:videoId` must match `[A-Za-z0-9_-]{11}` and equal the id in the link; feed `yt:channelId` must equal the configured id; title as text after XML unescaping; no DTD or external entity processing.

| File | Content | Expected adapter result |
|---|---|---|
| `dudinh/ok.js` | video published 01:30:05Z (1 h 42 min before the test clock) | accepted; age class ≤ 12 h |
| `dudinh/old.js` | video published 2026-12-12 | accepted; oldest age class (> 72 h) |
| `dudinh/empty.js` | valid prefix, `{}` (never written by the producer; INFERRED) | rejected; never loaded: `empty` |
| `dudinh/bad.js` | link on `example.com`, `published` 5 h 48 min ahead | rejected (`invalid`) |
| `dudinh/ok.xml` | Atom with 3 entries (synthetic channel `UCqdashFixtureChannel000`, ids `qdTestVid01`, `qdTestVid00`, `qdTestVid_9`; one title with `&amp;` and `&lt;b&gt;`) | same value as `ok.js` |
| `dudinh/old.xml` | 1 entry from 2026-12-07 | accepted; oldest age class |
| `dudinh/empty.xml` | valid feed, no entry | failed read; last video kept |
| `dudinh/bad.xml` | Atom cut inside the first entry | rejected (`parse`) |
| 404 case | no file: the mock answers `404` | failed read; last video kept, `stale` after 90 min |

## 7. `news`: `https://feeds.qhome.cloud/qhome-news-index.js`

Producer (VERIFIED): the news + weather job reads 10 domestic RSS feeds (one Google News search limited to CafeF, plus VnExpress, Thanh Niên, Tuổi Trẻ, Dân trí sections) and 4 world feeds, filters, removes duplicates and near-duplicate topics, and keeps up to 15 + 15 by per-source quotas. It writes `updatedAt` on every run, also when every feed failed and the list is empty. Global name `__QHOME_NEWS_INDEX__`, JSON with default spacing.

| Field | Type | Range the adapter enforces | Read | Label |
|---|---|---|---|---|
| `updatedAt` | UTC timestamp with microseconds | ≤ now + 5 min; `as_of` | yes | VERIFIED |
| `items` | array | 0–30 items, domestic first then world | yes | VERIFIED |
| `items[].title` | string | non-empty, ≤ 300 characters (PROPOSED); rendered as text | yes | VERIFIED (HTML entities already decoded, so `&`, `<`, `"` arrive raw) |
| `items[].url` | string | absolute `http` or `https` URL with a host; others dropped | yes | VERIFIED (producer applies the same rule) |
| `items[].source` | string | non-empty, ≤ 40 characters | yes | VERIFIED: `VnExpress`, `Thanh Niên`, `Tuổi Trẻ`, `Dân trí`; `CafeF` INFERRED (taken from the Google News item's source element) |
| `items[].category` | string | exactly `Trong nước` or `Thế giới`; any other item dropped and logged once | yes | VERIFIED |
| `items[].publishedAt` | UTC timestamp or `""` | `""` allowed (no time shown); producer drops years outside 1990–2100 and times more than 2 days ahead | yes | VERIFIED |

Per category, fewer than 3 valid items after the item checks is a failed update (R1-PLAN § 4); more than 15 are cut to 15 (PROPOSED). CafeF items link to a Google News article URL on `news.google.com`, not to `cafef.vn` (INFERRED from the feed used); the link check must allow it.

| File | Content | Expected adapter result |
|---|---|---|
| `news/ok.js` | 15 + 15 invented headlines; one domestic title with `</script><b>…</b>`, one with `&` and quotes, one very long, one item with `publishedAt` `""`; links on `vnexpress.net`, `news.google.com` and reserved `.example` hosts | accepted, `fresh`; the `</script>` title renders as text |
| `news/old.js` | same items, `updatedAt` 3 h 32 min before the test clock | `stale` (not expired) |
| `news/empty.js` | fresh `updatedAt`, `items: []` (the producer's real output when every feed fails) | rejected as an update; old list kept |
| `news/bad.js` | 4 + 4 items: a `javascript:` link, a numeric title, an unknown category, a bad `publishedAt`, an `ftp:` link, an empty title | items dropped; each category below 3: whole update rejected |

## 8. Embeds: what could not be checked

Both frames are UNKNOWN in this container. The ticker wrapper page itself was read (VERIFIED at `8d3a514`): it sets `color-scheme: only dark`, has no CSP, and loads one script, `https://widgets.tradingview-widget.com/w/vi_VN/tv-tickers.js`, which draws a `<tv-tickers>` element for four symbols. Whether that element renders in the wrapper's own document or opens a further frame on a TradingView host is UNKNOWN.

To check later, from a browser with internet (Chromium, then Firefox and Safari when R2 has them), on a qdash build that serves both frames with `sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox"` and the R0 CSP:

1. Windy (`https://embed.windy.com/embed2.html?…` of contract B3): the map and rain layer paint within 12 s at 390 and 1440 px, light and dark.
2. Ticker (`https://feeds.qhome.cloud/tradingview-ticker-lite.html`): quotes appear within 12 s; note whether a nested frame is created and from which origin.
3. The console of each frame (DevTools, frame context) shows no sandbox message (blocked script, blocked form, blocked modal, blocked top navigation, storage access) and no CSP report from the wrapper.
4. The console of the qdash page shows no CSP violation for either frame.
5. A click on a ticker quote and on the Windy logo opens a working new tab (`allow-popups-to-escape-sandbox`), and the qdash tab does not navigate.
6. Response headers of both frame documents as served through the edge: no `X-Frame-Options: DENY/SAMEORIGIN` and no `frame-ancestors` that excludes `qhome.cloud`.
7. Windy with `Referrer-Policy` of the qdash page: the map still loads (some embeds check the referrer).
8. Record any token that had to be added, per frame, in RQ-06 and the embed config; never remove the attribute.

Also UNKNOWN until a live read: whether the Đu đỉnh channel id above still resolves (item 6), the real `Content-Type` of the feed files, and whether the edge in front of `feeds.qhome.cloud` or QMystic adds headers or a bot challenge (RQ-03 risk).

## 9. Effects on the R1 plan

| Finding | Change |
|---|---|
| `lich-ngay` has no solar term (VERIFIED) | ARCHITECTURE-D0 § 4.3 puts `solar_term` in `almanac.value`. It must come from `qplat-astro` (computed), not from the almanac adapter. R1-03 drops it; R1-09 and R1-10 read it from the computed block. |
| Activities, meanings, Trực meanings and folk days are closed sets, and `ruleset.viec` carries Han keys for every activity (VERIFIED) | The `calendar.ftl` table can be complete (26 activities, 2 meaning sentences, 12 Trực phrases). Owner question 5 is no longer needed for R1; the unknown-phrase path stays for later additions in QMystic. |
| Partial `lich-ngay` answer (`hop`/`ky` `null` with a `YIJI_UNAVAILABLE` warning) is a normal `200` (VERIFIED) | R1-03 accepts it as described in § 2 and retries on the short steps; "missing field → reject" would hide a correct calendar. New fixture `almanac/partial.json`. |
| Đu đỉnh channel id is VERIFIED | The example config can switch `dudinh` to `native` (coordinator PR to `config/example/qdash.toml`, R1-PLAN § 6 risk 4). |
| Weather blocks `dailyForecast`, `rainChartHours`, `calendarDays` and `air` are optional (VERIFIED) | R1-05 validates each optional block alone: a missing or bad forecast hides only B3a's bars and days, not "now". |
| `observedAt` may be `""` (VERIFIED) | R1-05 treats it as unknown and uses `generatedAt` for display. |
| Market rows can be `null`; `generatedAt` is fresh even when every row is old (VERIFIED) | R1-06 must never use `generatedAt` as a row's `as_of`. `Policy::for_source("markets")` (8 d / 30 d for the whole source) only fits fuel; USD and gold need their own 6 h / 72 h row limits inside the adapter, as R1-06 already plans. |
| Holiday summaries: 25 from fixed tables, 4 hand-kept (VERIFIED) | English names map by UID slug; the 4 hand-kept ones fall back to Vietnamese with `lang="vi"`. Small addition to R1-04 and R1-19. |
| `empty.ics` | R1-PLAN § 4 (reject when no event in 400 days) and § 5 ("valid empty list") agree once an empty calendar is a failed update that leaves `empty` only when nothing was ever loaded. No change; recorded here so R1-04 tests both. |
| Fixture names | The four-file set per source is complete. Extras named in R1-PLAN § 4 are present (`weather/air-old.js`, `markets/{usd-old,fuel-old,gold-bad}.js`, `dudinh/{ok,empty}.xml`); `almanac/yesterday.json` of § 4 is `almanac/old.json`. |

## Fixture index

33 files, all synthetic: invented headlines, titles, prices, activities and video ids; dates chosen around the test clock; the only hosts are those of R1-PLAN § 4, the public source pages, YouTube and reserved `.example` / `example.com` names.

```
tests/fixtures/upstream/
  almanac/   ok.json old.json empty.json bad.json partial.json
  holidays/  ok.ics old.ics empty.ics bad.ics
  weather/   ok.js old.js empty.js bad.js air-old.js
  markets/   ok.js old.js empty.js bad.js usd-old.js fuel-old.js gold-bad.js
  dudinh/    ok.js old.js empty.js bad.js ok.xml old.xml empty.xml bad.xml
  news/      ok.js old.js empty.js bad.js
```
