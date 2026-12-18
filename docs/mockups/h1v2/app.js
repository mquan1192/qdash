/* H1 v2 "Bầu trời nhà mình" (Our sky), the owner's revision of H1 (04-DESIGN-DIRECTIONS § Owner choice at D0).
   Plain ES, no framework, no build. Sections: params/state · strings · data (apps, occasions, lunar) · icons · time ·
   art (scene, mascot) · render · interactions · palette · states · motion · demo API · 404. */
(() => {
  "use strict";
  const Q = window.QD, C = Q.common;
  const P = new URLSearchParams(location.search);
  const html = document.documentElement;
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
  const store = (() => { try { const s = window.localStorage; s.getItem("x"); return s; } catch (e) { return null; } })();
  const KEY = "h1v2-";
  const get = (k) => (store ? store.getItem(KEY + k) : null);
  const put = (k, v) => { if (store) try { store.setItem(KEY + k, v); } catch (e) { /* storage full or blocked */ } };
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const PAGE = html.dataset.page;
  const VERSION = (C.version && C.version.app) || "qdash"; // one source: shared/data.js (D0-4 N9)
  const REPO = "https://github.com/mquan1192/qdash";

  /* ---------- state ---------- */
  const mq = (q) => window.matchMedia(q);
  const S = {
    lang: P.get("lang") === "en" ? "en" : (P.get("lang") === "vi" ? "vi" : (get("lang") || "vi")),
    themePref: ["light", "dark", "auto"].includes(P.get("theme")) ? P.get("theme") : (get("theme") || "auto"),
    fx: (P.get("fx") || get("fx") || "on") === "off" ? "off" : "on",
    may: (get("mascot") || "on") === "off" ? "off" : "on",
    skyParam: P.get("sky") || "auto",
    state: P.get("state") || "ok",
    reduced: P.get("reduced") === "1" || mq("(prefers-reduced-motion: reduce)").matches,
    entrance: P.get("entrance") !== "0",
    t0: Date.parse(P.get("now") || C.now) || Date.parse(C.now),
    start: Date.now(),
    idle: false,
    svc: P.get("svc") === "mixed" ? "mixed" : "up",
    month: null, // [year, month] shown in the calendar; null = the month of `now`
    usdSell: C.prices.usd.sell, usdChange: C.prices.usd.change,
    updated: C.prices.updated,
    occParam: (P.get("occasion") || "auto").toLowerCase(),
    todayOpen: false, // phone: the compact Today card shows its details
  };
  if (!["ok", "loading", "stale", "error", "empty", "offline"].includes(S.state)) S.state = "ok";
  const REP = { dawn: "06:10", day: "11:40", golden: "17:12", dusk: "17:58", night: "21:30", rain: "15:20" };
  if (REP[S.skyParam] && !P.get("now")) { S.t0 = Date.parse(`2026-12-17T${REP[S.skyParam]}:00+07:00`); if (S.skyParam !== "rain") S.skyParam = "auto"; }
  const T = () => Q[S.lang];
  const tt = Q.t;
  const fmt = (n, d) => Q.fmt(S.lang, n, d);

  /* ---------- H1 v2 strings (R0 moves them to Fluent files) ---------- */
  const L = {
    vi: {
      rainNext: "Khả năng mưa · 12 giờ tới", showers: "Mưa rào",
      door: "Cửa chính", doorAbout: "Mọi lối tắt của nhà ở một chỗ: ứng dụng nhà làm, ứng dụng selfhost, trợ lý AI và kênh Đu đỉnh. Chấm màu cạnh biểu tượng là trạng thái.",
      grp: { own: "Nhà làm", selfhost: "Selfhost", ai: "AI & Đu đỉnh" },
      grpNote: { own: "Ứng dụng QHome tự viết", selfhost: "Cài từ dự án mã nguồn mở" },
      jump: { top: "Tổng quan", apps: "Ứng dụng", markets: "Thị trường", overview: "Lịch", news: "Tin" },
      cal: "Lịch & mưa", good: "Hợp", bad: "Kỵ", truc: "Trực", dirs: "Hướng tốt", elem: "Ngũ hành", tomorrow: "Ngày mai",
      legendGood: "Ngày hoàng đạo", legendEv: "Ngày lễ", mockMonth: "Bản mẫu có lịch âm từ tháng 1/2026 đến tháng 12/2027",
      month: (m, y) => `Tháng ${m}, ${y}`, latestVideo: "Mới nhất · {n} ngày trước", ddShort: "{n} ngày", ddAgo: "{n} ngày trước",
      vsAdjust: "so với kỳ trước", vsStart: "từ đầu ngày", freshRule: "Số liệu quá 30 phút được đánh dấu “Cũ”.", lastCheck: "Kiểm tra lần cuối",
      tooOld: "quá cũ, chưa rõ trạng thái", product: "Phần mềm", kind: "Loại",
      offlineRetry: "Thử kết nối lại", offChecking: "Đang kiểm tra kết nối…", offStill: "Kiểm tra lúc {t}: vẫn chưa có mạng",
      lost: "Có thể anh tìm:", release: "Ghi chú phát hành",
      home: "Về trang chủ", tvNote: "Chỗ của dải giá TradingView · số minh họa", windyNote: "Bản đồ mưa Windy (ECMWF)",
      refreshed: "Đã làm mới dữ liệu", hourly: "Khả năng mưa theo giờ", resp: "Phản hồi", ms: "{n} ms",
      lunarYear: "Năm âm lịch", countdownTo: "Đếm ngược", close: "Đóng", status: "Trạng thái",
      fam: { up: "Nhanh", slow: "Hơi chậm", down: "Đang ngừng", unknown: "Chưa rõ" },
      famTh: { up: "dưới 400 ms", slow: "từ 400 ms", down: "không phản hồi", unknown: "quá 3 phút chưa có kết quả" },
      allGood: "Cả nhà đều ổn", needLook: "{n} dịch vụ cần để ý", moreLook: "+{n} cần để ý", shortSt: { down: "{n} ngừng", slow: "{n} chậm", unknown: "{n} chưa rõ" }, running: "{up}/{all} đang chạy", checkEvery: "Kiểm tra mỗi 60 giây",
      downSince: "{x} ngừng phản hồi từ {t}", downFor: "Đã {n} phút · lần kiểm tra cuối {t}",
      slowNow: "{x} hơi chậm · {ms} ms", unknownNow: "{x} chưa rõ · {n} phút chưa có kết quả",
      checking: "Đang kiểm tra…", stillDown: "Kiểm tra lại lúc {t}: vẫn chưa phản hồi",
      ago: "{n} phút trước", sheet: "Điều khiển nhanh", noPage: "Không có trang",
      more: "Chi tiết hôm nay", mascot: "Linh vật",
      source: "Mã nguồn qdash", sourceNote: "Trang chủ QHome viết lại bằng Rust, mã nguồn mở (Apache-2.0).",
      now: "Đang diễn ra", today: "Hôm nay",
      kindOwn: "Nhà làm", kindSelf: "Selfhost",
      wd: ["Chủ Nhật", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy"],
      wdS: ["CN", "T2", "T3", "T4", "T5", "T6", "T7"],
      dateLong: (d) => `${L.vi.wd[d.wd]}, ${d.d} tháng ${d.m}, ${d.y}`,
      dateShort: (d) => `${L.vi.wdS[d.wd]}, ${d.d}/${d.m}`,
      dateEv: (d, thisYear) => `${d.d}/${d.m}${thisYear ? "" : "/" + d.y}`,
      lmName: (m) => (m === 1 ? "Giêng" : m === 12 ? "Chạp" : String(m)),
      lunarLong: (l) => `${l.d <= 10 ? "Mùng " + l.d : l.d === 15 ? "Rằm" : "Ngày " + l.d} tháng ${L.vi.lmName(l.m)} âm lịch`,
      lunarShort: (l) => `${l.d}/${l.m} âm`,
      canchi: (c) => `Ngày ${c.day} · tháng ${c.month} · năm ${c.year}`,
      year: (y) => `Năm ${y}`,
      kindWord: (good) => (good ? "Hoàng đạo" : "Hắc đạo"),
      godLine: (g, good) => `${g} ${good ? "hoàng đạo" : "hắc đạo"}`,
      mascotName: { ngo: "bé Ngọ", mui: "bé Mùi" },
      hello: (n) => `Chào anh! Em là ${n}, linh vật của năm.`,
      hintKey: " Bấm Ctrl K để tìm nhanh mọi thứ nhé.", hintTouch: " Chạm kính lúp để tìm nhanh mọi thứ nhé.",
      occ: {
        tet: ["Tết Nguyên Đán", "Chúc mừng năm mới! An khang thịnh vượng."],
        tetSoon: ["Tết Nguyên Đán", "Sắp Tết rồi! Nhà mình dọn dẹp, sắm Tết chưa?"],
        tetduonglich: ["Tết Dương lịch", "Chúc mừng năm mới dương lịch!"],
        giotohungvuong: ["Giỗ Tổ Hùng Vương", "Uống nước nhớ nguồn."],
        thongnhat: ["Thống nhất · 1/5", "Mừng ngày Thống nhất và Quốc tế Lao động."],
        vulan: ["Lễ Vu Lan", "Mùa báo hiếu, nhớ gọi cho ba mẹ nhé."],
        quockhanh: ["Quốc khánh", "Mừng Quốc khánh 2/9!"],
        trungthu: ["Tết Trung thu", "Trung thu vui vẻ, nhớ phần bánh cho em!"],
        phunu: ["Ngày Phụ nữ Việt Nam", "Chúc mừng ngày 20/10!"],
        nhagiao: ["Ngày Nhà giáo Việt Nam", "Tri ân thầy cô ngày 20/11."],
        noel: ["Giáng sinh", "Giáng sinh an lành!"],
        "mua-mua": ["Mùa mưa", "Trời mưa, nhớ mang áo mưa nhé."],
      },
      about: {
        today: "Giờ, ngày dương và âm, can chi, ngày tốt xấu từ QMystic, thời tiết TP.HCM lúc này và ngày lễ sắp tới.",
        prices: "Tỷ giá USD, vàng miếng SJC và xăng E10 RON 95-V. Mỗi dòng ghi nguồn; tăng giảm so với đầu ngày, xăng so với kỳ điều chỉnh trước.",
        world: "Vàng, dầu thô, chỉ số USD và Bitcoin từ TradingView. Bản mẫu dùng số minh họa.",
        brokers: "Bảng giá của các công ty chứng khoán.",
        calendar: "Lịch tháng với ngày âm dưới mỗi ngày dương; chấm vàng là ngày hoàng đạo. Chi tiết ngày lấy từ QMystic.",
        rain: "Dự báo mưa TP.HCM: tóm tắt 6 giờ tới, ba ngày và từng khung giờ; bản đồ Windy mô hình ECMWF.",
        newsDom: "Tin mới từ VnExpress, cập nhật mỗi 15 phút.",
        newsWorld: "Tin thế giới từ Google News, cập nhật mỗi 15 phút.",
      },
    },
    en: {
      rainNext: "Chance of rain · next 12 h", showers: "Showers",
      door: "Front door", doorAbout: "Every shortcut of the house in one place: apps built at home, self-hosted apps, AI assistants and the Đu đỉnh channel. The dot beside an icon is its status.",
      grp: { own: "Built at home", selfhost: "Self-hosted", ai: "AI & Đu đỉnh" },
      grpNote: { own: "QHome's own apps", selfhost: "Installed from open-source projects" },
      jump: { top: "Overview", apps: "Apps", markets: "Markets", overview: "Calendar", news: "News" },
      cal: "Calendar & rain", good: "Good for", bad: "Avoid", truc: "Day officer", dirs: "Good directions", elem: "Element", tomorrow: "Tomorrow",
      legendGood: "Auspicious day", legendEv: "Holiday", mockMonth: "The mockup has lunar data from January 2026 to December 2027",
      month: (m, y) => new Date(Date.UTC(y, m - 1, 1)).toLocaleDateString("en-GB", { month: "long", year: "numeric", timeZone: "UTC" }), latestVideo: "Latest · {n} days ago", ddShort: "{n} days", ddAgo: "{n} days ago",
      vsAdjust: "since last change", vsStart: "since morning", freshRule: "Figures older than 30 minutes are marked “Stale”.", lastCheck: "Last check",
      tooOld: "too old to tell", product: "Software", kind: "Kind",
      offlineRetry: "Reconnect", offChecking: "Checking the connection…", offStill: "Checked at {t}: still offline",
      lost: "Maybe you were looking for:", release: "Release notes",
      home: "Back home", tvNote: "TradingView ticker goes here · sample values", windyNote: "Windy rain map (ECMWF)",
      refreshed: "Data refreshed", hourly: "Chance of rain by hour", resp: "Response", ms: "{n} ms",
      lunarYear: "Lunar year", countdownTo: "Countdown", close: "Close", status: "Status",
      fam: { up: "Fast", slow: "A bit slow", down: "Down", unknown: "Unknown" },
      famTh: { up: "under 400 ms", slow: "400 ms or more", down: "no answer", unknown: "no result for 3 min" },
      allGood: "All good at home", needLook: "{n} services need a look", moreLook: "+{n} to check", shortSt: { down: "{n} down", slow: "{n} slow", unknown: "{n} unknown" }, running: "{up}/{all} up", checkEvery: "Checked every 60 s",
      downSince: "{x} not answering since {t}", downFor: "{n} min so far · last check {t}",
      slowNow: "{x} a bit slow · {ms} ms", unknownNow: "{x} unknown · no result for {n} min",
      checking: "Checking…", stillDown: "Checked again at {t}: still not answering",
      ago: "{n} min ago", sheet: "Quick controls", noPage: "No page at",
      more: "Today's details", mascot: "Mascot",
      source: "qdash source code", sourceNote: "QHome's home page rewritten in Rust, open source (Apache-2.0).",
      now: "Now", today: "Today",
      kindOwn: "Built at home", kindSelf: "Self-hosted",
      wd: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
      wdS: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
      mon: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
      monL: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
      dateLong: (d) => `${L.en.wd[d.wd]}, ${d.d} ${L.en.monL[d.m - 1]} ${d.y}`,
      dateShort: (d) => `${L.en.wdS[d.wd]} ${d.d} ${L.en.mon[d.m - 1]}`,
      dateEv: (d, thisYear) => `${d.d} ${L.en.mon[d.m - 1]}${thisYear ? "" : " " + d.y}`,
      lunarLong: (l) => `${ord(l.d)} day of the ${ord(l.m)} lunar month`,
      lunarShort: (l) => `Lunar ${l.d}/${l.m}`,
      canchi: (c) => `Sexagenary (can chi): day ${c.day} · month ${c.month} · year ${c.year}`,
      year: (y) => `Year of ${y}`,
      kindWord: (good) => (good ? "Auspicious day" : "Inauspicious day"),
      kindShort: (good) => (good ? "Auspicious" : "Inauspicious"), // compact row below 360 px only
      godLine: (g, good) => `${g} · ${good ? "auspicious" : "inauspicious"}`,
      mascotName: { ngo: "Ngọ the foal", mui: "Mùi the kid goat" },
      hello: (n) => `Hi! I'm ${n}, the mascot of the year.`,
      hintKey: " Press Ctrl K to find anything fast.", hintTouch: " Tap the magnifier to find anything fast.",
      occ: {
        tet: ["Tết (Lunar New Year)", "Happy Lunar New Year! Peace and prosperity."],
        tetSoon: ["Tết (Lunar New Year)", "Tết is almost here! Is the house ready?"],
        tetduonglich: ["New Year's Day", "Happy New Year!"],
        giotohungvuong: ["Hùng Kings' Day", "Remember where the water comes from."],
        thongnhat: ["Reunification · May Day", "Happy Reunification Day and Labour Day."],
        vulan: ["Vu Lan (Parents' Day)", "A season to thank your parents. Give them a call."],
        quockhanh: ["National Day", "Happy National Day, 2 September!"],
        trungthu: ["Mid-Autumn Festival", "Happy Mid-Autumn! Save me a mooncake."],
        phunu: ["Vietnamese Women's Day", "Happy 20 October!"],
        nhagiao: ["Teachers' Day", "Thank you, teachers, on 20 November."],
        noel: ["Christmas", "Merry Christmas!"],
        "mua-mua": ["Rainy season", "It's raining: take a raincoat."],
      },
      about: {
        today: "Time, solar and lunar date, can chi, good and bad days from QMystic, Ho Chi Minh City weather now and the next holidays.",
        prices: "USD rate, SJC gold bar and E10 RON 95-V petrol. Each line names its source; change since this morning, petrol since the last adjustment.",
        world: "Gold, crude oil, the USD index and Bitcoin from TradingView. The mockup shows sample values.",
        brokers: "The brokers' trading boards.",
        calendar: "Month view with the lunar day under each solar day; a gold dot marks an auspicious day. Day details come from QMystic.",
        rain: "Rain forecast for Ho Chi Minh City: next 6 hours, three days and by hour; Windy map with the ECMWF model.",
        newsDom: "Latest headlines from VnExpress, refreshed every 15 minutes.",
        newsWorld: "World headlines from Google News, refreshed every 15 minutes.",
      },
    },
  };
  const LL = () => L[S.lang];
  function ord(n) { const s = ["th", "st", "nd", "rd"], v = n % 100; return n + (s[(v - 20) % 10] || s[v] || s[0]); }

  /* ---------- apps: a config block per app (kind decides the group; a new app is a block, not code) ---------- */
  // R1 reads these from qdash.toml; `kind` is "own" (built at home) or "selfhost" (installed from another project).
  const APP_CFG = [
    { id: "astro", kind: "own", icon: "qmystic.svg" },
    { id: "law", kind: "own", icon: "qlaw.svg" },
    { id: "plans", kind: "own", iconLight: "../brand/qn-mark-flat-on-light.svg" }, // the dark mark washes out on a pale tile (D0-5 N5)
    { id: "stocks", kind: "own" },
    { id: "pass", kind: "selfhost" },
    { id: "files", kind: "selfhost" },
    { id: "photos", kind: "selfhost" },
    { id: "music", kind: "selfhost" },
    { id: "films", kind: "selfhost" },
  ];
  const APPS = APP_CFG.map((a) => ({ ...C.services.find((s) => s.id === a.id), ...a }));

  /* ---------- lunar calendar (2026–2027) ---------- */
  // First day of each lunar month in Vietnam (UTC+7) and its lunar month and year. The mockup hard-codes this table;
  // R1 computes it on the server (clean-room lunar function, RQ-04/ARCHITECTURE-D0). No leap month in 2026–2027.
  const LM = [["2026-01-19", 12, 2025], ["2026-02-17", 1, 2026], ["2026-03-19", 2, 2026], ["2026-04-17", 3, 2026], ["2026-05-17", 4, 2026],
    ["2026-06-15", 5, 2026], ["2026-07-14", 6, 2026], ["2026-08-13", 7, 2026], ["2026-09-11", 8, 2026], ["2026-10-10", 9, 2026],
    ["2026-11-09", 10, 2026], ["2026-12-09", 11, 2026], ["2027-01-08", 12, 2026], ["2027-02-06", 1, 2027], ["2027-03-08", 2, 2027],
    ["2027-04-07", 3, 2027], ["2027-05-06", 4, 2027], ["2027-06-05", 5, 2027], ["2027-07-04", 6, 2027], ["2027-08-02", 7, 2027],
    ["2027-09-01", 8, 2027], ["2027-09-30", 9, 2027], ["2027-10-29", 10, 2027], ["2027-11-28", 11, 2027], ["2027-12-28", 12, 2027],
    ["2028-01-26", 1, 2028]].map(([s, m, y]) => [Date.parse(s + "T00:00:00Z") / 864e5, m, y]);
  const LM_FIRST = LM[0][0], LM_LAST = LM[LM.length - 1][0];
  // day number = days since 1970-01-01 in Ho Chi Minh City
  const dayNo = (ms) => Math.floor((ms + 7 * 3600e3) / 864e5);
  const solarOf = (dn) => { const d = new Date(dn * 864e5); return { y: d.getUTCFullYear(), m: d.getUTCMonth() + 1, d: d.getUTCDate(), wd: d.getUTCDay() }; };
  function lunarOf(dn) {
    if (dn < LM_FIRST || dn >= LM_LAST + 29) return null;
    let i = LM.length - 1; while (LM[i][0] > dn) i--;
    return { d: dn - LM[i][0] + 1, m: LM[i][1], y: LM[i][2] };
  }
  const CAN = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"];
  const CHI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];
  const yearName = (y) => `${CAN[(y + 6) % 10]} ${CHI[(y + 8) % 12]}`;
  // Twelve day spirits from Thanh Long; the first day spirit of a month starts at Tý (months 1, 7), Dần (2, 8) … Tuất (6, 12).
  const GODS = ["Thanh Long", "Minh Đường", "Thiên Hình", "Chu Tước", "Kim Quỹ", "Bảo Quang", "Bạch Hổ", "Ngọc Đường", "Thiên Lao", "Huyền Vũ", "Tư Mệnh", "Câu Trần"];
  const GOOD_GODS = new Set([0, 1, 4, 5, 7, 10]);
  function dayInfo(dn) {
    const l = lunarOf(dn); if (!l) return null;
    const jd = dn + 2440588, dayChi = (jd + 1) % 12;
    const god = (dayChi - ((l.m - 1) % 6) * 2 + 24) % 12;
    const mCan = ((((l.y + 6) % 10) % 5) * 2 + 2 + l.m - 1) % 10;
    return { lunar: l, good: GOOD_GODS.has(god), god: GODS[god],
      canchi: { day: `${CAN[(jd + 9) % 10]} ${CHI[dayChi]}`, month: `${CAN[mCan]} ${CHI[(l.m + 1) % 12]}`, year: yearName(l.y) } };
  }

  /* ---------- occasions (config: date rule → occasion; the owner adds family days here in R1) ---------- */
  // solar: [month, day] ranges; lunar: [month, day] ranges (wrap over the new year allowed); main = the day counted down to.
  const OCCASIONS = [
    { id: "tet", lunar: [[12, 23], [1, 7]], main: { lunar: [1, 1] }, fx: "mai", acc: "acc-tet", deco: "deco-tet", ico: "mai" },
    { id: "tetduonglich", solar: [[12, 31], [1, 1]], main: { solar: [1, 1] }, fx: "spark", acc: "acc-tetduonglich", ico: "spark" },
    { id: "giotohungvuong", lunar: [[3, 10], [3, 10]], main: { lunar: [3, 10] }, fx: "spark", acc: "acc-giotohungvuong", ico: "drum" },
    { id: "thongnhat", solar: [[4, 30], [5, 1]], main: { solar: [4, 30] }, fx: "star", acc: "acc-quockhanh", ico: "star" },
    { id: "vulan", lunar: [[7, 15], [7, 15]], main: { lunar: [7, 15] }, fx: "petal", acc: "acc-vulan", ico: "rose" },
    { id: "quockhanh", solar: [[9, 2], [9, 2]], main: { solar: [9, 2] }, fx: "star", acc: "acc-quockhanh", ico: "star" },
    { id: "trungthu", lunar: [[8, 12], [8, 18]], main: { lunar: [8, 15] }, fx: "lantern", acc: "acc-trungthu", deco: "deco-trungthu", ico: "lantern" },
    { id: "phunu", solar: [[10, 20], [10, 20]], main: { solar: [10, 20] }, fx: "petal", acc: "acc-phunu", ico: "flower" },
    { id: "nhagiao", solar: [[11, 20], [11, 20]], main: { solar: [11, 20] }, fx: "petal", acc: "acc-nhagiao", ico: "flower" },
    { id: "noel", solar: [[12, 24], [12, 25]], main: { solar: [12, 25] }, fx: "snow", acc: "acc-noel", deco: "deco-noel", ico: "bauble" },
    // light rain in the rainy season (May–November), only when the weather is rain
    { id: "mua-mua", rainy: [5, 11], fx: "rain", acc: "acc-muamua", deco: "deco-rain" },
  ];
  const OCC = Object.fromEntries(OCCASIONS.map((o) => [o.id, o]));
  const inPair = (v, a, b) => { const k = (x) => x[0] * 100 + x[1]; return k(a) <= k(b) ? k(v) >= k(a) && k(v) <= k(b) : k(v) >= k(a) || k(v) <= k(b); };
  function occasionOn(o, dn, raining) {
    if (o.rainy) { const m = solarOf(dn).m; return raining && m >= o.rainy[0] && m <= o.rainy[1]; }
    if (o.solar) { const s = solarOf(dn); return inPair([s.m, s.d], o.solar[0], o.solar[1]); }
    const l = lunarOf(dn); return !!l && inPair([l.m, l.d], o.lunar[0], o.lunar[1]);
  }
  function isMain(o, dn) {
    if (!o.main) return false;
    if (o.main.solar) { const s = solarOf(dn); return s.m === o.main.solar[0] && s.d === o.main.solar[1]; }
    const l = lunarOf(dn); return !!l && l.m === o.main.lunar[0] && l.d === o.main.lunar[1];
  }
  // Coming days for the countdown: an occasion in progress first, then the next main days.
  function upcoming(dn, n) {
    const out = [], cur = OCCASIONS.find((o) => o.main && occasionOn(o, dn));
    if (cur && !isMain(cur, dn)) out.push({ o: cur, dn, now: true });
    for (let k = dn; k < dn + 400 && out.length < n; k++) for (const o of OCCASIONS) if (isMain(o, k) && out.length < n && !out.some((x) => x.o === o)) out.push({ o, dn: k });
    return out;
  }

  /* ---------- icons (24 px grid, 1.75 stroke, drawn for this mockup) ---------- */
  const IC = {
    sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4"/>',
    moon: '<path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z"/>',
    auto: '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5v17A8.5 8.5 0 0 0 12 3.5z" fill="currentColor" stroke="none"/>',
    fx: '<path d="M12 3l1.6 4.4L18 9l-4.4 1.6L12 15l-1.6-4.4L6 9l4.4-1.6z"/><path d="M18.5 15l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8z"/>',
    paw: '<ellipse cx="12" cy="15.5" rx="4.6" ry="3.8"/><circle cx="6.2" cy="10.2" r="1.9"/><circle cx="9.6" cy="6.6" r="1.9"/><circle cx="14.4" cy="6.6" r="1.9"/><circle cx="17.8" cy="10.2" r="1.9"/>',
    search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>',
    refresh: '<path d="M20 11a8 8 0 0 0-14.5-4.5M4 4v3.5h3.5M4 13a8 8 0 0 0 14.5 4.5M20 20v-3.5h-3.5"/>',
    up: '<path d="M12 19V5M6 11l6-6 6 6"/>',
    beer: '<path d="M6 7h10v12a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2z"/><path d="M16 10h2a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2h-2M6 7a3 3 0 0 1 4-2.8A3 3 0 0 1 15 5a2 2 0 0 1 1 2M9.5 11v6M12.5 11v6"/>',
    chev: '<path d="m9 6 6 6-6 6"/>',
    chevd: '<path d="m6 9 6 6 6-6"/>',
    chevl: '<path d="m15 6-6 6 6 6"/>',
    info: '<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5M12 7.6v.2"/>',
    sliders: '<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',
    x: '<path d="M6 6l12 12M18 6 6 18"/>',
    drop: '<path d="M12 3.5s6 6.4 6 10.5a6 6 0 0 1-12 0c0-4.1 6-10.5 6-10.5z"/>',
    wind: '<path d="M3 9h11a2.5 2.5 0 1 0-2.5-2.5M3 15h15a2.5 2.5 0 1 1-2.5 2.5M3 12h7"/>',
    therm: '<path d="M14 14.8V5a2 2 0 0 0-4 0v9.8a4 4 0 1 0 4 0z"/>',
    sunset: '<path d="M3 18h18M7 18a5 5 0 0 1 10 0M12 4v6M9 7l3 3 3-3M4.5 11.5l1.4 1M19.5 11.5l-1.4 1"/>',
    sunrise: '<path d="M3 18h18M7 18a5 5 0 0 1 10 0M12 10V4M9 7l3-3 3 3M4.5 11.5l1.4 1M19.5 11.5l-1.4 1"/>',
    ext: '<path d="M14 5h5v5M19 5l-8 8M18 14v4a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h4"/>',
    grid: '<rect x="4" y="4" width="6.5" height="6.5" rx="2"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="2"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="2"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="2"/>',
    chart: '<path d="M4 19h16M6 15l4-4 3 3 5-6"/><path d="M15 8h3v3"/>',
    news: '<rect x="4" y="5" width="16" height="14" rx="2.5"/><path d="M8 9h8M8 12.5h8M8 16h5"/>',
    home: '<path d="M4 11l8-6.5 8 6.5M6.5 9.5V19h11V9.5"/><path d="M10 19v-5h4v5"/>',
    cal: '<rect x="4" y="5.5" width="16" height="14.5" rx="2.5"/><path d="M8 3.5v4M16 3.5v4M4 10h16"/>',
    empty: '<rect x="4" y="6" width="16" height="12" rx="2.5"/><path d="M8 12h8" stroke-dasharray="2 2.5"/>',
    offline: '<path d="M2.5 9a14 14 0 0 1 19 0M5.5 12.5a9.5 9.5 0 0 1 13 0M9 16a4.5 4.5 0 0 1 6 0M12 19.5v.1M3 3l18 18"/>',
    check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
    help: '<circle cx="12" cy="12" r="8.5"/><path d="M9.6 9.4a2.5 2.5 0 1 1 3.4 2.3c-.6.3-1 .8-1 1.5v.6M12 16.6v.2"/>',
    globe: '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.5 2.6 3.5 5.4 3.5 8.5s-1 5.9-3.5 8.5c-2.5-2.6-3.5-5.4-3.5-8.5s1-5.9 3.5-8.5z"/>',
    code: '<path d="m8.5 7-5 5 5 5M15.5 7l5 5-5 5M13.5 4.5l-3 15"/>',
  };
  const ic = (n, cls = "ico") => `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true">${IC[n]}</svg>`;
  // Occasion glyphs (filled, colour) for the countdown.
  const EVI = {
    bauble: '<path d="M12 3.5v2.5" stroke="#9a7a2a" stroke-width="1.6"/><rect x="10" y="5.5" width="4" height="2.6" rx=".8" fill="#c9a23a"/><circle cx="12" cy="14.2" r="6.4" fill="#c73a2e"/><path d="M6.6 12.6c3.4 1.5 7.4 1.5 10.8 0" stroke="#f6d27a" stroke-width="1.3" fill="none"/>',
    spark: '<path d="M12 2.5l1.7 6.3 6.3 1.7-6.3 1.7L12 18.5l-1.7-6.3L4 10.5l6.3-1.7z" fill="#d4952a"/><circle cx="18.5" cy="18.5" r="1.6" fill="#5fae96"/><circle cx="5.5" cy="19" r="1.1" fill="#e46b5b"/>',
    mai: '<g fill="#ffd451">' + [0, 72, 144, 216, 288].map((a) => `<ellipse cx="12" cy="6.6" rx="3.3" ry="4.4" transform="rotate(${a} 12 12)"/>`).join("") + '</g><circle cx="12" cy="12" r="2.4" fill="#d9481f"/>',
    star: '<circle cx="12" cy="12" r="9" fill="#d23a2f"/><path d="M12 6.2l1.6 4.4h4.7l-3.8 2.8 1.5 4.5-4-2.8-4 2.8 1.5-4.5-3.8-2.8h4.7z" fill="#ffd451"/>',
    lantern: '<path d="M12 3v2" stroke="#8a5a3e" stroke-width="1.5"/><path d="M12 5l4.6 5.4-1.8 6.6h-5.6l-1.8-6.6z" fill="#e2503f"/><path d="M12 5v12M7.4 10.4h9.2" stroke="#f2c14e" stroke-width="1"/><path d="M10.5 17.5h3l-.5 3h-2z" fill="#f2c14e"/>',
    flower: '<g fill="#ef8fae">' + [0, 72, 144, 216, 288].map((a) => `<ellipse cx="12" cy="7" rx="3" ry="4.2" transform="rotate(${a} 12 12)"/>`).join("") + '</g><circle cx="12" cy="12" r="2.2" fill="#f7c948"/>',
    rose: '<circle cx="12" cy="11" r="6" fill="#d8566b"/><path d="M12 7.5a3.5 3.5 0 0 1 3 4.8M9 10.5a3.2 3.2 0 0 0 4.6 3" stroke="#f6b9c3" stroke-width="1.2" fill="none"/><path d="M12 17v4M12 19l3-2" stroke="#5f9e6e" stroke-width="1.5"/>',
    drum: '<circle cx="12" cy="12" r="8.6" fill="#b88a3a"/><circle cx="12" cy="12" r="6.2" fill="none" stroke="#f2d98a" stroke-width="1"/><path d="M12 8.2l1 2.8 2.9.1-2.3 1.8.8 2.8-2.4-1.7-2.4 1.7.8-2.8-2.3-1.8 2.9-.1z" fill="#f2d98a"/>',
  };
  const evi = (k) => `<svg viewBox="0 0 24 24" aria-hidden="true">${EVI[k] || EVI.spark}</svg>`;

  /* ---------- time (Ho Chi Minh City, UTC+7, independent of the browser zone) ---------- */
  const nowMs = () => S.t0 + (Date.now() - S.start);
  const ict = (ms) => new Date(ms + 7 * 3600e3);
  const hm = (s) => { const [h, m] = s.split(":").map(Number); return h * 60 + m; };
  const minsOf = (ms) => { const d = ict(ms); return d.getUTCHours() * 60 + d.getUTCMinutes() + d.getUTCSeconds() / 60; };
  const RISE = hm(C.sun.rise), SET = hm(C.sun.set);
  const MOONRISE = (RISE + C.moon.phase * 1440) % 1440;
  function slotAt(m) {
    if (S.skyParam !== "auto") return S.skyParam;
    if (m >= RISE - 50 && m < RISE + 45) return "dawn";
    if (m >= RISE + 45 && m < SET - 75) return "day";
    if (m >= SET - 75 && m < SET) return "golden";
    if (m >= SET && m < SET + 55) return "dusk";
    return "night";
  }
  function greetKey(m) {
    const h = m / 60;
    if (h >= 4 && h < 6) return "dawn";
    if (h >= 6 && h < 11) return "morning";
    if (h >= 11 && h < 13) return "noon";
    if (h >= 13 && h < 18) return "afternoon";
    if (h >= 18 && h < 22.5) return "evening";
    return "night";
  }
  const isDarkBySun = (m) => m < RISE || m >= SET;
  const pad = (n) => String(n).padStart(2, "0");
  const today = () => dayNo(nowMs());
  const raining = () => slotAt(minsOf(nowMs())) === "rain";
  // occasion: ?occasion=auto (from `now`), none, or an id; effects follow it
  function currentOccasion() {
    if (S.occParam === "none") return null;
    if (S.occParam !== "auto") return OCC[S.occParam] || null;
    const dn = today();
    return OCCASIONS.find((o) => occasionOn(o, dn, raining())) || null;
  }
  // mascot of the zodiac year: changes at Tết (6/2/2027), not on 1 January
  const mascotId = () => { const l = lunarOf(today()); return l && l.y >= 2027 ? "mui" : "ngo"; };

  /* ---------- theme, effects, flags ---------- */
  function resolvedTheme() { return S.themePref === "auto" ? (isDarkBySun(minsOf(nowMs())) ? "dark" : "light") : S.themePref; }
  function applyFlags() {
    const th = resolvedTheme();
    html.dataset.theme = th;
    html.dataset.fx = S.fx;
    html.dataset.may = S.may;
    html.dataset.reduced = S.reduced ? "1" : "0";
    html.dataset.state = S.state;
    html.lang = S.lang;
    // theme-color and favicon follow the theme (borrowed from H2 and H3)
    const meta = $('meta[name="theme-color"]'); if (meta) meta.content = th === "dark" ? "#070a09" : "#eef6f2";
    const fav = $('link[rel="icon"]'); if (fav) fav.href = Q.brandBase + markFile();
    // header and footer marks: the silver "N" of the dark mark washes out on the mint canvas
    document.querySelectorAll("img.qn-mk").forEach((i) => { i.src = Q.brandBase + markFile(); });
  }
  function markFile() { return html.dataset.theme === "dark" ? "qn-mark-small.svg" : "qn-mark-small-on-light.svg"; }
  const motionOK = () => S.fx === "on" && !S.idle;

  /* ---------- art: scenes and mascots are inline SVG (fetched once, then inserted into the page) ---------- */
  // The mockup fetches art/*.svg so the files stay editable on their own; R0 inlines them into the HTML at build time.
  // Inline SVG lets CSS custom properties (--scene-*, --m-*, --acc-*) tint them per time slot and theme.
  // Known files only, so no request ever 404s. A missing file falls back to a simple drawn placeholder with the same ids.
  const ART_FILES = new Set(["scene-day-city", "scene-night-country", "mascot-ngo", "mascot-mui", "acc-tet", "acc-noel", "acc-quockhanh", "acc-trungthu", "acc-tetduonglich", "acc-giotohungvuong", "acc-vulan", "acc-phunu", "acc-nhagiao", "acc-muamua", "deco-tet", "deco-trungthu", "deco-noel", "deco-rain"]);
  const ART = {};
  function art(name) {
    if (!ART[name]) ART[name] = ART_FILES.has(name)
      ? fetch(`art/${name}.svg`).then((r) => (r.ok ? r.text() : "")).catch(() => "")
      : Promise.resolve("");
    return ART[name];
  }
  const svgInner = (txt) => { const m = /<svg[^>]*>([\s\S]*)<\/svg>/.exec(txt || ""); return m ? m[1] : ""; };
  function placeholderScene(day) {
    const sky = day ? ["#C3E5D6", "#DDF1E8", "#EEF6F2"] : ["#070A09", "#0B1311", "#14211E"];
    let far = "", near = "", x = 0, s = 7;
    const R = () => { s = (s * 9301 + 49297) % 233280; return s / 233280; };
    while (x < 1440) { const w = 40 + R() * 60, h = 90 + R() * 70; far += `M${x} 360V${360 - h}h${w}V360Z`; x += w + 4; }
    x = 0; while (x < 1440) { const w = 30 + R() * 50, h = 30 + R() * 50; near += `M${x} 360V${360 - h}h${w}V360Z`; x += w + 2; }
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1440 360" preserveAspectRatio="xMidYMax slice"><defs><linearGradient id="ph-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--scene-sky-top, ${sky[0]})"/><stop offset=".6" stop-color="var(--scene-sky-mid, ${sky[1]})"/><stop offset="1" stop-color="var(--scene-sky-bot, ${sky[2]})"/></linearGradient></defs>
      <rect id="sky" width="1440" height="360" fill="url(#ph-sky)"/>${day ? '<g id="sun"><circle cx="872" cy="96" r="30" fill="var(--scene-sun, #FFF5DA)"/></g>' : '<g id="moon"><circle cx="878" cy="86" r="25" fill="var(--scene-moon, #EDE5CF)"/></g>'}
      <g id="far"><path d="${far}" fill="var(--scene-far, ${day ? "#B4DAC9" : "#0D1714"})"/></g><g id="near"><path d="${near}" fill="var(--scene-near, ${day ? "#8DC4AF" : "#1C2D27"})"/></g><g id="window"></g><g id="fireflies"></g></svg>`;
  }
  function placeholderMascot() {
    return '<svg viewBox="0 0 120 120"><g id="body"><ellipse cx="60" cy="62" rx="34" ry="32" fill="#EDB98A" stroke="#6E4630" stroke-width="2.2"/></g><g id="eyes"><circle cx="48" cy="58" r="5" fill="#3A2620"/><circle cx="72" cy="58" r="5" fill="#3A2620"/></g><g id="acc"></g></svg>';
  }
  const sceneFile = () => (resolvedTheme() === "dark" ? "scene-night-country" : "scene-day-city");
  async function loadScene() {
    const name = sceneFile(), txt = await art(name);
    const host = $("#scene-art"); if (!host || host.dataset.art === name) return;
    host.innerHTML = txt || placeholderScene(name === "scene-day-city");
    host.dataset.art = name;
    placeSky();
  }
  // Theme change swaps the scene synchronously when its file is already cached.
  let SCENE_TXT = {};
  function sceneNow() {
    const name = sceneFile(), host = $("#scene-art");
    if (!host || host.dataset.art === name) return;
    if (SCENE_TXT[name] != null) { host.innerHTML = SCENE_TXT[name] || placeholderScene(name === "scene-day-city"); host.dataset.art = name; placeSky(); }
    else loadScene();
  }
  function preloadScenes() {
    ["scene-day-city", "scene-night-country"].forEach((n) => art(n).then((t) => { SCENE_TXT[n] = t; }));
  }

  /* ---------- sky: time slot, sun or moon on its arc (redrawn every five minutes; never animated continuously) ---------- */
  let slot = null;
  // Arc across the scene's 1440 × 360 view box: rises at the left edge, top at the middle, sets at the right.
  // Side by side (≥ 1100 px) the cards cover the upper sky, so the sun and the moon travel low over the
  // skyline, inside the band that stays visible under the cards; narrower layouts use the full arc.
  const arcXY = (f) => { const k = Math.sin(Math.PI * Math.min(1, Math.max(0, f))), low = innerWidth >= 1100;
    return [150 + f * 1140, low ? 250 - k * 50 : 214 - k * 160]; };
  function placeSky() {
    const sc = $("#scene"); if (!sc) return;
    const m = minsOf(nowMs());
    slot = slotAt(m);
    sc.dataset.slot = slot; html.dataset.slot = slot;
    const svg = $("#scene-art svg"); if (!svg) return;
    const sun = $("#sun", svg), moon = $("#moon", svg);
    const fSun = (m - RISE) / (SET - RISE);
    if (sun) {
      const up = fSun > -0.04 && fSun < 1.04 && slot !== "rain" && slot !== "night";
      const [x, y] = arcXY(fSun);
      sun.setAttribute("transform", `translate(${(x - 872).toFixed(1)} ${(y - 96).toFixed(1)})`);
      sun.style.display = up ? "" : "none";
    }
    if (moon) {
      let mm = m - MOONRISE; if (mm < 0) mm += 1440;
      const fMoon = mm / 720, spot = slot === "rain" ? null : moonSpot(svg, fMoon > 0 && fMoon < 1 ? fMoon : 0.62);
      if (spot) moon.setAttribute("transform", spot[2] === 1 ? `translate(${(spot[0] - 878).toFixed(1)} ${(spot[1] - 86).toFixed(1)})`
        : `translate(${spot[0].toFixed(1)} ${spot[1].toFixed(1)}) scale(${spot[2].toFixed(3)}) translate(-878 -86)`);
      svg.style.overflow = spot && spot[1] < 0 ? "visible" : ""; // the strip above the cards lies above the art box
      moon.style.display = spot ? "" : "none";
      moonPhase(moon);
    }
  }
  // The moon only goes where the night art leaves clear sky (D0-5 M1, M2): a few x slots between the tree crowns,
  // each with the top of the skyline under it (view-box units, measured from the art), chosen by the hour, and placed
  // in the band between what covers the sky (the header on narrow screens, the cards side by side) and the skyline.
  const MOON_SLOTS = [[330, 242], [720, 231], [920, 247], [1120, 245]], MOON_R = 25;
  function moonSpot(svg, f) {
    const ctm = svg.getScreenCTM(), heroEl = $(".hero"), hdrEl = $("#hdr"), todayEl = $("#today"), appsEl = $("#apps");
    if (!ctm) return null;
    const nf = $("#nf");
    if (nf && !todayEl) { // 404 page (D0-6 N1): the moon only where there is open sky beside the card, never behind it
      const r = nf.getBoundingClientRect(), room = innerWidth - r.right;
      if (innerWidth < 1100 || room < 160) return null;
      const sc = Math.min(1, 48 / (2 * MOON_R * ctm.a));
      return [(r.right + room / 2 - ctm.e) / ctm.a, (Math.max(110, r.top + 40) - ctm.f) / ctm.a, sc];
    }
    if (!heroEl || !hdrEl || !todayEl || !appsEl) return null;
    const k = ctm.a, vbY = (y) => (y - ctm.f) / k, scrX = (x) => ctm.e + x * k, scrY = (y) => ctm.f + y * k;
    const hero = heroEl.getBoundingClientRect(), wide = innerWidth >= 1100, tt = currentOccasion() && currentOccasion().id === "trungthu", ring = wide && tt ? 50 : MOON_R;
    const top = wide ? Math.max(todayEl.getBoundingClientRect().bottom, appsEl.getBoundingClientRect().bottom) : hero.top + hdrEl.offsetHeight;
    const mb = !wide && $(".mascot__btn") ? $(".mascot__btn").getBoundingClientRect() : null;
    const fit = (rr) => MOON_SLOTS.map(([x, sky]) => {
      const sx = scrX(x), sr = MOON_R * k, lo = vbY(top) + rr + 4, hi = sky - MOON_R - 3;
      if (sx - sr < 8 || sx + sr > innerWidth - 8 || lo > hi) return null;
      if (mb && sx + sr > mb.left - 4 && sx - sr < mb.right + 4) return null;
      const y = wide ? lo + (hi - lo) * 0.25 : (lo + hi) / 2;
      if (wide && scrY(y) + sr > innerHeight - 6) return null; // side by side the band under the cards must be on the first screen
      return [x, y, 1];
    }).filter(Boolean);
    if (!wide) {
      // Narrow screens (D0-6 N3): one fixed spot at the left of the strip, over open fields (view-box x 300 to 470, far
      // hills no higher than y 242), so the hint bubble can start right of it and never covers it (fitScene).
      const x = Math.min(460, Math.max(330, (20 + MOON_R * k - ctm.e) / k)), lo = vbY(top) + MOON_R + 4, hi = 242 - MOON_R - 3;
      return lo <= hi && scrX(x) - MOON_R * k >= 6 ? [x, (lo + hi) / 2, 1] : null;
    }
    let ok = fit(ring); if (!ok.length && ring > MOON_R) ok = fit(MOON_R); // Trung thu: the ring may tuck under a card, the moon never
    if (ok.length) return ok[Math.min(ok.length - 1, Math.floor(f * ok.length))];
    if (!wide) return null;
    // Short desktop windows (D0-6 M1): the band under the cards is below the fold, so the moon goes into the free strip
    // between the top bar and the cards, over the "Cửa chính" card, clear of the mascot, its hint and a corner decoration.
    // Layout values only (padding, offsets): the cards may still be in their entrance transform.
    const y0 = hero.top + hdrEl.offsetHeight, y1 = hero.top + parseFloat(getComputedStyle(heroEl).paddingTop);
    const d = tt ? 100 : 2 * MOON_R, sc = Math.min(1, (y1 - y0 - 10) / (d * k), tt ? 1 : 42 / (d * k));
    if (sc * 2 * MOON_R * k < 22) return null;
    const rS = (d / 2) * sc * k, wrap = $(".today-wrap"), mEl = $(".mascot"), ar = appsEl.getBoundingClientRect();
    const mRight = wrap && mEl ? wrap.getBoundingClientRect().left + mEl.offsetLeft + mEl.offsetWidth : 0;
    const xa = Math.max(mRight + 24, ar.left + 40) + rS, xb = Math.min(ar.right - 40, innerWidth - 216) - rS;
    if (xb < xa) return null;
    return [(xa + (xb - xa) * f - ctm.e) / k, vbY((y0 + y1) / 2), sc];
  }
  // Phase from the lunar day (day 1 = new moon, rằm = full); waxing is lit on the right. One shadow path, no mask.
  function moonPhase(moon) {
    const l = lunarOf(today()), p = l ? (l.d - 1) / 29.53 : C.moon.phase;
    let sh = $(".moon-shade", moon); if (!sh) { moon.insertAdjacentHTML("beforeend", '<path class="moon-shade"/>'); sh = $(".moon-shade", moon); }
    if (Math.abs(p - 0.5) < 0.04) { sh.setAttribute("d", ""); return; }
    const cx = 878, cy = 86, r = MOON_R + 0.5, waxing = p < 0.5, t = r * Math.cos(2 * Math.PI * p) * (waxing ? 1 : -1), pts = [];
    for (let i = 0; i <= 24; i++) { const u = -1 + i / 12, w = Math.sqrt(Math.max(0, 1 - u * u)); pts.push([cx + (waxing ? -r : r) * w, cy + u * r]); }
    for (let i = 24; i >= 0; i--) { const u = -1 + i / 12, w = Math.sqrt(Math.max(0, 1 - u * u)); pts.push([cx + t * w, cy + u * r]); }
    sh.setAttribute("d", "M" + pts.map((q) => q[0].toFixed(1) + " " + q[1].toFixed(1)).join("L") + "Z");
  }
  // Below 1100 px the cards stack: the scene ends just under the Today card, so the launcher sits on the canvas.
  function fitScene() {
    // the hint never runs past the left edge: it gets the room left of the mascot, minus a 12 px inset (D0-4 N10)
    const mb = $(".mascot__btn"), hint = $("#mascothint");
    // side by side it also stays inside the content column: it starts no further left than the Today card (D0-5 N2)
    // layout boxes only (offsetLeft, the untransformed wrap): the mascot and the card may still be in their entrance transform
    const wrap = $(".today-wrap"), mEl = $(".mascot"), wl = wrap ? wrap.getBoundingClientRect().left : 0;
    const colLeft = innerWidth >= 1100 ? wl : 14;
    if (mb && hint) hint.style.maxWidth = innerWidth >= 760 ? Math.max(220, Math.min(560, Math.floor(wl + (mEl ? mEl.offsetLeft : 0) - 2 - colLeft))) + "px" : "";
    const sc = $("#scene"), door = $("#apps"), hero = $(".hero"), box = $("#scene-art"), card = $("#today");
    // Tết (D0-6 N7): while the hint is open, the left corner decoration slides left so its lanterns hang clear of it
    if (hint && mEl && wrap) html.style.setProperty("--tl-dx", Math.min(0, Math.round(wl + mEl.offsetLeft - 2 - hint.offsetWidth - 8 - 192)) + "px");
    if (!sc || !door || !hero) return;
    if (innerWidth >= 1100) { sc.style.height = ""; if (box) box.style.cssText = ""; placeSky(); return; }
    const hr = hero.getBoundingClientRect(), top = door.getBoundingClientRect().top - hr.top;
    sc.style.height = Math.round(top + 28) + "px";
    // Narrow screens (D0-5 M2): the strip between the top bar and the Today card shows the bottom of the scene, the
    // roof and the lit window, with the moon above them; the art is scaled so that the strip holds both.
    if (box && card) {
      const k = Math.max(innerWidth / 1440, innerWidth < 360 ? 0.4 : 0.46), strip = card.getBoundingClientRect().top - hr.top - $("#hdr").offsetHeight;
      const anchor = Math.min(288, 242 + strip / k - 2 * MOON_R - 10); // 242: the far hills under the moon spot (moonSpot)
      box.style.cssText = `top:${Math.round(card.getBoundingClientRect().top - hr.top - anchor * k)}px;bottom:auto;height:${Math.round(360 * k)}px`;
    }
    placeSky();
    // the hint starts right of the moon, so the moon stays in view on a first visit too (D0-6 N3)
    const disc = $("#scene-art #moon circle:nth-of-type(2)");
    if (mb && hint && mEl && disc && $("#scene-art #moon").style.display !== "none") {
      const mLeft = wl + mEl.offsetLeft, from = disc.getBoundingClientRect().right + 10;
      hint.style.maxWidth = Math.max(180, Math.floor(mLeft - 2 - from)) + "px";
    }
  }

  /* ---------- service status (svc=mixed: Ảnh slow 820 ms, Phim down, Nhạc unknown) ---------- */
  const svcName = (id) => T().services.items[id];
  const MIXED = { photos: { s: "slow", ms: 820 }, films: { s: "down", last: "17:11" }, music: { s: "unknown", last: "15:04" } };
  const svcStat = (s) => (S.svc === "mixed" && MIXED[s.id]) || { s: "up", ms: s.ms };
  const statLabel = (st) => LL().fam[st];
  // Status is shape + colour: up = disc, slow = diamond, down = square with a cross, unknown = dashed ring.
  const SHAPE = {
    up: '<circle cx="6" cy="6" r="5" class="sh-up"/>',
    slow: '<path d="M6 .5 11.5 6 6 11.5.5 6z" class="sh-slow"/>',
    down: '<rect x=".8" y=".8" width="10.4" height="10.4" rx="2.6" class="sh-down"/><path d="m4.1 4.1 3.8 3.8m0-3.8L4.1 7.9" class="sh-x"/>',
    unknown: '<circle cx="6" cy="6" r="4.3" class="sh-unk"/>',
  };
  const shape = (st) => `<svg class="sh" viewBox="0 0 12 12" aria-hidden="true">${SHAPE[st]}</svg>`;
  function svcSummary() {
    const n = { up: 0, slow: 0, down: 0, unknown: 0 };
    C.services.forEach((s) => n[svcStat(s).s]++);
    const worst = ["down", "unknown", "slow", "up"].find((k) => n[k]);
    return { n, running: n.up + n.slow, all: C.services.length, worst };
  }
  const host = (u) => u.replace(/^https?:\/\//, "").replace(/\/$/, "");
  function aboutBtn(key, label, cls = "") { return `<button class="about ${cls}" type="button" data-about="${key}" aria-expanded="false" aria-label="${esc(tt(T().controls.about, { x: label }))}">${ic("info")}</button>`; }
  const themeIcon = () => (S.themePref === "auto" ? "auto" : S.themePref === "dark" ? "moon" : "sun");

  /* ---------- header: sticky glass bar from 760 px; on the phone the jump links are a glass bar at the bottom ---------- */
  function renderTopbar() {
    const t = T(), c = t.controls, v = svcSummary(), J = LL().jump;
    const sum = tt(t.services.summary, { up: v.running, all: v.all });
    const list = C.services.map((s) => `${svcName(s.id)[0]}: ${statLabel(svcStat(s).s)}`).join(", ");
    const items = [["top", "home"], ["apps", "grid"], ["markets", "chart"], ["overview", "cal"], ["news", "news"]];
    // DOM order = visual order at every width: brand, sections, then the controls.
    $("#topbar").innerHTML = `
      <a class="brand" href="#top" aria-label="QHome"><img class="qn-mk" src="${Q.brandBase}${markFile()}" alt="" width="34" height="34"><span>${t.brand}</span></a>
      <nav class="jump lg" id="jump" aria-label="${esc(Object.values(J).join(", "))}"><span class="lg__lens" aria-hidden="true"></span>
        ${items.map(([id, i]) => `<a href="#${id}" data-jump="${id}" title="${esc(J[id])}">${ic(i)}<span>${J[id]}</span></a>`).join("")}</nav>
      <div class="hdr__end">
        <button class="chip chip--search press" type="button" data-act="palette" aria-label="${esc(c.searchHint)}" aria-keyshortcuts="Control+K Meta+K">${ic("search")}<span>${c.search}</span><kbd>Ctrl K</kbd></button>
        <a class="chip chip--svc press" href="#apps" data-s="${v.worst}" aria-label="${esc(sum + ". " + list)}">${shape(v.worst)}<span class="long">${sum}</span><span class="short num">${v.running}/${v.all}</span></a>
        <button class="chip chip--icon chip--lang press" type="button" data-act="lang" aria-label="${esc(c.lang)}" lang="${S.lang === "vi" ? "en" : "vi"}"><span class="chip__code">${c.langCode}</span></button>
        <button class="chip chip--icon chip--theme press" type="button" data-act="theme-menu" aria-haspopup="menu" aria-controls="thememenu" aria-expanded="false" aria-label="${esc(c.theme + ": " + (S.themePref === "auto" ? c.autoHint : c[S.themePref]))}">${ic(themeIcon())}</button>
        <button class="chip chip--icon chip--ctl press" type="button" data-act="sheet" aria-haspopup="dialog" aria-controls="sheet" aria-label="${esc(c.expand)}">${ic("sliders")}</button>
      </div>`;
    $("#thememenu").innerHTML = ["light", "dark", "auto"].map((k) => `<button type="button" role="menuitemradio" data-act="theme" data-v="${k}" aria-checked="${S.themePref === k}">${ic(k === "light" ? "sun" : k === "dark" ? "moon" : "auto")}${k === "auto" ? c.autoHint : c[k]}${ic("check", "ico ck")}</button>`).join("");
    $("#thememenu").setAttribute("aria-label", c.theme);
  }

  /* ---------- Today card (glass #1): full on wide screens; two lines plus "details" on the phone ---------- */
  function weatherGlyph(night) {
    const rain = slot === "rain" ? '<path d="M22 54l-3 6M32 54l-3 6M42 54l-3 6" stroke="#5f9bb8" stroke-width="3" stroke-linecap="round"/>' : "";
    const body = slot === "rain" ? "" : night
      ? '<path d="M30 8a13 13 0 1 0 15 17A11 11 0 0 1 30 8z" fill="#efe4bf"/>'
      : '<circle cx="34" cy="20" r="11" fill="#ffc94d"/><circle cx="34" cy="20" r="11" fill="none" stroke="#ffe7a3" stroke-width="2"/>';
    return `<svg viewBox="0 0 64 64" aria-hidden="true">${body}<path d="M18 50h28a10 10 0 0 0 1.5-19.9A13 13 0 0 0 22.4 27 11.5 11.5 0 0 0 18 50z" fill="#fbfdfc"/><path d="M18 50h28a10 10 0 0 0 9.6-7.3C53 45 49.6 46 46 46H18a11.4 11.4 0 0 1-10.3-6.5A11.5 11.5 0 0 0 18 50z" fill="#c7dbd3"/>${rain}</svg>`;
  }
  // Date facts for `now`: the snapshot strings of shared/data.js on 17/12/2026, computed for any other day.
  function todayFacts() {
    const t = T(), L2 = LL(), dn = today(), sol = solarOf(dn), info = dayInfo(dn), snap = dn === dayNo(Date.parse(C.now));
    if (!info) return { dateLong: L2.dateLong(sol), dateShort: L2.dateShort(sol), lunar: "", lunarShort: "", canchi: "", good: true, kind: "", truc: "", year: "" };
    return {
      dateLong: snap ? t.dateLong : L2.dateLong(sol), dateShort: L2.dateShort(sol),
      lunar: snap ? t.today.lunar : L2.lunarLong(info.lunar), lunarShort: L2.lunarShort(info.lunar),
      canchi: snap ? t.today.canchi : L2.canchi(info.canchi), good: info.good, kind: L2.kindWord(info.good),
      truc: snap ? t.today.truc.split(":")[0] : L2.godLine(info.god, info.good), year: snap ? t.today.year : L2.year(info.canchi.year),
    };
  }
  function occName(o, dn) {
    const n = LL().occ[o.id][0];
    if (o.id === "tet" && S.lang === "vi") { const l = lunarOf(dn); return l ? `${n} ${yearName(l.m === 12 ? l.y + 1 : l.y)}` : n; }
    return n;
  }
  function renderToday() {
    const t = T(), td = t.today, W = C.weather, L2 = LL(), F = todayFacts();
    const w = slot === "rain" ? { ...t.weather, sky: L2.showers } : t.weather;
    const m = minsOf(nowMs()), night = isDarkBySun(m), dn = today();
    const next = m < RISE ? tt(w.sunrise, { t: C.sun.rise }) : m < SET ? tt(w.sunset, { t: C.sun.set }) : tt(w.sunriseTomorrow, { t: C.sun.riseTomorrow });
    const p = m < RISE ? 1 - (RISE - m) / (RISE + 1440 - SET) : m < SET ? (m - RISE) / (SET - RISE) : (m - SET) / (RISE + 1440 - SET);
    const thisY = solarOf(dn).y;
    const evs = upcoming(dn, 3).map((e) => {
      const days = e.dn - dn, sol = solarOf(e.dn), parts = td.countdown.split("{n}");
      const when = e.now ? L2.now : days === 0 ? L2.today : `${esc(parts[0])}<span class="n num">${days}</span>${esc(parts[1] || "")}`;
      return `<li class="${e.o.id === "tet" ? "tet" : ""}${e.now || days === 0 ? " is-now" : ""}"><span class="ev-ico">${evi(e.o.ico)}</span><div class="ev"><b>${esc(occName(e.o, e.dn))}</b><p><span class="ev__d"><span class="num">${L2.dateEv(sol, sol.y === thisY)}</span></span><span class="ev__w">${when}</span></p></div></li>`;
    }).join("");
    const seal = `<p class="seal${F.good ? "" : " seal--bad"}"><span>${F.kind.replace(" ", "</span> <span>")}</span></p>`;
    $("#today").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="cmp">
        <p class="cmp__time num"><time class="js-clock"></time><span class="sec js-sec"></span></p>
        <p class="cmp__wx">${weatherGlyph(night)}<b class="num">${W.tempC}°</b><span>${w.sky}</span></p>
        <button class="cmp__more" type="button" data-act="today-more" aria-expanded="${S.todayOpen}" aria-controls="today-full" aria-label="${esc(L2.more)}">${ic("chevd")}</button>
        <p class="cmp__date"><span>${esc(F.dateShort)}</span><span class="dot" aria-hidden="true">·</span><span>${esc(F.lunarShort)}</span><span class="dot" aria-hidden="true">·</span><b class="${F.good ? "good" : "bad"}">${L2.kindShort ? `<span class="nm-l nm-l--xs">${esc(F.kind)}</span><span class="nm-s nm-s--xs">${esc(L2.kindShort(F.good))}</span>` : esc(F.kind)}</b></p>
      </div>
      <div class="today__full" id="today-full">
        <div class="today__head"><h2 class="eyebrow" id="today-h">${td.title}</h2><span class="today__greet" id="greet">${t.greeting[greetKey(m)]}</span>${aboutBtn("today", td.title)}</div>
        <div class="today__top">
          <div class="today__time"><p class="clock num"><time class="js-clock"></time><span class="sec js-sec"></span></p><p class="date">${esc(F.dateLong)}</p></div>
          <div class="wx__now">${weatherGlyph(night)}<div><div class="wx__t num">${W.tempC}°</div><div class="wx__sky">${w.sky}</div></div></div>
        </div>
        <div class="lunarrow">${seal}<div class="lunarrow__txt"><p class="lunar">${esc(F.lunar)}</p><p class="canchi">${esc(F.canchi)}</p><p class="truc">${esc(F.truc)}</p></div></div>
        <ul class="wx__list">
          <li>${ic("therm")}${tt(w.feels, { t: W.feelsC })}</li>
          <li>${ic("drop")}${tt(w.humidity, { h: W.humidity })}</li>
          <li>${ic("wind")}${tt(w.wind, { w: W.windKmh })}</li>
          <li><i class="aqi-dot" aria-hidden="true"></i>${tt(w.aqi, { a: W.aqi })}</li>
        </ul>
        <div class="sunline">${ic(m >= RISE && m < SET ? "sunset" : "sunrise")}<span class="num">${next}</span><span class="sunbar" aria-hidden="true"><i style="--p:${Math.max(0.02, Math.min(1, p)).toFixed(3)}"></i></span></div>
        <div class="rainrow"><h3 class="rainrow__h">${L2.rainNext}</h3><ol>${(W.hourly || []).map((x) => `<li><span class="rainrow__b" aria-hidden="true"><i style="--p:${Math.max(0.06, x.p / 100).toFixed(2)}"></i></span><span class="num rainrow__p">${x.p}%</span><span class="rainrow__t num">${x.h}</span></li>`).join("")}</ol></div>
        <ol class="count" aria-label="${esc(L2.countdownTo)}">${evs}</ol>
      </div>`;
    $("#today").classList.toggle("is-open", S.todayOpen);
    tickClock();
  }

  /* ---------- mascot of the year (replaces bé Mây): hints, switch A13, accessories by occasion ---------- */
  async function mascotSvg(mood) {
    const id = mascotId(), o = currentOccasion();
    let svg = svgInner(await art("mascot-" + id)) || svgInner(placeholderMascot());
    if (o && o.acc && mood !== "lost") { const a = svgInner(await art(o.acc)); if (a) svg = svg.replace('<g id="acc"></g>', `<g id="acc">${a}</g>`); }
    return `<svg viewBox="0 0 120 120" class="mascot__svg mascot--${id}" aria-hidden="true" focusable="false">${svg}</svg>`;
  }
  function hintText() {
    const L2 = LL(), o = currentOccasion(), name = L2.mascotName[mascotId()];
    const touch = mq("(hover: none) and (pointer: coarse)").matches, phone = mq("(max-width: 759.98px)").matches;
    // before mùng 1 (23–30 tháng Chạp) the mascot says "Tết is coming", not "Happy New Year" (D0-4 N14)
    const soon = o && o.id === "tet" && (lunarOf(today()) || {}).m === 12;
    // an occasion greeting is the whole message; the search tip only joins the plain hello
    return o ? L2.occ[soon ? "tetSoon" : o.id][1] : L2.hello(name) + (phone ? "" : touch ? L2.hintTouch : L2.hintKey);
  }
  let mascotReady = Promise.resolve();
  function renderMascot() {
    const box = $("#mascot"); if (!box) return;
    const L2 = LL(), seen = get("hint") === "seen", name = L2.mascotName[mascotId()];
    box.innerHTML = `
      <div class="mascot__hint" id="mascothint" role="status" ${seen ? "hidden" : ""}><span class="prose">${esc(hintText())}</span><button class="mascot__x" type="button" data-act="hint-x" aria-label="${esc(L2.close)}">${ic("x")}</button></div>
      <button class="mascot__btn press" type="button" data-act="mascot-hi" aria-label="${esc(name + ": " + L2.mascot)}"><span class="mascot__art"></span></button>`;
    mascotReady = mascotSvg().then((s) => { const a = $(".mascot__art", box); if (a) a.innerHTML = s; });
  }
  // one blink after load (effects on, no reduced motion); never repeated
  function blink(delay = 700) {
    const eyes = $("#mascot #eyes"); if (!eyes || !motionOK() || S.reduced) return;
    eyes.animate([{ transform: "scaleY(1)" }, { transform: "scaleY(.12)", offset: 0.5 }, { transform: "scaleY(1)" }], { duration: 180, delay, easing: "ease-in-out" });
  }

  /* ---------- Cửa chính (front door): every shortcut on the first screen ---------- */
  const collapsed = () => { try { return JSON.parse(get("groups") || "[]"); } catch (e) { return []; } };
  function setGroup(btn, open, animate) {
    const body = document.getElementById(btn.getAttribute("aria-controls")), sec = btn.closest("[data-group]");
    btn.setAttribute("aria-expanded", open); body.hidden = !open; if (sec) sec.classList.toggle("is-collapsed", !open);
    if (open && animate && motionOK()) body.animate(S.reduced ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(-8px)" }, { opacity: 1, transform: "none" }], { duration: S.reduced ? 160 : 240, easing: "cubic-bezier(.2,.8,.2,1)" });
  }
  const toggleBtn = (id, label, extra = "") => `<button class="group__toggle" type="button" aria-expanded="${!collapsed().includes(id)}" aria-controls="${id}-body">${ic("chevd")}<span>${label}</span>${extra}</button>`;
  // a subtitle breaks only between its phrases: a phrase of one or two words stays on one line (D0-4 N8)
  const keepPhrases = (x) => esc(x).split(/(: |, )/).map((p, i) => (i % 2 === 0 && p.split(" ").length <= 2 ? p.replace(/ /g, "\u00a0") : p)).join("");
  const SHORT_EN = { law: ["Law", "s"], pass: ["Vault", "xs"] }; // English only; Vietnamese is never shortened
  function appTile(s, first) {
    const t = T(), [name, sub] = svcName(s.id), v = svcStat(s), st = v.s;
    const full = /bitwarden|chung-khoan/.test(s.icon);
    // under the name: the contract subtitle when up; what is wrong when not (same two-line box, so nothing moves)
    const line = st === "up" ? `<span class="tile__sub">${keepPhrases(sub)}</span>`
      : `<span class="tile__sub tile__st">${statLabel(st)}${st === "slow" ? ` · <span class="num">${tt(LL().ms, { n: v.ms })}</span>` : ""}</span>`;
    return `<li class="tile tile--app press" data-s="${st}" ${first ? 'data-demo="press"' : ""} style="--app:${s.color}">
      <a class="tile__link" href="${s.url}" target="_blank" rel="noopener" title="${esc(name + " · " + sub)}">
        <span class="tile__icon"><img class="${full ? "full" : ""}${s.iconLight ? " only-dark" : ""}" src="${Q.iconBase}${s.icon}" alt="" width="40" height="40" decoding="async">${s.iconLight ? `<img class="only-light" src="${Q.iconBase}${s.iconLight}" alt="" width="40" height="40" decoding="async">` : ""}<span class="stat" data-s="${st}">${shape(st)}</span></span>
        <span class="tile__txt"><span class="tile__name">${SHORT_EN[s.id] && S.lang === "en" ? `<span class="nm-l nm-l--${SHORT_EN[s.id][1]}">${esc(name)}</span><span class="nm-s nm-s--${SHORT_EN[s.id][1]}" aria-hidden="true">${SHORT_EN[s.id][0]}</span>` : esc(name)}</span>${line}</span><span class="sr">, ${st === "up" ? t.services.up : statLabel(st)}</span>
      </a>${aboutBtn("app:" + s.id, name, "tile__about")}</li>`;
  }
  function linkTile(a) {
    return `<li class="tile tile--ai press"><a class="tile__link" href="${a.url}" target="_blank" rel="noopener" title="${esc(a.name)}"><span class="tile__icon"><img src="${Q.iconBase}${a.icon}" alt="" width="28" height="28" decoding="async" class="${/openai|grok/.test(a.icon) ? "invert-dark" : ""}"></span><span class="tile__txt"><span class="tile__name">${esc(a.name)}</span></span></a></li>`;
  }
  function svcSummaryLine() {
    const v = svcSummary(), L2 = LL(), bad = v.all - v.n.up;
    const down = C.services.find((x) => svcStat(x).s === "down");
    const head = down ? tt(L2.downSince, { x: svcName(down.id)[0], t: svcStat(down).last }) + (bad > 1 ? ` · ${tt(L2.moreLook, { n: bad - 1 })}` : "") : bad ? tt(L2.needLook, { n: bad }) : L2.allGood;
    const short = bad ? ["down", "slow", "unknown"].filter((k) => v.n[k]).map((k) => tt(L2.shortSt[k], { n: v.n[k] })).join(" · ") : L2.allGood;
    return `<span class="svc-sum" data-s="${v.worst}">${shape(v.worst)}<b class="sum-l">${head}</b><b class="sum-s">${short}</b><span class="num">${tt(L2.running, { up: v.running, all: v.all })}</span></span>`;
  }
  function renderDoor() {
    const t = T(), L2 = LL(), c = C;
    const grp = (id, items, cls) => `<div class="lz lz--${id}" data-group="${id}">
      <h3 class="lz__h">${toggleBtn(id, L2.grp[id])}${L2.grpNote[id] ? `<span class="lz__note">${L2.grpNote[id]}</span>` : ""}</h3>
      <ul class="lz__grid ${cls}" id="${id}-body">${items}</ul></div>`;
    const own = APPS.filter((a) => a.kind === "own"), self = APPS.filter((a) => a.kind === "selfhost");
    const dd = `<li class="tile tile--dd press"><a class="tile__link" href="${c.duDinh.url}" target="_blank" rel="noopener" title="${esc(t.duDinh.title + " · " + tt(L2.latestVideo, { n: c.duDinh.daysAgo }))}"><span class="tile__icon"><img src="${Q.iconBase}youtube.svg" alt="" width="30" height="22" decoding="async"></span><span class="tile__txt"><span class="tile__name">${t.duDinh.title}</span><span class="tile__sub num">${tt(L2.ddAgo, { n: c.duDinh.daysAgo })}</span></span></a></li>`;
    $("#apps").innerHTML = `
      <div class="door__head"><h2 class="door__h" id="door-h">${L2.door}</h2>${svcSummaryLine()}${aboutBtn("door", L2.door)}</div>
      ${grp("own", own.map((a, i) => appTile(a, i === 0)).join(""), "lz__grid--apps")}
      ${grp("selfhost", self.map((a) => appTile(a, false)).join(""), "lz__grid--apps")}
      ${grp("ai", c.ai.map(linkTile).join("") + dd, "lz__grid--ai")}
      <p class="svc-legend"><span class="sr">${L2.status}: </span>${["up", "slow", "down", "unknown"].map((k) => `<span data-s="${k}">${shape(k)}<b>${L2.fam[k]}</b><span>${L2.famTh[k]}</span></span>`).join("")}<span class="svc-legend__every">${L2.checkEvery}</span></p>`;
    $$("#apps .group__toggle").forEach((b) => setGroup(b, b.getAttribute("aria-expanded") === "true"));
  }

  /* ---------- below the first screen: incidents, markets, calendar and rain, news ---------- */
  function incidents() {
    const L2 = LL(), bad = C.services.filter((s) => svcStat(s).s !== "up");
    if (!bad.length) return "";
    const nm = (s) => svcName(s.id)[0], down = bad.find((s) => svcStat(s).s === "down"), rest = bad.filter((s) => s !== down);
    const nowHM = (() => { const d = ict(nowMs()); return `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}`; })();
    const mins = (hhmm) => Math.max(1, Math.round(minsOf(nowMs()) - hm(hhmm)));
    const others = rest.map((s) => { const v = svcStat(s); return `<li data-s="${v.s}">${shape(v.s)}<span>${v.s === "slow" ? tt(L2.slowNow, { x: nm(s), ms: v.ms }) : tt(L2.unknownNow, { x: nm(s), n: mins(v.last) })}</span></li>`; }).join("");
    return `<div class="wrap"><div class="inc" role="status">
      ${down ? `<div class="inc__main"><span class="inc__dot" id="inc-dot">${shape("down")}</span><p><b>${esc(tt(L2.downSince, { x: nm(down), t: svcStat(down).last }))}</b><span id="inc-sub" class="num">${esc(tt(L2.downFor, { n: mins(svcStat(down).last), t: nowHM }))}</span></p>
        <button class="btn btn--ghost press" type="button" data-act="recheck">${ic("refresh")}<span>${T().states.retry}</span></button></div>` : ""}
      ${others ? `<ul class="inc__o">${others}</ul>` : ""}</div></div>`;
  }
  // Key numbers (from H2): large sell figures that roll and tint on change. Every text sits in .sk spans so the
  // loading skeleton paints bars on the real line boxes and the card keeps its exact height in every state.
  function priceKpis() {
    const t = T(), pr = t.prices, c = C.prices, L2 = LL();
    const sk = (x) => `<span class="sk">${x}</span>`;
    const tri = (up) => `<svg viewBox="0 0 10 10" aria-hidden="true"><path d="${up ? "M5 1.5 9 8H1z" : "M5 8.5 1 2h8z"}"/></svg>`;
    const chg = (v, digits, words, id = "") => {
      const pill = !v ? `<span class="pchg flat">${sk(pr.unchanged)}</span>`
        : `<span class="pchg ${v > 0 ? "up" : "down"}" ${id ? `id="${id}"` : ""}><span class="sk">${tri(v > 0)}<span class="num" data-chg>${v > 0 ? "+" : "−"}${fmt(Math.abs(v), digits)}</span></span></span>`;
      return `<div class="kpi__chg">${pill}<small>${sk(words)}</small></div>`;
    };
    const cap1 = (x) => x.charAt(0).toUpperCase() + x.slice(1);
    const kpi = (cls, abbr, name, note, href, buy, sell, change, sellId = "") => {
      let [src, unit, ...rest] = note.split(" · ");
      if (src.includes(", ")) { const [a, b] = src.split(", "); src = a; unit = `${b} · ${unit}`; } // one line each (D0-5 N4)
      const words = src.split(" "), last = words.pop();
      const srcHtml = `${esc(words.join(" "))} <span class="nowrap">${esc(last)}${ic("ext")}</span>`;
      const buyLine = buy == null ? sk(cap1(rest.join(" · "))) : sk(`${pr.buy} <b class="num">${buy}</b>`);
      return `
      <div class="kpi" data-k="${cls}">
        <a class="kpi__id" href="${href}" target="_blank" rel="noopener"><span class="pi pi--${cls}" aria-hidden="true">${abbr}</span><span class="kpi__nm"><b>${sk(name)}</b><span class="kpi__src">${sk(srcHtml)}</span></span></a>
        <p class="kpi__cap">${sk(`${pr.sell} · ${unit}`)}</p>
        <p class="kpi__big"><span class="kpi__v num sk" ${sellId}>${sell}</span></p>
        <p class="kpi__buy">${buyLine}</p>
        ${change}
      </div>`;
    };
    return kpi("usd", "$", pr.usd, pr.usdNote, C.links.usdSrc, fmt(c.usd.buy), fmt(S.usdSell), chg(S.usdChange, 0, L2.vsStart, "usd-chg"), 'data-demo="number" id="usd-sell"') +
      kpi("sjc", "SJC", pr.sjc, pr.sjcNote, C.links.sjcSrc, fmt(c.sjc.buy, 1), fmt(c.sjc.sell, 1), chg(c.sjc.change, 1, L2.vsStart)) +
      kpi("petrol", "E10", pr.petrol, tt(pr.petrolNote, { d: c.petrol.since }), C.links.petrolSrc, null, fmt(c.petrol.sell), chg(c.petrol.change, 0, L2.vsAdjust));
  }

  // Month grid for any month in the lunar table: lunar day under each solar day, auspicious days computed, holidays marked.
  function monthGrid(y, m) {
    const first = Date.UTC(y, m - 1, 1) / 864e5, start = first - new Date(first * 864e5).getUTCDay(), td = today();
    return Array.from({ length: 42 }, (_, i) => {
      const dn = start + i, s = solarOf(dn), info = dayInfo(dn);
      const l = info ? info.lunar : null;
      return { s, dn, lunar: l ? (l.d === 1 ? `1/${l.m}` : String(l.d)) : "", inMonth: s.m === m, today: dn === td, good: !!info && info.good,
        ev: OCCASIONS.some((o) => o.main && isMain(o, dn)) };
    });
  }
  const shownMonth = () => { if (S.month) return S.month; const s = solarOf(today()); return [s.y, s.m]; };
  function renderMonth() {
    const t = T(), L2 = LL(), [y, m] = shownMonth(), grid = monthGrid(y, m);
    const wd = L2.wdS.map((d) => `<div class="wd" aria-hidden="true">${d}</div>`).join("");
    const days = grid.map((d, i) => {
      const cls = ["day", d.inMonth ? "" : "out", d.today ? "is-today" : "", d.good ? "good" : "", d.ev ? "ev" : "", i % 7 === 0 ? "sun" : ""].join(" ");
      const lab = `${d.s.d}/${d.s.m}, ${S.lang === "vi" ? "âm" : "lunar"} ${d.lunar}${d.good ? ", " + L2.legendGood : ""}`;
      return `<div class="${cls}" role="gridcell" aria-label="${esc(lab)}" ${d.today ? 'aria-current="date"' : ""}><span class="s" aria-hidden="true">${d.s.d}</span><span class="l ${d.lunar.includes("/") ? "m1" : ""}" aria-hidden="true">${d.lunar}</span></div>`;
    });
    const rows = []; for (let r = 0; r < 6; r++) rows.push(`<div role="row" style="display:contents">${days.slice(r * 7, r * 7 + 7).join("")}</div>`);
    $("#cal-h").textContent = L2.month(m, y);
    $("#month").innerHTML = `<div role="row" style="display:contents">${wd}</div>${rows.join("")}`;
  }

  const sceneStrip = () => `<div class="foot__scene" aria-hidden="true"><svg viewBox="0 90 1440 270" preserveAspectRatio="xMidYMax slice" focusable="false"><use href="#far"/><use href="#near"/><use href="#window"/></svg></div>`;
  function renderBelow() {
    const t = T(), c = C, L2 = LL(), g = t.groups, pr = t.prices, td = t.today, w = t.weather;
    const tick = c.ticker.map((k) => `<li><b>${t.ticker.names[k.sym]}</b><div class="v num">${fmt(k.v, k.v > 1000 ? 0 : 2)}</div><div class="c num ${k.ch >= 0 ? "up" : "down"}">${k.ch >= 0 ? "+" : "−"}${fmt(Math.abs(k.ch), 2)}%</div></li>`).join("");
    const brokers = c.brokers.map((a) => `<a class="btile press" href="${a.url}" target="_blank" rel="noopener"><img src="${Q.iconBase}${a.icon}" alt="" width="26" height="26" loading="lazy"><span>${a.name}</span>${ic("ext")}</a>`).join("");
    const rdays = c.weather.days.map((d, i) => `<li><b>${w.days[i]}</b><span class="t num">${d.hi}° / ${d.lo}°</span><br><span class="p">${tt(w.rainPct, { p: d.rain })}</span></li>`).join("");
    const bars = c.weather.hourly.map((h) => `<li><span class="num">${h.p}%</span><span class="bt"><i style="--p:${Math.max(0.06, h.p / 40)}"></i></span><span class="num">${h.h}</span></li>`).join("");
    const news = (items, href, src, age) => items.map((h, i) => i === 0
      ? `<li class="news__lead"><a href="${href}" target="_blank" rel="noopener"><span class="news__kick"><i aria-hidden="true"></i>${src} · <span class="num">${tt(L2.ago, { n: age })}</span></span><span class="prose">${esc(h)}</span></a></li>`
      : `<li><a href="${href}" target="_blank" rel="noopener"><span aria-hidden="true" class="num">${pad(i + 1)}</span><span class="prose">${esc(h)}</span></a></li>`).join("");
    const head = (id, title) => `<div class="group__head"><h2>${toggleBtn(id, `<span id="${id}-h">${title}</span>`)}</h2><span class="group__rule" aria-hidden="true"></span></div>`;
    $("#below").innerHTML = `${incidents()}
    <section class="group wrap" id="markets" aria-labelledby="markets-h" data-group="markets">
      ${head("markets", g.markets)}
      <div class="mkt" id="markets-body">
        <article class="card prices" data-demo="price-card" aria-labelledby="pr-h" aria-busy="false">
          <div class="card__head"><h3 id="pr-h">${pr.title}</h3><span class="sbadge" id="pbadge" hidden></span>${aboutBtn("prices", pr.title)}</div>
          <div class="pbody"><div class="kpis" id="prows">${priceKpis()}</div><div class="pstate" id="pstate" hidden></div></div>
          <div class="card__foot"><span class="live" id="live"><i aria-hidden="true"></i><span id="upd" class="num"></span></span><span class="sr" id="pr-live" aria-live="polite"></span></div>
        </article>
        <div class="mkt__side">
          <article class="card world" aria-labelledby="w-h">
            <div class="card__head"><h3 id="w-h">${t.ticker.title}</h3><span class="meta">${t.ticker.note}</span>${aboutBtn("world", t.ticker.title)}</div>
            <ul class="tick">${tick}</ul>
            <p class="ph-note">${L2.tvNote}</p>
            <div class="card__foot"><a class="lnk" href="${c.links.tradingview}" target="_blank" rel="noopener">${t.ticker.open}${ic("ext")}</a></div>
          </article>
          <article class="card brokers" aria-labelledby="b-h">
            <div class="card__head"><h3 id="b-h">${t.brokers.title}</h3>${aboutBtn("brokers", t.brokers.title)}</div>
            <div class="btiles">${brokers}</div>
          </article>
        </div>
      </div>
    </section>

    <section class="group wrap" id="overview" aria-labelledby="overview-h" data-group="overview">
      ${head("overview", L2.cal)}
      <div class="calrow" id="overview-body">
        <article class="card cal" aria-labelledby="cal-h">
          <div class="card__head"><h3 id="cal-h"></h3>
            <div class="cal__nav"><button class="icobtn" type="button" data-act="month" data-d="-1" aria-label="${esc(td.prevMonth)}">${ic("chevl")}</button><button class="pill press" type="button" data-act="month" data-d="0">${td.todayBtn}</button><button class="icobtn" type="button" data-act="month" data-d="1" aria-label="${esc(td.nextMonth)}">${ic("chev")}</button></div>
            ${aboutBtn("calendar", L2.cal)}</div>
          <div class="month" id="month" role="grid" aria-labelledby="cal-h"></div>
          <div class="legend"><span><i aria-hidden="true"></i>${L2.legendGood}</span><span><i class="ev" aria-hidden="true"></i>${L2.legendEv}</span></div>
          <dl class="details">
            <div><dt class="sr">${L2.truc}</dt><dd>${td.truc}</dd></div>
            <div><dt>${L2.good}</dt><dd class="chips">${td.good.map((x) => `<span>${x}</span>`).join("")}<span class="more">${td.goodMore}</span></dd></div>
            <div><dt>${L2.bad}</dt><dd>${td.bad}</dd></div>
            <div><dt>${L2.dirs}</dt><dd>${td.directions}</dd></div>
            <div><dt class="sr">${L2.elem}</dt><dd>${td.element}</dd></div>
            <div><dt class="sr">${L2.tomorrow}</dt><dd>${td.tomorrow}</dd></div>
            <div class="wide"><dd class="src prose">${td.source}</dd></div>
          </dl>
          <div class="card__foot"><a class="lnk" href="https://qhome.cloud/khk/" target="_blank" rel="noopener">${td.openCalendar}${ic("ext")}</a></div>
        </article>
        <article class="card rain" aria-labelledby="rain-h">
          <div class="card__head"><h3 id="rain-h">${w.rainTitle}</h3>${aboutBtn("rain", w.rainTitle)}</div>
          <p class="rain__sum">${ic("drop")}${w.rainSummary}</p>
          <p class="sr">${w.srForecast}</p>
          <ul class="rdays" aria-hidden="true">${rdays}</ul>
          <ul class="bars" aria-label="${esc(L2.hourly)}">${bars}</ul>
          <div class="windy" role="img" aria-label="${esc(L2.windyNote)}"><b class="pin">${w.city}</b><span>${L2.windyNote}</span></div>
          <div class="card__foot"><a class="lnk" href="${c.links.windy}" target="_blank" rel="noopener">${w.openWindy}${ic("ext")}</a><span class="num" style="margin-left:auto">${tt(pr.updated, { t: c.prices.updated })}</span></div>
        </article>
      </div>
    </section>

    <section class="group wrap" id="news" aria-labelledby="news-h" data-group="news">
      ${head("news", g.news)}
      <div class="newsrow" id="news-body">
        <article class="card news" aria-labelledby="nd-h">
          <div class="card__head"><h3 id="nd-h">${t.news.domestic}</h3><span class="meta num">${tt(t.news.updated, { t: "17:05" })}</span>${aboutBtn("newsDom", t.news.domestic)}</div>
          <ol>${news(t.news.domesticItems, c.links.vnexpress, "VnExpress", 20)}</ol>
          <div class="card__foot"><a class="lnk" href="${c.links.vnexpress}" target="_blank" rel="noopener">${t.news.openVne}${ic("ext")}</a></div>
        </article>
        <article class="card news" aria-labelledby="nw-h">
          <div class="card__head"><h3 id="nw-h">${t.news.world}</h3><span class="meta num">${tt(t.news.updated, { t: "17:05" })}</span>${aboutBtn("newsWorld", t.news.world)}</div>
          <ol>${news(t.news.worldItems, c.links.gnews, "Google News", 35)}</ol>
          <div class="card__foot"><a class="lnk" href="${c.links.gnews}" target="_blank" rel="noopener">${t.news.openGn}${ic("ext")}</a></div>
        </article>
      </div>
    </section>`;
    $$("#below .group__toggle").forEach((b) => setGroup(b, b.getAttribute("aria-expanded") === "true"));
    renderMonth();
    $("#foot").hidden = false;
    $("#foot").innerHTML = `${sceneStrip()}<div class="wrap"><img class="mk qn-mk" src="${Q.brandBase}${markFile()}" alt="" width="28" height="28">
      <span>${t.footer.line} · ${tt(t.footer.build, { b: c.version.build })}</span>
      <nav aria-label="QHome"><a class="lnk" href="${REPO}" target="_blank" rel="noopener">${ic("code")}${L2.source}<span class="ver num">${VERSION}</span></a>
      <a class="lnk" href="${REPO}/releases" target="_blank" rel="noopener">${L2.release}${ic("ext")}</a>
      <button class="lnk" type="button" data-act="donate" aria-haspopup="dialog" aria-controls="donate">${t.controls.donate}</button>
      <span class="beer">${ic("beer")}<img data-src="${c.links.beer}" alt="" width="40" height="40" onload="this.classList.add('ok')" onerror="this.remove()"></span></nav></div>`;
    // remote images load only when the footer comes near (they may fail offline; the box keeps its size)
    const fio = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { $$("img[data-src]", e.target).forEach((i) => { i.src = i.dataset.src; i.removeAttribute("data-src"); }); fio.disconnect(); } }), { rootMargin: "200px" });
    fio.observe($("#foot"));
    $("#offline").innerHTML = `${ic("offline")}<span id="off-msg">${t.states.offline}</span><button class="banner__btn" type="button" data-act="offline-retry">${ic("refresh")}<span>${L2.offlineRetry}</span></button>`;
    $("#idle span").textContent = t.controls.idle;
    $(".skip").textContent = t.skip;
    applyState(S.state, true);
  }

  /* ---------- sheet: every control of the old dock, labelled (phone: from the bottom; wide: under the header) ---------- */
  function renderSheet() {
    const c = T().controls, L2 = LL(), sh = $("#sheet"); if (!sh) return;
    const seg = ["light", "dark", "auto"].map((k) => `<button class="sheet__seg-b" type="button" data-act="theme" data-v="${k}" aria-pressed="${S.themePref === k}">${ic(k === "light" ? "sun" : k === "dark" ? "moon" : "auto")}<span>${c[k]}</span></button>`).join("");
    const sw = (act, icon, label, on) => `<button class="sheet__row" type="button" data-act="${act}" aria-pressed="${on}">${ic(icon)}<span class="sheet__t">${label}</span><span class="sw" aria-hidden="true"></span></button>`;
    const row = (act, icon, label, extra = "") => `<button class="sheet__row" type="button" data-act="${act}"${extra}>${icon}<span class="sheet__t">${label}</span></button>`;
    sh.setAttribute("aria-labelledby", "sheet-h");
    keepFocus(sh, () => { sh.innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="sheet__head"><h2 class="sheet__h" id="sheet-h">${L2.sheet}</h2><button class="sheet__x" type="button" data-act="sheet-close" aria-label="${esc(L2.close)}">${ic("x")}</button></div>
      <p class="sheet__lbl" id="sheet-theme">${c.theme} · <span>${c.autoHint.split(" · ")[1]}</span></p>
      <div class="sheet__seg" role="group" aria-labelledby="sheet-theme">${seg}</div>
      <div class="sheet__list">
        ${sw("fx", "fx", c.effects, S.fx === "on")}
        ${sw("may", "paw", L2.mascot, S.may === "on")}
        ${row("palette", ic("search"), c.search)}
        ${row("refresh", ic("refresh"), c.refresh)}
        ${row("lang", `<span class="sheet__code">${c.langCode}</span>`, c.lang, ` lang="${S.lang === "vi" ? "en" : "vi"}"`)}
        ${row("top", ic("up"), c.top)}
        ${row("donate", ic("beer"), c.donate, ' aria-haspopup="dialog"')}
      </div>
      <a class="sheet__src" href="${REPO}" target="_blank" rel="noopener">${ic("code")}<span>${L2.source}</span><span class="num">${VERSION}</span></a>`; });
  }
  function keepFocus(box, fn) {
    const a = document.activeElement, key = box && box.contains(a) && a.dataset.act ? [a.dataset.act, a.dataset.v || ""] : null;
    fn();
    if (key) { const el = $$("[data-act]", box).find((b) => b.dataset.act === key[0] && (b.dataset.v || "") === key[1]); if (el) el.focus({ preventScroll: true }); }
  }
  let sheetReturn = null;
  async function sheet(open) {
    const d = $("#sheet");
    if (open && !d.open) {
      sheetReturn = document.activeElement; html.classList.add("sheet-open"); d.showModal();
      const f = $(".sheet__seg [aria-pressed='true']", d); if (f) f.focus();
      if (S.fx === "on") await d.animate(S.reduced ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: innerWidth < 760 ? "translateY(28px)" : "translateY(-8px)" }, { opacity: 1, transform: "none" }], { duration: S.reduced ? 160 : 260, easing: "cubic-bezier(.2,.9,.25,1.05)" }).finished.catch(() => {});
    } else if (!open && d.open) {
      if (S.fx === "on") await d.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 120, easing: "ease-in" }).finished.catch(() => {});
      d.close();
    }
  }

  function renderAll() {
    slot = slotAt(minsOf(nowMs()));
    document.title = `${T().brand} · ${T().today.title}`;
    renderTopbar(); renderToday(); renderMascot(); renderDoor(); renderBelow(); renderSheet(); renderPaletteShell();
    fitScene(); spy();
  }

  /* ---------- clock ---------- */
  let dayShown = null;
  function tickClock() {
    const ms = nowMs(), d = ict(ms);
    const hhmm = `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}`, sec = ":" + pad(d.getUTCSeconds());
    $$(".js-clock").forEach((c) => { if (c.textContent !== hhmm) { c.textContent = hhmm; c.setAttribute("datetime", hhmm); } });
    $$(".js-sec").forEach((s) => { s.textContent = sec; });
    const m = minsOf(ms);
    if (slot !== null && slotAt(m) !== slot) { placeSky(); if (S.themePref === "auto") { applyFlags(); sceneNow(); } }
    const dn = dayNo(ms); if (dayShown !== null && dn !== dayShown) { dayShown = dn; renderToday(); } else dayShown = dn;
  }

  /* ---------- states of the price card (every state keeps the card's exact height) ---------- */
  function applyState(name, silent) {
    S.state = name; html.dataset.state = name;
    const t = T(), st = t.states, box = $("#pstate"); if (!box) return;
    const card = $('[data-demo="price-card"]'), badge = $("#pbadge");
    $("#offline").hidden = name !== "offline";
    const kind = { stale: "slow", offline: "slow", error: "down" }[name];
    badge.hidden = !kind;
    if (kind) { badge.dataset.s = kind; badge.innerHTML = shape(kind) + (name === "error" ? st.error : tt(st.staleAge, { n: 45 })); }
    card.setAttribute("aria-busy", name === "loading" ? "true" : "false");
    box.hidden = !(name === "error" || name === "empty");
    if (name === "error") box.innerHTML = `${ic("offline")}<p>${st.error}</p><button class="btn btn--ghost press" type="button" data-act="retry">${ic("refresh")}${st.retry}</button>`;
    if (name === "empty") box.innerHTML = `${ic("empty")}<p>${st.empty}</p><button class="btn btn--ghost press" type="button" data-act="retry">${ic("refresh")}${t.controls.refresh}</button>`;
    const old = name === "stale" || name === "offline";
    // no update time without data (D0-3 H1-P10): error and empty name the last attempt instead
    if (old) $("#upd").innerHTML = `<span class="upd-l">${tt(t.prices.updated, { t: "16:27" })}</span><span class="upd-s">${tt(st.staleAge, { n: 45 })} · 16:27</span>`;
    else if (name === "error" || name === "empty") $("#upd").textContent = st[name];
    else $("#upd").textContent = name === "loading" ? st.loading : tt(t.prices.updated, { t: S.updated });
    if (!silent) $("#pr-live").textContent = name === "ok" ? "" : (name === "loading" ? st.loading : name === "error" ? st.error : name === "empty" ? st.empty : tt(st.staleAge, { n: 45 }));
  }

  /* ---------- popovers ---------- */
  let aboutOwner = null;
  const sheetPops = () => innerWidth < 760;
  function placePop(pop, btn) {
    if (sheetPops() && !pop.classList.contains("menu")) { pop.style.left = pop.style.top = ""; return; }
    const r = btn.getBoundingClientRect(), pw = pop.offsetWidth, ph = pop.offsetHeight, vw = innerWidth, vh = innerHeight;
    const col = (btn.closest(".wrap") || document.body).getBoundingClientRect();
    const lo = Math.max(12, col.left), hi = Math.min(vw - 12, col.right);
    let left = r.right - pw;
    if (left < lo) { const card = btn.closest(".card, .lg, .door, .tile"); left = card ? card.getBoundingClientRect().left : r.left; }
    left = Math.min(Math.max(lo, left), hi - pw);
    let top = r.bottom + 8;
    if (top + ph > vh - 12) top = Math.max(12, r.top - ph - 8);
    pop.style.left = left + "px"; pop.style.top = top + "px";
  }
  const popX = () => `<button class="pop__x" type="button" data-act="pop-x" aria-label="${esc(LL().close)}">${ic("x")}</button>`;
  const srcLine = () => `<p class="pop__src"><a class="lnk" href="${REPO}" target="_blank" rel="noopener">${ic("code")}${LL().source}</a><span class="num">${VERSION}</span></p>`;
  function aboutContent(key) {
    const t = T(), L2 = LL();
    if (key.startsWith("app:")) {
      const s = APPS.find((x) => x.id === key.slice(4)), [name, sub] = svcName(s.id), v = svcStat(s);
      const [prod, what] = sub.includes(": ") ? sub.split(": ") : ["", sub];
      const extra = v.s === "up" || v.s === "slow" ? `<dt>${L2.resp}</dt><dd class="num">${tt(L2.ms, { n: v.ms })}</dd>`
        : `<dt>${L2.lastCheck}</dt><dd class="num">${v.last}${v.s === "unknown" ? ` · ${L2.tooOld}` : ""}</dd>`;
      return `<h3>${name}</h3><p class="prose">${what.charAt(0).toUpperCase() + what.slice(1)}</p><dl>${prod ? `<dt>${L2.product}</dt><dd>${prod}</dd>` : ""}<dt>${L2.kind}</dt><dd>${s.kind === "own" ? L2.kindOwn : L2.kindSelf}</dd><dt>${L2.status}</dt><dd class="pop__st" data-s="${v.s}">${shape(v.s)}${statLabel(v.s)}</dd>${extra}<dt>URL</dt><dd>${host(s.url)}</dd></dl>`;
    }
    if (key === "door") {
      // the phone grid shows names only: the subtitles and statuses live here
      const row = (s) => { const [n, sub] = svcName(s.id), v = svcStat(s); return `<li data-s="${v.s}">${shape(v.s)}<b>${n}</b><span>${esc(sub)}${v.s !== "up" ? ` · ${statLabel(v.s)}` : ""}</span></li>`; };
      return `<h3>${L2.door}</h3><p class="prose">${L2.doorAbout}</p>
        <p class="pop__grp">${L2.grp.own}</p><ul class="pop__apps">${APPS.filter((a) => a.kind === "own").map(row).join("")}</ul>
        <p class="pop__grp">${L2.grp.selfhost}</p><ul class="pop__apps">${APPS.filter((a) => a.kind === "selfhost").map(row).join("")}</ul>
        <p class="small">${L2.checkEvery} · ${["up", "slow", "down", "unknown"].map((k) => `${L2.fam[k]}: ${L2.famTh[k]}`).join(" · ")}</p>`;
    }
    if (key === "today") {
      const w = t.weather, F = todayFacts();
      return `<h3>${t.today.title}</h3><p class="prose">${L2.about.today}</p><dl><dt>${w.city}</dt><dd>${w.season} · ${w.moon}</dd><dt>${t.today.title}</dt><dd class="num">${tt(w.sunrise, { t: C.sun.rise })} · ${tt(w.sunset, { t: C.sun.set })}</dd><dt>${L2.lunarYear}</dt><dd>${F.year}</dd></dl><p class="small">${t.today.source}</p>${srcLine()}`;
    }
    const titles = { prices: t.prices.title, world: t.ticker.title, brokers: t.brokers.title, calendar: L2.cal, rain: t.weather.rainTitle, newsDom: t.news.domestic, newsWorld: t.news.world };
    return `<h3>${titles[key]}</h3><p class="prose">${L2.about[key]}</p>${key === "prices" ? `<p class="small prose">${L2.freshRule}</p>` : ""}`;
  }
  function openAbout(btn) {
    const pop = $("#about");
    if (aboutOwner === btn && pop.matches(":popover-open")) { pop.hidePopover(); return; }
    if (pop.matches(":popover-open")) pop.hidePopover();
    pop.innerHTML = aboutContent(btn.dataset.about) + popX();
    pop.setAttribute("aria-label", btn.getAttribute("aria-label"));
    aboutOwner = btn;
    pop.showPopover(); placePop(pop, btn);
    btn.setAttribute("aria-expanded", "true");
    // focus stays on the button (borrowed from H2); Escape or a second press closes; Tab moves on and closes
  }
  function bindPopovers() {
    $$(".pop").forEach((pop) => pop.addEventListener("toggle", (e) => {
      if (e.newState === "closed") {
        const owner = pop.id === "about" ? aboutOwner : $(`[aria-controls="${pop.id}"]`);
        if (owner) { owner.setAttribute("aria-expanded", "false"); if (pop.contains(document.activeElement) || document.activeElement === document.body) owner.focus({ preventScroll: true }); }
      }
    }));
    // the about popover closes when focus leaves its button and the popover (D0-3 H1-P4)
    document.addEventListener("focusin", (e) => {
      const pop = $("#about");
      if (pop.matches(":popover-open") && e.target !== aboutOwner && !pop.contains(e.target)) pop.hidePopover();
    });
  }
  function openPop(id, btn) {
    const pop = $("#" + id);
    if (pop.matches(":popover-open")) { pop.hidePopover(); return; }
    if (id === "donate") {
      const c = T().controls;
      pop.innerHTML = `<h3>${c.donate}</h3><div class="qr"><div class="qr__box"><img src="${C.links.donateQR}" alt="${esc(c.donate)} · QR" width="132" height="132" onerror="this.replaceWith(Object.assign(document.createElement('span'),{textContent:this.alt}))"></div><span class="qr__beer">${ic("beer")}<img src="${C.links.beer}" alt="" width="72" height="72" onerror="this.remove()"></span></div>${popX()}`;
      pop.setAttribute("aria-label", c.donate);
    }
    pop.showPopover(); placePop(pop, btn); btn.setAttribute("aria-expanded", "true");
    const first = pop.querySelector('[aria-checked="true"]') || pop.querySelector("button"); (first || pop).focus({ preventScroll: true });
  }

  /* ---------- toast ---------- */
  let toastT;
  function toast(msg) { const el = $("#toast"); el.textContent = msg; el.hidden = false; clearTimeout(toastT); toastT = setTimeout(() => { el.hidden = true; }, 2600); }

  /* ---------- command palette (glass while open) ---------- */
  const norm = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
  function renderPaletteShell() {
    const c = T().controls;
    $("#palette").setAttribute("aria-label", c.search);
    $("#palette").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="pal__in">${ic("search")}<input id="pal-q" type="text" role="combobox" aria-expanded="true" aria-controls="pal-list" aria-autocomplete="list" autocomplete="off" spellcheck="false" placeholder="${esc(c.searchPlaceholder)}" aria-label="${esc(c.searchHint)}"><kbd>Esc</kbd></div>
      <div class="pal__list" id="pal-list" role="listbox" aria-label="${esc(c.search)}"></div>`;
  }
  let palItems = [], palSel = 0;
  function palRefresh() {
    const t = T(), pg = t.palette, L2 = LL(), q = $("#pal-q").value.trim(), nq = norm(q);
    const items = [];
    APPS.forEach((s) => { const [n, sub] = svcName(s.id); if (!nq || norm(n + " " + sub).includes(nq)) items.push({ g: pg.groups.apps, label: n, sub, img: Q.iconBase + s.icon, run: () => window.open(s.url, "_blank", "noopener") }); });
    C.ai.concat([{ name: "Đu đỉnh", icon: "youtube.svg", url: C.duDinh.url }]).forEach((a) => { if (nq && norm(a.name).includes(nq)) items.push({ g: L2.grp.ai, label: a.name, img: Q.iconBase + a.icon, run: () => window.open(a.url, "_blank", "noopener") }); });
    const acts = [() => setTheme(resolvedTheme() === "dark" ? "light" : "dark"), () => setFx(S.fx === "on" ? "off" : "on"), () => refresh(), () => setLang(S.lang === "vi" ? "en" : "vi")];
    const actIcons = ["moon", "fx", "refresh", "globe"];
    pg.actions.forEach((a, i) => { if (!nq || norm(a).includes(nq)) items.push({ g: pg.groups.actions, label: a, icon: actIcons[i], run: acts[i] }); });
    // "Mã nguồn qdash": found by "ma nguon", "qdash", "github", "source" (D0-4 N9)
    if (!nq || norm(L2.source + " qdash github source code ma nguon " + VERSION).includes(nq)) items.push({ g: pg.groups.actions, label: L2.source, sub: VERSION, icon: "code", run: () => window.open(REPO, "_blank", "noopener") });
    // dates: the coming occasions, found by name ("tet" finds Tết)
    const dn = today(), ups = upcoming(dn, 6), first = ups.find((x) => x.o.id === "tet") || ups[0];
    ups.forEach((e) => {
      const name = occName(e.o, e.dn), d = e.dn - dn, sol = solarOf(e.dn);
      const label = `${name} · ${L2.dateEv(sol, false)} · ${e.now ? L2.now : d === 0 ? L2.today : tt(t.today.countdown, { n: d })}`;
      if ((!nq && e === first) || (nq && norm(name + " " + e.o.id).includes(nq))) items.push({ g: pg.groups.dates, label, icon: "cal", run: () => location.assign("#overview") });
    });
    if (q) items.push({ g: pg.groups.web, label: tt(pg.webHit, { q }), icon: "globe", run: () => window.open("https://www.google.com/search?q=" + encodeURIComponent(q), "_blank", "noopener") });
    palItems = items; palSel = 0;
    let last = "", out = "";
    items.forEach((it, i) => {
      if (it.g !== last) { out += `<div class="pal__grp" role="presentation">${it.g}</div>`; last = it.g; }
      out += `<button class="pal__item" type="button" role="option" id="pal-${i}" data-pal="${i}" aria-selected="${i === 0}" tabindex="-1">${it.img ? `<img src="${it.img}" alt="" width="24" height="24">` : ic(it.icon)}<span>${esc(it.label)}</span>${it.sub ? `<small>${esc(it.sub)}</small>` : ""}</button>`;
    });
    $("#pal-list").innerHTML = out;
    $("#pal-q").setAttribute("aria-activedescendant", items.length ? "pal-0" : "");
  }
  function palMove(d) {
    if (!palItems.length) return;
    palSel = (palSel + d + palItems.length) % palItems.length;
    $$(".pal__item").forEach((b, i) => b.setAttribute("aria-selected", i === palSel));
    const el = $("#pal-" + palSel); el.scrollIntoView({ block: "nearest" });
    $("#pal-q").setAttribute("aria-activedescendant", "pal-" + palSel);
  }
  async function palette(open) {
    const dlg = $("#palette");
    if (open && !dlg.open) {
      if ($("#sheet").open) await sheet(false);
      html.classList.add("pal-open");
      $("#pal-q").value = ""; palRefresh();
      dlg.showModal(); $("#pal-q").focus();
      await wait(S.fx === "on" ? 200 : 0);
    } else if (!open && dlg.open) { dlg.close(); await frame(); }
  }

  /* ---------- actions ---------- */
  // Theme change: the new theme is revealed by a wipe over a still page (clip of the new snapshot, nothing slides;
  // D0-3 H1-P9). To dark, night comes down from the top; to light, day comes up from the bottom. Reduced motion: a fade.
  async function setTheme(v) {
    const was = html.dataset.theme;
    S.themePref = v; put("theme", v);
    const go = () => { applyFlags(); sceneNow(); keepFocus($("#topbar"), renderTopbar); renderSheet(); spy(); };
    const to = resolvedTheme();
    if (document.startViewTransition && S.fx === "on" && to !== was) {
      html.dataset.vt = S.reduced ? "fade" : to === "dark" ? "down" : "up";
      const vt = document.startViewTransition(go); await vt.finished.catch(() => {});
      delete html.dataset.vt;
    } else { go(); await frame(); }
    if (!motionOK() || html.dataset.theme === was) return;
    const win = $("#scene #window"), btn = $(".chip--theme .ico");
    const A = [];
    if (win && html.dataset.theme === "dark") A.push(win.animate([{ opacity: 0 }, { opacity: 1 }], { duration: S.reduced ? 160 : 320, easing: "ease-out" }));
    if (btn && !S.reduced) A.push(btn.animate([{ transform: "rotate(-90deg) scale(.6)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 220, easing: "cubic-bezier(.34,1.56,.64,1)" }));
    await Promise.all(A.map((a) => a.finished.catch(() => {})));
  }
  async function setFx(v) {
    S.fx = v; put("fx", v); applyFlags(); renderSheet();
    if (v === "off") { stopStars(); stopOccasionFx(); $$(".card.lit").forEach((c) => c.classList.remove("lit")); } else scheduleStar();
    await frame();
  }
  function setMay(v) { S.may = v; put("mascot", v); applyFlags(); renderSheet(); }
  async function setLang(v) {
    S.lang = v; put("lang", v);
    const u = new URL(location.href); u.searchParams.set("lang", v); history.replaceState(null, "", u);
    const go = () => { applyFlags(); renderAll(); };
    if (document.startViewTransition && S.fx === "on") { html.dataset.vt = "fade"; await document.startViewTransition(go).finished.catch(() => {}); delete html.dataset.vt; }
    else go();
    await mascotReady;
  }
  async function refresh() {
    applyState("loading");
    await wait(650);
    applyState("ok");
    pulse($("#live i"));
    toast(LL().refreshed);
  }
  function pulse(el) {
    if (!el || !motionOK()) return Promise.resolve();
    return el.animate([{ transform: "scale(.6)", opacity: 0.9 }, { transform: "scale(1.6)", opacity: 0 }], { duration: 700, easing: "cubic-bezier(.2,.8,.2,1)", pseudoElement: "::after" }).finished.catch(() => {});
  }
  // Rolling digits (direction-aware): transform only; tabular numerals keep every digit the same width.
  async function roll(el, next) {
    const prev = el.textContent;
    if (!motionOK() || prev.length !== next.length) { el.textContent = next; return; }
    const up = Number(next.replace(/\D/g, "")) >= Number(prev.replace(/\D/g, ""));
    el.setAttribute("aria-label", next);
    el.innerHTML = [...next].map((ch, i) => (ch === prev[i] || !/\d/.test(ch)) ? esc(ch)
      : `<span class="roll" aria-hidden="true"><span>${up ? `<span>${prev[i]}</span><span>${ch}</span>` : `<span>${ch}</span><span>${prev[i]}</span>`}</span></span>`).join("");
    const spans = $$(".roll > span", el);
    const kf = up ? [{ transform: "translateY(0)" }, { transform: "translateY(-50%)" }] : [{ transform: "translateY(-50%)" }, { transform: "translateY(0)" }];
    const anims = spans.map((s, i) => S.reduced
      ? s.animate([{ opacity: 0.2 }, { opacity: 1 }], { duration: 200, fill: "backwards" })
      : s.animate(kf, { duration: 480, delay: i * 45, easing: "cubic-bezier(.3,1.35,.5,1)", fill: "both" }));
    if (S.reduced) spans.forEach((sp) => { sp.style.transform = up ? "translateY(-50%)" : "none"; });
    await Promise.all(anims.map((a) => a.finished.catch(() => {})));
    anims.forEach((a) => a.cancel());
    el.textContent = next; el.removeAttribute("aria-label");
  }
  function wash(el, dir) {
    if (!el || !motionOK()) return Promise.resolve();
    el.dataset.wash = dir > 0 ? "up" : "down";
    return el.animate([{ opacity: 0 }, { opacity: 1, offset: 0.18 }, { opacity: 1, offset: 0.6 }, { opacity: 0 }], { duration: 1000, easing: "ease-out", pseudoElement: "::before" }).finished.catch(() => {});
  }
  async function tick() {
    if (S.state !== "ok" && S.state !== "stale") applyState("ok", true);
    S.usdSell += 30; S.usdChange += 30;
    const d = ict(nowMs()); S.updated = `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}`;
    if (S.state === "ok") $("#upd").textContent = tt(T().prices.updated, { t: S.updated });
    const el = $("#usd-sell"), chg = $("#usd-chg [data-chg]");
    const p1 = roll(el, fmt(S.usdSell));
    const p2 = chg ? roll(chg, "+" + fmt(Math.abs(S.usdChange))) : null;
    $("#pr-live").textContent = `USD ${T().prices.sell} ${fmt(S.usdSell)}`;
    await Promise.all([p1, p2, wash(el.closest(".kpi__big"), 1), pulse($("#live i"))]);
  }
  async function recheck(btn) {
    const sub = $("#inc-sub"), L2 = LL(); if (!sub || btn.disabled) return;
    btn.disabled = true; $("span", btn).textContent = L2.checking;
    await wait(700);
    const d = ict(nowMs());
    sub.textContent = tt(L2.stillDown, { t: `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}:${pad(d.getUTCSeconds())}` });
    $("span", btn).textContent = T().states.retry; btn.disabled = false;
    const dot = $("#inc-dot");
    if (dot && motionOK()) await dot.animate(S.reduced ? [{ opacity: 0.4 }, { opacity: 1 }] : [{ transform: "scale(1)" }, { transform: "scale(1.45)" }, { transform: "scale(1)" }], { duration: 520, easing: "cubic-bezier(.34,1.56,.64,1)" }).finished.catch(() => {});
  }
  // Offline banner retry reports its result (borrowed from H3): "checking…", then when and what was found.
  async function offlineRetry(btn) {
    const msg = $("#off-msg"), L2 = LL(); if (!msg || btn.disabled) return;
    btn.disabled = true; msg.textContent = L2.offChecking;
    await wait(800);
    const d = ict(nowMs());
    msg.textContent = tt(L2.offStill, { t: `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}:${pad(d.getUTCSeconds())}` });
    btn.disabled = false;
  }
  async function press(el) {
    el = el || $('[data-demo="press"]');
    el.classList.add("is-pressed"); await wait(140); el.classList.remove("is-pressed"); await wait(360);
  }

  /* ---------- occasion decorations (still) and the one-time effect (≤ 3 s, then still) ---------- */
  async function renderDeco() {
    const box = $("#deco"); if (!box) return;
    const o = currentOccasion(), rain = slot === "rain" || (o && o.id === "mua-mua");
    let out = "";
    if (o && o.deco && o.deco !== "deco-rain") {
      const txt = await art(o.deco);
      if (txt) {
        if (o.deco === "deco-tet") out += `<div class="deco deco--tl">${txt}</div><div class="deco deco--tr deco--mirror"><svg viewBox="0 0 300 200" aria-hidden="true" focusable="false"><use href="#deco-tet"/></svg></div>`;
        else if (o.deco === "deco-trungthu") out += `<div class="deco deco--tr">${txt}</div>`;
        else if (o.deco === "deco-noel") out += `<div class="deco deco--strip">${txt}</div>`;
      }
    }
    if (rain) { const r = await art("deco-rain"); if (r) out += `<div class="deco deco--rain">${r}</div>`; }
    box.innerHTML = out;
    box.dataset.occ = o ? o.id : "";
    // Trung thu: the mooncake ring around the moon, inside the scene so it follows the moon
    const moon = $("#scene-art #moon"), old = $("#scene-art .tt-ring");
    if (old) old.remove();
    if (moon && o && o.id === "trungthu" && $("#trungthu-ring")) moon.insertAdjacentHTML("beforeend", '<use class="tt-ring" href="#trungthu-ring" x="828" y="36" width="100" height="100"/>');
  }
  const PARTS = {
    mai: () => '<svg viewBox="0 0 24 24"><g fill="#f7c948" stroke="#c98a1c" stroke-width=".8">' + [0, 72, 144, 216, 288].map((a) => `<ellipse cx="12" cy="6.8" rx="3.4" ry="4.6" transform="rotate(${a} 12 12)"/>`).join("") + '</g><circle cx="12" cy="12" r="2.3" fill="#e0791f"/></svg>',
    petal: () => '<svg viewBox="0 0 24 24"><path d="M12 3c5 3 6 10 0 18C6 13 7 6 12 3z" fill="#f6b3c4" stroke="#de7f99" stroke-width=".8"/></svg>',
    snow: () => '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="6" fill="#fbf7f0"/></svg>',
    spark: () => '<svg viewBox="0 0 24 24"><path d="M12 2l2 8 8 2-8 2-2 8-2-8-8-2 8-2z" fill="#f2c14e"/></svg>',
    star: () => '<svg viewBox="0 0 24 24"><path d="M12 2.5l2.6 6.2 6.7.5-5.1 4.4 1.6 6.5L12 16.6l-5.8 3.5 1.6-6.5-5.1-4.4 6.7-.5z" fill="#f7cf4e" stroke="#d8433a" stroke-width=".8"/></svg>',
    lantern: () => '<svg viewBox="0 0 24 24"><path d="M12 3l6 7-2.4 8H8.4L6 10z" fill="#e2503f" stroke="#f2c14e" stroke-width="1"/><circle cx="12" cy="12" r="2" fill="#ffe08a"/></svg>',
    rain: () => '<svg viewBox="0 0 24 24"><path d="M14 2 9 22" stroke="#7fa79c" stroke-width="1.6" stroke-linecap="round"/></svg>',
  };
  let occAnims = [];
  function stopOccasionFx() { occAnims.forEach((a) => a.cancel()); occAnims = []; const l = $("#fxlayer"); if (l) l.innerHTML = ""; }
  async function playOccasion() {
    stopOccasionFx();
    const o = currentOccasion(), layer = $("#fxlayer");
    if (!o || !o.fx || !layer || !motionOK() || S.reduced) return;
    const W = layer.clientWidth, H = Math.min(layer.clientHeight, innerHeight), n = W < 760 ? 12 : 20, rise = o.fx === "lantern";
    let seed = 11; const R = () => { seed = (seed * 9301 + 49297) % 233280; return seed / 233280; };
    let html2 = "";
    for (let i = 0; i < n; i++) html2 += `<span class="part part--${o.fx}">${PARTS[o.fx]()}</span>`;
    layer.innerHTML = html2;
    occAnims = $$(".part", layer).map((p) => {
      const x = R() * W, dx = (R() - 0.5) * 120, rot = (R() - 0.5) * 540, s = 0.6 + R() * 0.7;
      const y0 = rise ? H * (0.7 + R() * 0.3) : -30 - R() * 60, y1 = rise ? H * (0.05 + R() * 0.3) : H * (0.55 + R() * 0.4);
      const dur = o.fx === "rain" ? 700 + R() * 500 : 1700 + R() * 900, delay = R() * 400;
      return p.animate([
        { transform: `translate(${x}px, ${y0}px) rotate(0deg) scale(${s})`, opacity: 0 },
        { opacity: 1, offset: 0.15 },
        { opacity: 1, offset: 0.7 },
        { transform: `translate(${x + dx}px, ${y1}px) rotate(${o.fx === "rain" ? 0 : rot}deg) scale(${s})`, opacity: 0 },
      ], { duration: dur, delay, easing: rise ? "cubic-bezier(.3,.6,.4,1)" : "cubic-bezier(.35,.1,.6,1)", fill: "backwards" });
    });
    await Promise.all(occAnims.map((a) => a.finished.catch(() => {})));
    stopOccasionFx();
  }

  /* ---------- entrance (first visit, < 600 ms: scene, Today card, launcher tiles) ---------- */
  async function entrance() {
    html.classList.remove("pre-entrance");
    if (S.fx === "off") return;
    const fade = S.reduced;
    const sc = $("#scene"), card = $("#today"), door = $("#apps"), tiles = $$("#apps .tile");
    const A = [];
    A.push(sc.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 260, easing: "ease-out", fill: "backwards" }));
    A.push(card.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(16px) scale(.985)" }, { opacity: 1, transform: "none" }], { duration: 320, delay: 80, easing: "cubic-bezier(.2,.9,.25,1.05)", fill: "backwards" }));
    A.push(door.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(16px)" }, { opacity: 1, transform: "none" }], { duration: 300, delay: 130, easing: "cubic-bezier(.2,.9,.25,1.05)", fill: "backwards" }));
    // tiles arrive row by row, lightly by column
    const tops = [...new Set(tiles.map((a) => Math.round(a.getBoundingClientRect().top)))].sort((x, y) => x - y);
    tiles.forEach((a, i) => {
      const row = tops.indexOf(Math.round(a.getBoundingClientRect().top)), col = tiles.filter((b, j) => j < i && Math.round(b.getBoundingClientRect().top) === tops[row]).length;
      A.push(a.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(10px)" }, { opacity: 1, transform: "none" }], { duration: 180, delay: Math.min(340, 170 + row * 36 + col * 10), easing: "cubic-bezier(.2,.8,.2,1)", fill: "backwards" }));
    });
    const m = $(".mascot__btn"), hint = $("#mascothint:not([hidden])");
    if (m) A.push(m.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(14px) scale(.85)" }, { opacity: 1, transform: "none" }], { duration: 260, delay: 220, easing: "cubic-bezier(.34,1.56,.64,1)", fill: "backwards" }));
    if (hint) A.push(hint.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateX(8px) scale(.96)" }, { opacity: 1, transform: "none" }], { duration: 200, delay: 300, easing: "cubic-bezier(.2,.8,.2,1)", fill: "backwards" }));
    // night countryside: the window lights up and the fireflies glow once
    const win = $("#scene #window"), ff = $("#scene #fireflies");
    if (win && !fade) A.push(win.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 300, delay: 200, easing: "ease-out", fill: "backwards" }));
    if (ff && !fade) ff.animate([{ opacity: 0 }, { opacity: 1, offset: 0.5 }, { opacity: 0.7 }], { duration: 1400, delay: 300, easing: "ease-in-out", fill: "backwards" }); // not awaited (D0-4 N5)
    await Promise.all(A.map((a) => a.finished.catch(() => {})));
  }

  /* ---------- idle mode ---------- */
  let idleT;
  const IDLE_MS = 90000;
  function setIdle(on) {
    if (S.idle === on) return;
    S.idle = on; html.classList.toggle("is-idle", on);
    if (on) { stopStars(); stopOccasionFx(); document.getAnimations().forEach((a) => { if (a.effect && a.effect.target && !a.effect.target.closest(".idle-veil")) a.finish && a.finish(); }); }
    else scheduleStar();
  }
  let forcedIdle = false;
  function poke() { if (S.idle && !forcedIdle) setIdle(false); clearTimeout(idleT); idleT = setTimeout(() => setIdle(true), IDLE_MS); }

  /* ---------- shooting star: dark theme at night, effects on, ≤ 1 per ~20 s, stops in idle ---------- */
  let starT;
  function stopStars() { clearTimeout(starT); starT = null; }
  function scheduleStar(first) {
    stopStars();
    if (S.fx !== "on" || S.idle || S.reduced || PAGE !== "home") return;
    starT = setTimeout(shootStar, first ? 7000 : 20000 + Math.random() * 12000);
  }
  function shootStar() {
    starT = null;
    if (slot !== "night" || html.dataset.theme !== "dark" || document.hidden || !motionOK() || scrollY > 300) return scheduleStar();
    const sc = $("#scene"), el = $(".shoot"), card = $("#today").getBoundingClientRect(), W = sc.clientWidth;
    // a lane that never crosses the glass card (no blur over moving content)
    const x = W - card.right > 260 ? card.right + 40 + Math.random() * (W - card.right - 300) : 20 + Math.random() * W * 0.4;
    const y = 90 + Math.random() * 40;
    const a = el.animate([
      { opacity: 0, transform: `translate(${x}px, ${y}px) rotate(24deg) scaleX(.3)` },
      { opacity: 1, offset: 0.25 },
      { opacity: 0, transform: `translate(${x + 190}px, ${y + 85}px) rotate(24deg) scaleX(1)` },
    ], { duration: 900, easing: "cubic-bezier(.3,.1,.6,1)" });
    a.finished.catch(() => {}).then(() => scheduleStar());
  }

  /* ---------- jump bar: current section = last target whose top passed 40 % of the viewport, in page order ---------- */
  let spyRaf = 0;
  function spy() {
    spyRaf = 0;
    const ids = ["top", "apps", "markets", "overview", "news"], line = innerHeight * 0.4;
    const side = (() => { const a = $("#apps"), b = $("#today"); return a && b && Math.abs(a.getBoundingClientRect().top - b.getBoundingClientRect().top) < 80; })();
    let cur = "top";
    if (scrollY > 8) ids.forEach((id) => { const el = document.getElementById(id); if (el && el.getBoundingClientRect().top <= line) cur = id === "apps" && side ? "top" : id; });
    if (scrollY > 8 && innerHeight + scrollY >= document.documentElement.scrollHeight - 4) cur = "news";
    $$("#jump a").forEach((a) => a.setAttribute("aria-current", a.dataset.jump === cur ? "true" : "false"));
  }

  /* ---------- events ---------- */
  function bind() {
    document.addEventListener("click", (e) => {
      const ab = e.target.closest("[data-about]"); if (ab) { e.preventDefault(); openAbout(ab); return; }
      const pi = e.target.closest("[data-pal]"); if (pi) { const it = palItems[+pi.dataset.pal]; palette(false).then(() => it.run()); return; }
      const gt = e.target.closest(".group__toggle");
      if (gt) {
        const open = gt.getAttribute("aria-expanded") !== "true", id = gt.getAttribute("aria-controls").replace(/-body$/, "");
        setGroup(gt, open, true);
        // remembered only after the user collapses: an open group leaves no trace
        put("groups", JSON.stringify(collapsed().filter((x) => x !== id).concat(open ? [] : [id])));
        fitScene();
        return;
      }
      const el = e.target.closest("[data-act]");
      if (!el) return;
      const a = el.dataset.act, inSheet = !!el.closest("#sheet");
      const viaSheet = (fn) => (inSheet ? sheet(false).then(fn) : fn());
      if (a === "palette") viaSheet(() => palette(true));
      else if (a === "lang") viaSheet(() => setLang(S.lang === "vi" ? "en" : "vi"));
      else if (a === "theme") { setTheme(el.dataset.v); const m = $("#thememenu"); if (m.matches(":popover-open")) m.hidePopover(); }
      else if (a === "theme-menu") openPop("thememenu", el);
      else if (a === "fx") setFx(S.fx === "on" ? "off" : "on");
      else if (a === "may") setMay(S.may === "on" ? "off" : "on");
      else if (a === "refresh") viaSheet(() => refresh());
      else if (a === "top") viaSheet(() => { scrollTo({ top: 0, behavior: S.reduced || S.fx === "off" ? "auto" : "smooth" }); $(".brand").focus({ preventScroll: true }); });
      else if (a === "donate") viaSheet(() => openPop("donate", inSheet ? $(".chip--ctl") : el));
      else if (a === "sheet") sheet(true);
      else if (a === "sheet-close") sheet(false);
      else if (a === "pop-x") { const o = el.closest(".pop"); if (o) o.hidePopover(); }
      else if (a === "recheck") recheck(el);
      else if (a === "retry") refresh();
      else if (a === "offline-retry") offlineRetry(el);
      else if (a === "today-more") { S.todayOpen = !S.todayOpen; el.setAttribute("aria-expanded", S.todayOpen); $("#today").classList.toggle("is-open", S.todayOpen); fitScene(); }
      else if (a === "month") {
        const d = +el.dataset.d, [y, m] = shownMonth();
        if (!d) { S.month = null; renderMonth(); return; }
        const nm = m + d, ny = y + (nm < 1 ? -1 : nm > 12 ? 1 : 0), mm = ((nm + 11) % 12) + 1;
        if (ny < 2026 || ny > 2027) toast(LL().mockMonth); else { S.month = [ny, mm]; renderMonth(); }
      }
      else if (a === "hint-x") { $("#mascothint").hidden = true; put("hint", "seen"); $(".mascot__btn").focus(); }
      else if (a === "mascot-hi") {
        const h = $("#mascothint"); h.hidden = !h.hidden;
        const b = $(".mascot__art");
        if (!h.hidden && motionOK() && !S.reduced) { b.animate([{ transform: "translateY(0)" }, { transform: "translateY(-8px) rotate(-4deg)" }, { transform: "translateY(0)" }], { duration: 520, easing: "cubic-bezier(.34,1.56,.64,1)" }); blink(120); }
      }
    });
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); palette(!$("#palette").open); return; }
      if ($("#palette").open && e.target.id === "pal-q") {
        if (e.key === "ArrowDown") { e.preventDefault(); palMove(1); }
        else if (e.key === "ArrowUp") { e.preventDefault(); palMove(-1); }
        else if (e.key === "Tab") { e.preventDefault(); palMove(e.shiftKey ? -1 : 1); }
        else if (e.key === "Enter" && !e.isComposing && palItems[palSel]) { e.preventDefault(); const it = palItems[palSel]; palette(false).then(() => it.run()); }
      }
      if (e.key === "Escape") { const p = $("#about"); if (p.matches(":popover-open")) p.hidePopover(); }
    });
    document.addEventListener("input", (e) => { if (e.target.id === "pal-q") palRefresh(); });
    $("#palette").addEventListener("close", () => html.classList.remove("pal-open"));
    $("#sheet").addEventListener("click", (e) => {
      const d = e.currentTarget, r = d.getBoundingClientRect();
      if (e.target === d && (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom)) sheet(false);
    });
    $("#sheet").addEventListener("cancel", (e) => { e.preventDefault(); sheet(false); });
    $("#sheet").addEventListener("close", () => { html.classList.remove("sheet-open"); if (sheetReturn && sheetReturn.isConnected && !$("#palette").open && !$(".pop:popover-open")) sheetReturn.focus({ preventScroll: true }); });
    $("#palette").addEventListener("click", (e) => { if (e.target === e.currentTarget) palette(false); });
    // hover light that follows the pointer (fine pointers, effects on)
    const fine = mq("(hover: hover) and (pointer: fine)");
    let lit = null;
    document.addEventListener("pointermove", (e) => {
      if (!fine.matches || S.fx !== "on") return;
      const card = e.target.closest && e.target.closest(".card, .door");
      if (lit && lit !== card) lit.classList.remove("lit");
      lit = card; if (!card) return;
      const r = card.getBoundingClientRect();
      card.style.setProperty("--mx", (e.clientX - r.left) + "px"); card.style.setProperty("--my", (e.clientY - r.top) + "px");
      card.classList.add("lit");
    }, { passive: true });
    ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"].forEach((ev) => addEventListener(ev, poke, { passive: true, capture: true }));
    addEventListener("scroll", () => { if (!spyRaf) spyRaf = requestAnimationFrame(spy); }, { passive: true });
    addEventListener("scroll", () => { const o = $(".pop:popover-open"); if (!o) return; const own = o.id === "about" ? aboutOwner : $(`[aria-controls="${o.id}"]`); if (own) placePop(o, own); }, { passive: true });
    let rz; addEventListener("resize", () => { clearTimeout(rz); rz = setTimeout(() => { fitScene(); placeSky(); spy(); }, 120); });
    document.addEventListener("visibilitychange", () => { if (document.hidden) stopStars(); else scheduleStar(); });
    mq("(prefers-reduced-motion: reduce)").addEventListener("change", (e) => { if (P.get("reduced") !== "1") { S.reduced = e.matches; applyFlags(); } });
    bindPopovers();
  }

  /* ---------- 404: the mascot lost, the way home, the language switch and six apps as exits ---------- */
  async function render404() {
    const t = T(), L2 = LL(), other = S.lang === "vi" ? "en" : "vi";
    document.title = `404 · ${t.brand}`;
    // every app, "Nhà làm" first (D0-4 N14)
    const exits = APPS.filter((a) => a.kind === "own").concat(APPS.filter((a) => a.kind === "selfhost")).map((s) => { const id = s.id;
      return `<li><a class="btile press" href="${s.url}" rel="noopener"><img src="${Q.iconBase}${s.icon}" alt="" width="26" height="26"><span>${svcName(id)[0]}</span></a></li>`;
    }).join("");
    $("#nf").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="nf__may" aria-hidden="true"><span class="nf__art"></span><svg class="nf__q" viewBox="0 0 24 24">${IC.help}</svg></div>
      <p class="nf__code num">404</p><h1>${t.notFound.title}</h1><p class="nf__body">${t.notFound.body}</p>
      <p class="nf__req"><span>${L2.noPage}</span> <code>${esc(location.pathname)}</code></p>
      <div class="nf__acts"><a class="btn press" href="./?lang=${S.lang}">${ic("home")}${L2.home}</a><a class="btn btn--ghost press" href="?lang=${other}" lang="${other}">${ic("globe")}${t.controls.lang}</a></div>
      <p class="nf__lost">${L2.lost}</p><ul class="nf__apps">${exits}</ul>
      <p class="nf__src"><a class="lnk" href="${REPO}" target="_blank" rel="noopener">${ic("code")}${L2.source}</a> <span class="num">${VERSION}</span></p>`;
    html.lang = S.lang;
    $(".nf__art").innerHTML = await mascotSvg("lost");
  }

  /* ---------- demo API (docs/mockups/README.md) ---------- */
  window.demo = {
    entrance: () => entrance(),
    press: () => press(),
    setTheme: (v) => setTheme(v),
    tick: () => tick(),
    palette: (open) => palette(open !== false),
    effects: (on) => setFx(on === false ? "off" : "on"),
    setState: async (n) => { applyState(n); await frame(); },
    idle: async (on) => { forcedIdle = on !== false; setIdle(forcedIdle); await wait(S.fx === "on" ? 650 : 30); },
    // H1 v2 extra: switch the occasion (same values as ?occasion=) and play its effect once; no id = replay
    occasion: async (id) => {
      if (id) { S.occParam = String(id).toLowerCase(); renderMascot(); renderToday(); fitScene(); await renderDeco(); await mascotReady; }
      await playOccasion();
    },
  };

  /* ---------- start ---------- */
  applyFlags();
  preloadScenes();
  if (PAGE === "404") {
    loadScene().then(() => { fitScene(); renderDeco(); });
    render404(); html.classList.remove("pre-entrance");
    if (S.entrance && S.fx === "on") $("#nf").animate([{ opacity: 0, transform: S.reduced ? "none" : "translateY(14px)" }, { opacity: 1, transform: "none" }], { duration: 320, easing: "cubic-bezier(.2,.9,.25,1)" });
    return;
  }
  renderAll();
  bind();
  setInterval(tickClock, 1000);
  setInterval(placeSky, 5 * 60000); // sun and moon move a little every five minutes
  poke();
  const sceneReady = loadScene().then(() => { fitScene(); return renderDeco(); }); // fitScene again: the hint makes room for the moon
  if (S.entrance) entrance(); else html.classList.remove("pre-entrance");
  Promise.all([sceneReady, mascotReady]).then(() => { blink(); playOccasion(); });
  scheduleStar(true);
  if (document.fonts) document.fonts.ready.then(() => { fitScene(); spy(); });
})();
