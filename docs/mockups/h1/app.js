/* H1 "Bầu trời nhà mình" (Our sky). D0 mockup: plain ES, no framework, no build.
   Sections: params/state · strings · icons · time · sky · render · interactions · palette · states · motion · demo API. */
(() => {
  "use strict";
  const Q = window.QD, C = Q.common;
  const P = new URLSearchParams(location.search);
  const html = document.documentElement;
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
  const store = (() => { try { const s = window.localStorage; s.getItem("x"); return s; } catch (e) { return null; } })();
  const get = (k) => (store ? store.getItem(k) : null);
  const put = (k, v) => { if (store) try { store.setItem(k, v); } catch (e) { /* storage full or blocked */ } };
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const PAGE = html.dataset.page;

  /* ---------- state ---------- */
  const mq = (q) => window.matchMedia(q);
  const S = {
    lang: P.get("lang") === "en" ? "en" : (P.get("lang") === "vi" ? "vi" : (get("h1-lang") || "vi")),
    themePref: ["light", "dark", "auto"].includes(P.get("theme")) ? P.get("theme") : (get("h1-theme") || "auto"),
    fx: (P.get("fx") || get("h1-fx") || "on") === "off" ? "off" : "on",
    may: (get("h1-may") || "on") === "off" ? "off" : "on",
    skyParam: P.get("sky") || "auto",
    state: P.get("state") || "ok",
    reduced: P.get("reduced") === "1" || mq("(prefers-reduced-motion: reduce)").matches,
    entrance: P.get("entrance") !== "0",
    t0: Date.parse(P.get("now") || C.now) || Date.parse(C.now),
    start: Date.now(),
    idle: false,
    svc: P.get("svc") === "mixed" ? "mixed" : "up",
    month: 0, // calendar offset from December 2026 (-1 … +1 in the mockup)
    usdSell: C.prices.usd.sell, usdChange: C.prices.usd.change,
    updated: C.prices.updated, // moves with the number on tick() (H1-N6)
    dock: get("h1-dock") === "collapsed" ? "collapsed" : "open", // desktop dock state is remembered (H1-N11)
  };
  if (!["ok", "loading", "stale", "error", "empty", "offline"].includes(S.state)) S.state = "ok";
  // ?sky= without ?now= moves the clock to a typical moment of that slot, so sun, moon, greeting and theme agree.
  const REP = { dawn: "06:10", day: "11:40", golden: "17:12", dusk: "17:58", night: "21:30", rain: "15:20" };
  if (REP[S.skyParam] && !P.get("now")) { S.t0 = Date.parse(`2026-12-17T${REP[S.skyParam]}:00+07:00`); if (S.skyParam !== "rain") S.skyParam = "auto"; }
  const T = () => Q[S.lang];
  const tt = Q.t;
  const fmt = (n, d) => Q.fmt(S.lang, n, d);

  /* ---------- H1-only strings (not yet in shared/data.js; see report) ---------- */
  const L = {
    vi: {
      cal: "Lịch & mưa", good: "Hợp", bad: "Kỵ", truc: "Trực", dirs: "Hướng tốt", elem: "Ngũ hành", tomorrow: "Ngày mai",
      legendGood: "Ngày hoàng đạo", legendEv: "Ngày lễ, sự kiện", mockMonth: "Bản mẫu có từ tháng 11/2026 đến tháng 1/2027",
      month: (m, y) => `Tháng ${m}, ${y}`, shortcuts: "AI & lối tắt", latestVideo: "Video mới nhất",
      vsAdjust: "so với kỳ trước", freshRule: "Số liệu quá 30 phút được đánh dấu “Cũ”.", lastCheck: "Kiểm tra lần cuối",
      tooOld: "quá cũ, chưa rõ trạng thái", unknown: "Chưa rõ", product: "Phần mềm",
      legend: { up: "hoạt động", slow: "chậm", down: "ngừng", unknown: "chưa rõ" },
      offlineRetry: "Thử kết nối lại", lost: "Có thể anh tìm:", release: "Ghi chú phát hành",
      sub: { pass: "Két mật khẩu", files: "Tệp & chia sẻ", photos: "Album gia đình", music: "Thư viện nhạc", films: "Phim tại nhà", plans: "Việc & sự kiện", astro: "Chọn ngày tốt", stocks: "Báo cáo ngày", law: "Tra cứu luật" },
      name: {},
      home: "Về trang chủ", tvNote: "Chỗ của dải giá TradingView · số minh họa", windyNote: "Bản đồ mưa Windy (ECMWF)",
      refreshed: "Đã làm mới dữ liệu", hourly: "Khả năng mưa theo giờ", resp: "Phản hồi", ms: "{n} ms",
      lunarYear: "Năm âm lịch", source: "Nguồn", countdownTo: "Đếm ngược", close: "Đóng", status: "Trạng thái",
      // family status words (borrowed from H3) and what each shape means
      fam: { up: "Nhanh", slow: "Hơi chậm", down: "Đang ngừng", unknown: "Chưa rõ" },
      famTh: { up: "dưới 400 ms", slow: "từ 400 ms", down: "không phản hồi", unknown: "quá 3 phút chưa có kết quả" },
      allGood: "Cả nhà đều ổn", needLook: "{n} dịch vụ cần để ý", running: "{up}/{all} đang chạy", checkEvery: "Kiểm tra mỗi 60 giây",
      downSince: "{x} ngừng phản hồi từ {t}", downFor: "Đã {n} phút · lần kiểm tra cuối {t}",
      slowNow: "{x} hơi chậm · {ms} ms", unknownNow: "{x} chưa rõ · {n} phút chưa có kết quả",
      checking: "Đang kiểm tra…", stillDown: "Kiểm tra lại lúc {t}: vẫn chưa phản hồi",
      ago: "{n} phút trước", sheet: "Điều khiển nhanh",
      hintTouch: "Chào anh! Chạm kính lúp để tìm nhanh mọi thứ nhé.",
      noPage: "Không có trang",
      about: {
        today: "Giờ, ngày dương và âm, can chi, ngày tốt xấu từ QMystic, thời tiết TP.HCM lúc này và ngày lễ sắp tới.",
        prices: "Tỷ giá USD, vàng miếng SJC và xăng E10 RON 95-V. Mỗi dòng ghi nguồn; tăng giảm so với đầu ngày, xăng so với kỳ điều chỉnh trước.",
        world: "Vàng, dầu thô, chỉ số USD và Bitcoin từ TradingView. Bản mẫu dùng số minh họa.",
        shortcuts: "Trợ lý AI (ChatGPT, Gemini, Copilot, Claude, Grok), bảng giá của các công ty chứng khoán và kênh YouTube Đu đỉnh với tuổi của video mới nhất.",
        calendar: "Lịch tháng với ngày âm dưới mỗi ngày dương; chấm vàng là ngày hoàng đạo. Chi tiết ngày lấy từ QMystic.",
        rain: "Dự báo mưa TP.HCM: tóm tắt 6 giờ tới, ba ngày và từng khung giờ; bản đồ Windy mô hình ECMWF.",
        newsDom: "Tin mới từ VnExpress, cập nhật mỗi 15 phút.",
        newsWorld: "Tin thế giới từ Google News, cập nhật mỗi 15 phút.",
      },
    },
    en: {
      cal: "Calendar & rain", good: "Good for", bad: "Avoid", truc: "Day officer", dirs: "Good directions", elem: "Element", tomorrow: "Tomorrow",
      legendGood: "Auspicious day", legendEv: "Holiday or event", mockMonth: "The mockup has November 2026 to January 2027",
      month: (m, y) => new Date(Date.UTC(y, m - 1, 1)).toLocaleDateString("en-GB", { month: "long", year: "numeric", timeZone: "UTC" }), shortcuts: "AI & shortcuts", latestVideo: "Latest video",
      vsAdjust: "since the last adjustment", freshRule: "Figures older than 30 minutes are marked “Stale”.", lastCheck: "Last check",
      tooOld: "too old to tell", unknown: "Unknown", product: "Software",
      legend: { up: "up", slow: "slow", down: "down", unknown: "unknown" },
      offlineRetry: "Reconnect", lost: "Maybe you were looking for:", release: "Release notes",
      sub: { pass: "Password vault", files: "Files & sharing", photos: "Family albums", music: "Music library", films: "Home cinema", plans: "Tasks & events", astro: "Choosing days", stocks: "Daily report", law: "Law search" },
      name: {},
      home: "Back home", tvNote: "TradingView ticker goes here · sample values", windyNote: "Windy rain map (ECMWF)",
      refreshed: "Data refreshed", hourly: "Chance of rain by hour", resp: "Response", ms: "{n} ms",
      lunarYear: "Lunar year", source: "Source", countdownTo: "Countdown", close: "Close", status: "Status",
      fam: { up: "Fast", slow: "A bit slow", down: "Down", unknown: "Unknown" },
      famTh: { up: "under 400 ms", slow: "400 ms or more", down: "no answer", unknown: "no result for 3 min" },
      allGood: "All good at home", needLook: "{n} services need a look", running: "{up}/{all} up", checkEvery: "Checked every 60 s",
      downSince: "{x} not answering since {t}", downFor: "{n} min so far · last check {t}",
      slowNow: "{x} a bit slow · {ms} ms", unknownNow: "{x} unknown · no result for {n} min",
      checking: "Checking…", stillDown: "Checked again at {t}: still not answering",
      ago: "{n} min ago", sheet: "Quick controls",
      hintTouch: "Hi! Tap the magnifier to find anything fast.",
      noPage: "No page at",
      about: {
        today: "Time, solar and lunar date, can chi, good and bad days from QMystic, Ho Chi Minh City weather now and the next holidays.",
        prices: "USD rate, SJC gold bar and E10 RON 95-V petrol. Each line names its source; change since this morning, petrol since the last adjustment.",
        world: "Gold, crude oil, the USD index and Bitcoin from TradingView. The mockup shows sample values.",
        shortcuts: "AI assistants (ChatGPT, Gemini, Copilot, Claude, Grok), the brokers' trading boards and the Đu đỉnh YouTube channel with the age of its latest video.",
        calendar: "Month view with the lunar day under each solar day; a gold dot marks an auspicious day. Day details come from QMystic.",
        rain: "Rain forecast for Ho Chi Minh City: next 6 hours, three days and by hour; Windy map with the ECMWF model.",
        newsDom: "Latest headlines from VnExpress, refreshed every 15 minutes.",
        newsWorld: "World headlines from Google News, refreshed every 15 minutes.",
      },
    },
  };
  const LL = () => L[S.lang];

  /* ---------- icons (24 px grid, 1.75 stroke, drawn for this mockup) ---------- */
  const IC = {
    sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4"/>',
    moon: '<path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z"/>',
    auto: '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5v17A8.5 8.5 0 0 0 12 3.5z" fill="currentColor" stroke="none"/>',
    fx: '<path d="M12 3l1.6 4.4L18 9l-4.4 1.6L12 15l-1.6-4.4L6 9l4.4-1.6z"/><path d="M18.5 15l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8z"/>',
    cloud: '<path d="M7 18.5h10a4 4 0 0 0 .6-7.95A5.5 5.5 0 0 0 7.1 9.6 4.5 4.5 0 0 0 7 18.5z"/>',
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
    ai: '<path d="M12 4l1.8 4.6L18.5 10l-4.7 1.6L12 16l-1.8-4.4L5.5 10l4.7-1.4z"/><path d="M6 17.5l.7 1.6 1.6.6-1.6.7L6 22l-.7-1.6-1.6-.7 1.6-.6z"/>',
    news: '<rect x="4" y="5" width="16" height="14" rx="2.5"/><path d="M8 9h8M8 12.5h8M8 16h5"/>',
    home: '<path d="M4 11l8-6.5 8 6.5M6.5 9.5V19h11V9.5"/><path d="M10 19v-5h4v5"/>',
    cal: '<rect x="4" y="5.5" width="16" height="14.5" rx="2.5"/><path d="M8 3.5v4M16 3.5v4M4 10h16"/>',
    empty: '<rect x="4" y="6" width="16" height="12" rx="2.5"/><path d="M8 12h8" stroke-dasharray="2 2.5"/>',
    offline: '<path d="M2.5 9a14 14 0 0 1 19 0M5.5 12.5a9.5 9.5 0 0 1 13 0M9 16a4.5 4.5 0 0 1 6 0M12 19.5v.1M3 3l18 18"/>',
    check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
    help: '<circle cx="12" cy="12" r="8.5"/><path d="M9.6 9.4a2.5 2.5 0 1 1 3.4 2.3c-.6.3-1 .8-1 1.5v.6M12 16.6v.2"/>',
    globe: '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.5 2.6 3.5 5.4 3.5 8.5s-1 5.9-3.5 8.5c-2.5-2.6-3.5-5.4-3.5-8.5s1-5.9 3.5-8.5z"/>',
  };
  const ic = (n, cls = "ico") => `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true">${IC[n]}</svg>`;
  // Seasonal glyphs (filled, colour): Christmas bauble, New Year sparkle, Tết apricot blossom (hoa mai).
  const EV_ICON = [
    '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5v2.5" stroke="#9a7a2a" stroke-width="1.6"/><rect x="10" y="5.5" width="4" height="2.6" rx=".8" fill="#c9a23a"/><circle cx="12" cy="14.2" r="6.4" fill="#c73a2e"/><path d="M6.6 12.6c3.4 1.5 7.4 1.5 10.8 0" stroke="#f6d27a" stroke-width="1.3" fill="none"/><circle cx="9.6" cy="11.2" r="1.3" fill="#fff" opacity=".55"/></svg>',
    '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2.5l1.7 6.3 6.3 1.7-6.3 1.7L12 18.5l-1.7-6.3L4 10.5l6.3-1.7z" fill="#d4952a"/><circle cx="18.5" cy="18.5" r="1.6" fill="#7aa6e6"/><circle cx="5.5" cy="19" r="1.1" fill="#e46b5b"/></svg>',
    '<svg viewBox="0 0 24 24" aria-hidden="true"><g fill="#ffd451">' + [0, 72, 144, 216, 288].map((a) => `<ellipse cx="12" cy="6.6" rx="3.3" ry="4.4" transform="rotate(${a} 12 12)"/>`).join("") + '</g><circle cx="12" cy="12" r="2.4" fill="#d9481f"/></svg>',
  ];

  /* ---------- time (Ho Chi Minh City, UTC+7, independent of the browser zone) ---------- */
  const nowMs = () => S.t0 + (Date.now() - S.start);
  const ict = (ms) => new Date(ms + 7 * 3600e3);
  const hm = (s) => { const [h, m] = s.split(":").map(Number); return h * 60 + m; };
  const minsOf = (ms) => { const d = ict(ms); return d.getUTCHours() * 60 + d.getUTCMinutes() + d.getUTCSeconds() / 60; };
  const RISE = hm(C.sun.rise), SET = hm(C.sun.set);
  // Moon: rises about phase × 24 h after the sun (first quarter: around noon), up for ~12 h.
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

  /* ---------- theme, effects, flags ---------- */
  function resolvedTheme() { return S.themePref === "auto" ? (isDarkBySun(minsOf(nowMs())) ? "dark" : "light") : S.themePref; }
  function applyFlags() {
    html.dataset.theme = resolvedTheme();
    html.dataset.fx = S.fx;
    html.dataset.may = S.may;
    html.dataset.reduced = S.reduced ? "1" : "0";
    html.dataset.state = S.state;
    html.lang = S.lang;
    const meta = $('meta[name="theme-color"]');
    if (meta) meta.content = getComputedStyle($(".sky")).getPropertyValue("--s1").trim() || "#33508f";
  }
  const motionOK = () => S.fx === "on" && !S.idle;

  /* ---------- sky (drawn once per slot and on resize; never animated continuously) ---------- */
  let slot = null;
  function rng(seed) { return () => { seed |= 0; seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
  function arcGeom() {
    const sky = $(".sky"), W = sky.clientWidth, H = sky.clientHeight;
    const wrap = $(".hero__body").getBoundingClientRect(), skyR = sky.getBoundingClientRect();
    const card = $("#today").getBoundingClientRect();
    const phone = W < 761 && PAGE === "home";
    const x0 = wrap.left - skyR.left + (phone ? 0 : 0), x1 = wrap.right - skyR.left;
    const hy = phone ? card.top - skyR.top - 8 : PAGE === "home" ? H - 64 : H * 0.62;
    const top = phone ? 78 : 88;
    return { W, H, x0, x1, hy, top, phone, card: { l: card.left - skyR.left, t: card.top - skyR.top, r: card.right - skyR.left, b: card.bottom - skyR.top } };
  }
  // A flattened dome: rises steeply at the horizon, runs along the top, so sun and moon stay clear of the Today card.
  const arcPt = (g, f) => [g.x0 + f * (g.x1 - g.x0), g.hy - Math.pow(Math.max(0, Math.sin(Math.PI * f)), g.phone ? 0.6 : 0.22) * (g.hy - g.top)];
  function cloudShape(cx, cy, s, fill, op) {
    return `<g opacity="${op}" fill="${fill}"><ellipse cx="${cx}" cy="${cy}" rx="${46 * s}" ry="${15 * s}"/><ellipse cx="${cx - 18 * s}" cy="${cy - 8 * s}" rx="${20 * s}" ry="${15 * s}"/><ellipse cx="${cx + 10 * s}" cy="${cy - 14 * s}" rx="${24 * s}" ry="${19 * s}"/><ellipse cx="${cx + 32 * s}" cy="${cy - 4 * s}" rx="${16 * s}" ry="${11 * s}"/></g>`;
  }
  function moonPath(r, illum, waxing) {
    // Lit limb is a half circle; the terminator is a half ellipse with x-radius r·|1 − 2·illum|.
    const k = Math.abs(1 - 2 * illum) * r, gib = illum > 0.5;
    const side = waxing ? 1 : 0;
    return `M0 ${-r} A${r} ${r} 0 0 ${side} 0 ${r} A${k} ${r} 0 0 ${gib ? side : 1 - side} 0 ${-r}Z`;
  }
  function city(g, R, near) {
    const { W, H, phone } = g, sc = phone ? 0.62 : 1;
    let d = "", x = -10, wins = "";
    while (x < W + 10) {
      const w = (near ? 26 : 34) + R() * (near ? 46 : 52);
      const h = ((near ? 22 : 46) + R() * (near ? 46 : 54)) * sc;
      d += `M${x.toFixed(1)} ${H}V${(H - h).toFixed(1)}h${w.toFixed(1)}V${H}Z`;
      if (near && h > 34 * sc) for (let wy = H - h + 8; wy < H - 8; wy += 9) for (let wx = x + 6; wx < x + w - 6; wx += 8) if (R() < 0.16) wins += `<rect class="win" x="${wx.toFixed(1)}" y="${wy.toFixed(1)}" width="2.4" height="3"/>`;
      x += w + (near ? 2 : 6) + R() * 8;
    }
    if (near) { // two landmarks of the Saigon skyline, drawn as simple silhouettes
      const lx = g.x0 + (g.x1 - g.x0) * 0.9, lh = 172 * sc, lw = 30 * sc;
      d += `M${lx - lw} ${H}V${H - lh * 0.62}h${lw * 0.25}V${H - lh * 0.78}h${lw * 0.25}V${H - lh * 0.9}h${lw * 0.25}V${H - lh * 0.97}h${lw * 0.12}L${lx} ${H - lh}l${lw * 0.13} ${lh * 0.03}V${H - lh * 0.9}h${lw * 0.25}V${H - lh * 0.78}h${lw * 0.25}V${H - lh * 0.62}h${lw * 0.25}V${H}Z`;
      const bx = g.x0 + (g.x1 - g.x0) * 0.1, bh = 120 * sc, bw = 22 * sc;
      d += `M${bx - bw} ${H}L${bx - bw * 0.55} ${H - bh}h${bw * 1.1}L${bx + bw} ${H}Z`;
      d += `M${bx - bw * 1.25} ${H - bh * 0.7}h${bw * 0.9}v${5 * sc}h${-bw * 0.9}Z`; // helipad
      const star = `<g transform="translate(${lx} ${H - lh - 7 * sc})"><circle r="${9 * sc}" fill="#ffd56a" opacity=".22"/><path d="M0 ${-5 * sc}L${1.3 * sc} ${-1.3 * sc}L${5 * sc} 0L${1.3 * sc} ${1.3 * sc}L0 ${5 * sc}L${-1.3 * sc} ${1.3 * sc}L${-5 * sc} 0L${-1.3 * sc} ${-1.3 * sc}Z" fill="#ffd56a"/></g>`;
      return `<path class="city-near" d="${d}"/><g class="wins">${wins}</g>${star}`;
    }
    return `<path class="city-far" d="${d}"/>`;
  }
  function drawSky() {
    const sky = $(".sky"); if (!sky) return;
    const m = minsOf(nowMs());
    slot = slotAt(m);
    sky.dataset.slot = slot;
    const g = arcGeom(), R = rng(20261217);
    const ink = slot === "day" ? "#0b1a30" : "#ffffff";
    let s = `<defs><radialGradient id="sg"><stop offset="0" stop-color="#fff6d8" stop-opacity=".95"/><stop offset=".25" stop-color="#ffd884" stop-opacity=".5"/><stop offset="1" stop-color="#ffb35c" stop-opacity="0"/></radialGradient>
      <linearGradient id="cityg" x1="0" y1="0" x2="0" y2="1"><stop class="cg-top" offset="0"/><stop class="cg-bot" offset=".72"/></linearGradient><radialGradient id="mg"><stop offset="0" stop-color="#e9efff" stop-opacity=".45"/><stop offset="1" stop-color="#e9efff" stop-opacity="0"/></radialGradient></defs>`;
    // stars
    const nStars = { night: 110, dusk: 34, dawn: 14, rain: 0, day: 0, golden: 0 }[slot];
    for (let i = 0; i < nStars; i++) {
      const x = R() * g.W, y = R() * (g.hy - 10) * (slot === "night" ? 0.95 : 0.55), r = 0.5 + R() * R() * 1.4, o = 0.35 + R() * 0.6;
      s += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${r.toFixed(2)}" fill="#fff" opacity="${o.toFixed(2)}"/>`;
    }
    if (slot === "night") for (let i = 0; i < 4; i++) { const x = R() * g.W, y = 20 + R() * g.hy * 0.5; s += `<path d="M${x} ${y - 5}l1 4 4 1-4 1-1 4-1-4-4-1 4-1z" fill="#fff" opacity=".85"/>`; }
    // day arc: dashed path, travelled part brighter
    const fSun = (m - RISE) / (SET - RISE);
    let arc = "";
    for (let i = 0; i <= 48; i++) { const [x, y] = arcPt(g, i / 48); arc += (i ? "L" : "M") + x.toFixed(1) + " " + y.toFixed(1); }
    s += `<path d="${arc}" fill="none" stroke="${ink}" stroke-opacity=".28" stroke-width="1.2" stroke-dasharray="2 7" stroke-linecap="round"/>`;
    if (fSun > 0 && fSun < 1) {
      let done = ""; const n = Math.max(2, Math.round(fSun * 48));
      for (let i = 0; i <= n; i++) { const [x, y] = arcPt(g, (i / n) * fSun); done += (i ? "L" : "M") + x.toFixed(1) + " " + y.toFixed(1); }
      s += `<path d="${done}" fill="none" stroke="${slot === "day" ? "#fff" : "#ffd98a"}" stroke-opacity=".7" stroke-width="1.6" stroke-linecap="round"/>`;
    }
    // clouds
    const cl = { day: [5, "#ffffff", 0.85], golden: [4, "#ffe1c8", 0.7], dawn: [3, "#f9cfc4", 0.55], dusk: [3, "#8a6f9e", 0.5], night: [2, "#2c3b66", 0.55], rain: [9, "#6e7a89", 0.9] }[slot];
    for (let i = 0; i < cl[0]; i++) {
      const y0 = g.phone ? 84 : 96, x = R() * g.W, y = y0 + R() * Math.max(20, g.hy - y0 - 30), sc = (g.phone ? 0.6 : 1) * (0.7 + R() * 0.9);
      s += cloudShape(x, y, sc * (slot === "rain" ? 1.5 : 1), cl[1], cl[2]);
    }
    // sun (or its glow below the horizon at dawn and dusk)
    if (slot !== "rain") {
      if (fSun > 0 && fSun < 1) {
        const [x, y] = arcPt(g, fSun), warm = slot === "golden" || fSun < 0.12 || fSun > 0.88;
        s += `<circle cx="${x}" cy="${y}" r="${warm ? 120 : 90}" fill="url(#sg)" opacity="${warm ? 0.95 : 0.7}"/><circle cx="${x}" cy="${y}" r="15" fill="${warm ? "#ffd27a" : "#fff8e0"}"/><circle cx="${x}" cy="${y}" r="15" fill="none" stroke="#fff" stroke-opacity=".55"/>`;
      } else if (slot === "dawn" || slot === "dusk") {
        const [x] = arcPt(g, slot === "dawn" ? 0 : 1);
        s += `<ellipse cx="${x}" cy="${g.hy + 10}" rx="260" ry="130" fill="url(#sg)" opacity=".8"/>`;
      }
    }
    // moon at its real place on the arc (also by day, faintly)
    let mm = m - MOONRISE; if (mm < 0) mm += 1440;
    const fMoon = mm / 720;
    if (fMoon > 0 && fMoon < 1 && slot !== "rain") {
      const [x, y] = arcPt(g, fMoon), r = 13, nightish = slot === "night" || slot === "dusk";
      s += `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(-24)" opacity="${nightish ? 1 : 0.8}">${nightish ? `<circle r="56" fill="url(#mg)"/>` : ""}<circle r="${r}" fill="${nightish ? "#26324f" : "#ffffff"}" opacity="${nightish ? 0.9 : 0.25}"/><path d="${moonPath(r, C.moon.illum, true)}" fill="#f4f6ff"/></g>`;
    }
    // rain streaks
    if (slot === "rain") for (let i = 0; i < 140; i++) { const x = R() * g.W, y = R() * g.H; s += `<path d="M${x.toFixed(1)} ${y.toFixed(1)}l-4 13" stroke="#e6eef8" stroke-opacity="${(0.18 + R() * 0.25).toFixed(2)}" stroke-width="1"/>`; }
    // city: far layer tinted by the sky, near layer in the canvas colour so the page grows out of the skyline
    s += city(g, rng(81), false) + city(g, rng(7), true);
    const svg = $(".sky__svg");
    svg.setAttribute("viewBox", `0 0 ${g.W} ${g.H}`);
    svg.innerHTML = s;
    html.dataset.slot = slot;
  }

  /* ---------- render ---------- */
  const svcName = (id) => T().services.items[id];
  const tileName = (id) => LL().name[id] || svcName(id)[0];

  /* ---------- service status (svc=mixed: Ảnh slow 820 ms, Phim down, Nhạc unknown) ---------- */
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
  function aboutBtn(key, label) { return `<button class="about" type="button" data-about="${key}" aria-expanded="false" aria-label="${esc(tt(T().controls.about, { x: label }))}">${ic("info")}</button>`; }

  function renderTopbar() {
    const t = T(), v = svcSummary();
    const sum = tt(t.services.summary, { up: v.running, all: v.all });
    const list = C.services.map((s) => `${svcName(s.id)[0]}: ${statLabel(svcStat(s).s)}`).join(", ");
    // The jump bar sits between the brand and the chips in the DOM so focus follows the screen (fixed position, z by .hero).
    $("#topbar").innerHTML = `
      <a class="brand" href="#top" aria-label="QHome"><img src="${Q.brandBase}qn-mark-small.svg" alt="" width="36" height="36"><span>${t.brand}</span></a>
      <nav class="jump lg" id="jump"></nav>
      <div class="topbar__end">
        <button class="chip chip--search press" type="button" data-act="palette" aria-label="${esc(t.controls.searchHint)}" aria-keyshortcuts="Control+K Meta+K">${ic("search")}<span>${t.controls.search}</span><kbd>Ctrl K</kbd></button>
        <a class="chip press" href="#apps" data-act="svc" data-s="${v.worst}" aria-label="${esc(sum + ". " + list)}">${shape(v.worst)}<span class="long">${sum}</span><span class="short">${v.running}/${v.all}</span></a>
        <button class="chip chip--icon chip--lang press" type="button" data-act="lang" aria-label="${esc(t.controls.lang)}" lang="${S.lang === "vi" ? "en" : "vi"}"><span style="font-weight:600;font-size:13px">${t.controls.langCode}</span></button>
        <button class="chip chip--icon chip--ctl press" type="button" data-act="sheet" aria-haspopup="dialog" aria-controls="sheet" aria-label="${esc(t.controls.expand)}">${ic("sliders")}</button>
      </div>`;
  }

  function weatherGlyph(night) {
    const body = night
      ? '<path d="M30 8a13 13 0 1 0 15 17A11 11 0 0 1 30 8z" fill="#f2e6b8"/>'
      : '<circle cx="34" cy="20" r="11" fill="#ffc94d"/><circle cx="34" cy="20" r="11" fill="none" stroke="#ffe7a3" stroke-width="2"/>';
    return `<svg viewBox="0 0 64 64" aria-hidden="true">${body}<path d="M18 50h28a10 10 0 0 0 1.5-19.9A13 13 0 0 0 22.4 27 11.5 11.5 0 0 0 18 50z" fill="#fff"/><path d="M18 50h28a10 10 0 0 0 9.6-7.3C53 45 49.6 46 46 46H18a11.4 11.4 0 0 1-10.3-6.5A11.5 11.5 0 0 0 18 50z" fill="#c9d6e6"/></svg>`;
  }

  function renderToday() {
    const t = T(), td = t.today, w = t.weather, W = C.weather, L2 = LL();
    const m = minsOf(nowMs()), night = isDarkBySun(m);
    const next = m < RISE ? tt(w.sunrise, { t: C.sun.rise }) : m < SET ? tt(w.sunset, { t: C.sun.set }) : tt(w.sunriseTomorrow, { t: C.sun.riseTomorrow });
    const p = m < RISE ? 1 - (RISE - m) / (RISE + 1440 - SET) : m < SET ? (m - RISE) / (SET - RISE) : (m - SET) / (RISE + 1440 - SET);
    const evs = td.events.map((e, i) => {
      const parts = td.countdown.split("{n}");
      return `<li class="${i === 2 ? "tet" : ""}"><span class="ev-ico">${EV_ICON[i]}</span><div class="ev"><b>${esc(e.name)}</b><p><span class="ev__d"><span class="num">${esc(e.date)}</span> · </span>${esc(parts[0])}<span class="n num">${e.days}</span>${esc(parts[1] || "")}</p></div></li>`;
    }).join("");
    $("#today").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="today__head"><h2 class="eyebrow" id="today-h">${td.title}</h2><span class="today__greet" id="greet">${t.greeting[greetKey(m)]}</span>${aboutBtn("today", td.title)}</div>
      <div class="today__grid">
        <div>
          <p class="clock num" aria-live="off"><time id="clock"></time><span class="sec" id="sec"></span></p>
          <p class="date">${t.dateLong}</p>
          <div class="lunarrow">
            <p class="seal" title="${esc(td.dayKind)}"><span>${td.dayKind.replace(" ", "</span> <span>")}</span></p>
            <div class="lunarrow__txt"><p class="lunar">${td.lunar}</p><p class="canchi">${td.canchi}</p><p class="truc">${esc(td.truc.split(":")[0])}</p></div>
          </div>
        </div>
        <div class="wx">
          <div class="wx__now">${weatherGlyph(night)}<div><div class="wx__t num">${W.tempC}°</div><div class="wx__sky">${w.sky} · ${w.city}</div></div></div>
          <ul class="wx__list">
            <li>${ic("therm")}${tt(w.feels, { t: W.feelsC })}</li>
            <li>${ic("drop")}${tt(w.humidity, { h: W.humidity })}</li>
            <li>${ic("wind")}${tt(w.wind, { w: W.windKmh })}</li>
            <li><i class="aqi-dot" aria-hidden="true"></i>${tt(w.aqi, { a: W.aqi })}</li>
          </ul>
          <div class="sunline">${ic(m >= RISE && m < SET ? "sunset" : "sunrise")}<span class="num">${next}</span><span class="sunbar" aria-hidden="true"><i style="--p:${Math.max(0.02, Math.min(1, p)).toFixed(3)}"></i></span></div>
        </div>
      </div>
      <ol class="count" aria-label="${esc(L2.countdownTo)}">${evs}</ol>`;
    tickClock();
  }

  // bé Mây, drawn for this mockup. mood "lost" (404): eyes to the side, a small worried mouth.
  function mayCloud(mood) {
    const lost = mood === "lost", ex = lost ? -2.2 : 0;
    return `<svg viewBox="0 0 76 60" aria-hidden="true">
      <path d="M16 52h42a13 13 0 0 0 2-25.8A18 18 0 0 0 25.6 22 14.5 14.5 0 0 0 16 52z" fill="#fff"/>
      <path d="M16 52h42a13 13 0 0 0 12.6-9.8C67 45 63 46.5 58 46.5H16A14.4 14.4 0 0 1 2.4 37 14.5 14.5 0 0 0 16 52z" fill="#dbe5f3"/>
      <circle cx="${31 + ex}" cy="37" r="2.6" fill="#1d2433"/><circle cx="${45 + ex}" cy="37" r="2.6" fill="#1d2433"/>
      <circle cx="${31.8 + ex}" cy="36.1" r=".8" fill="#fff"/><circle cx="${45.8 + ex}" cy="36.1" r=".8" fill="#fff"/>
      <ellipse cx="25" cy="42" rx="3.4" ry="2" fill="#ffb3b3" opacity=".75"/><ellipse cx="51" cy="42" rx="3.4" ry="2" fill="#ffb3b3" opacity=".75"/>
      <path d="${lost ? "M35.5 44q2.5-2 5 0" : "M35 42.5q3 2.6 6 0"}" stroke="#1d2433" stroke-width="1.6" fill="none" stroke-linecap="round"/>
      <g transform="rotate(-14 40 18)"><path d="M26 22c2-9 9-15 18-14 6 .6 10 4 12 9l-4 3c-2-3-4-5-8-5" fill="#d23a2f"/><rect x="24" y="19" width="30" height="7" rx="3.5" fill="#fff6ee"/><circle cx="54" cy="21" r="4" fill="#fff6ee"/></g>
    </svg>`;
  }
  function renderMay() {
    const t = T(), seen = get("h1-may-hint") === "seen";
    // touch screens have no Ctrl K: point at the magnifier chip instead (H1-N5)
    const hint = mq("(hover: none) and (pointer: coarse)").matches ? LL().hintTouch : t.may.hint;
    // Anchored to the Today card: the cloud sits on its top edge, the hint points at the cloud from the left.
    $("#may").innerHTML = `
      <div class="may__hint" id="mayhint" role="status" ${seen ? "hidden" : ""}><span class="prose">${hint}</span><button class="may__x" type="button" data-act="may-x" aria-label="${esc(LL().close)}">${ic("x")}</button></div>
      <button class="may__btn press" type="button" data-act="may-hi" aria-label="${esc(t.controls.may)}">${mayCloud()}</button>`;
  }

  function renderJump() {
    const t = T(), g = t.groups;
    const items = [["top", g.overview, "home"], ["apps", g.apps, "grid"], ["markets", g.markets, "chart"], ["ai", g.ai, "ai"], ["news", t.jumpNews, "news"]];
    $("#jump").setAttribute("aria-label", g.overview + ", " + g.apps + ", " + g.markets + ", " + g.ai + ", " + g.news);
    $("#jump").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>` +
      items.map(([id, lbl, i]) => `<a href="#${id}" data-jump="${id}">${ic(i)}<span>${lbl}</span></a>`).join("") +
      `<button class="jump__search press" type="button" data-act="palette" aria-label="${esc(t.controls.searchHint)}" aria-keyshortcuts="Control+K Meta+K">${ic("search")}<span>${t.controls.search}</span><kbd>Ctrl K</kbd></button>`;
  }

  // Re-rendering a control group keeps keyboard focus on the same control.
  function keepFocus(box, fn) {
    const a = document.activeElement, key = box && box.contains(a) && a.dataset.act ? [a.dataset.act, a.dataset.v || ""] : null;
    fn();
    if (key) { const el = $$("[data-act]", box).find((b) => b.dataset.act === key[0] && (b.dataset.v || "") === key[1]); if (el) el.focus({ preventScroll: true }); }
  }
  function themeIcon() { return S.themePref === "auto" ? "auto" : S.themePref === "dark" ? "moon" : "sun"; }
  // Desktop dock (≥ 1100 px): a column of icon buttons with tooltips. Its collapsed state is remembered (H1-N11).
  function renderDock() {
    const c = T().controls;
    const b = (act, icon, label, pressed, extra = "") => `<button class="dock__btn press" type="button" data-act="${act}" ${pressed != null ? `aria-pressed="${pressed}"` : ""} aria-label="${esc(label)}" ${extra}>${ic(icon)}<span class="tip" aria-hidden="true">${label}</span></button>`;
    const dock = $("#dock"), open = S.dock !== "collapsed";
    dock.classList.toggle("is-collapsed", !open);
    dock.setAttribute("aria-label", c.expand);
    keepFocus(dock, () => { dock.innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <button class="dock__btn dock__toggle" type="button" data-act="dock-collapse" aria-expanded="${open}" aria-label="${esc(open ? c.collapse : c.expand)}">${ic("chev")}<span class="tip" aria-hidden="true">${open ? c.collapse : c.expand}</span></button>
      <span class="dock__sep" aria-hidden="true"></span>
      ${b("theme-menu", themeIcon(), c.theme + ": " + (S.themePref === "auto" ? c.autoHint : c[S.themePref]), null, 'aria-haspopup="menu" aria-controls="thememenu"').replace("dock__btn press", "dock__btn dock__theme press")}
      ${b("fx", "fx", c.effects, S.fx === "on")}
      ${b("may", "cloud", c.may, S.may === "on")}
      <span class="dock__sep" aria-hidden="true"></span>
      ${b("palette", "search", c.searchHint)}
      ${b("refresh", "refresh", c.refresh)}
      ${b("top", "up", c.top)}
      ${b("donate", "beer", c.donate, null, 'aria-haspopup="dialog" aria-controls="donate"')}`; });
    $("#thememenu").innerHTML = ["light", "dark", "auto"].map((k) => `<button type="button" role="menuitemradio" data-act="theme" data-v="${k}" aria-checked="${S.themePref === k}">${ic(k === "light" ? "sun" : k === "dark" ? "moon" : "auto")}${k === "auto" ? c.autoHint : c[k]}${ic("check", "ico ck")}</button>`).join("");
    $("#thememenu").setAttribute("aria-label", c.theme);
    renderSheet();
  }
  // Phone and tablet (< 1100 px): the same controls as a modal, labelled sheet from the bottom (borrowed from H2),
  // opened by the sliders chip in the top bar. Switches show their state; Escape and the close button return focus.
  function renderSheet() {
    const c = T().controls, L2 = LL(), sh = $("#sheet"); if (!sh) return;
    const seg = ["light", "dark", "auto"].map((k) => `<button class="sheet__seg-b" type="button" data-act="theme" data-v="${k}" aria-pressed="${S.themePref === k}">${ic(k === "light" ? "sun" : k === "dark" ? "moon" : "auto")}<span>${c[k]}</span></button>`).join("");
    const sw = (act, icon, label, on) => `<button class="sheet__row" type="button" data-act="${act}" aria-pressed="${on}">${ic(icon)}<span class="sheet__t">${label}</span><span class="sw" aria-hidden="true"></span></button>`;
    const row = (act, icon, label, extra = "") => `<button class="sheet__row" type="button" data-act="${act}"${extra}>${icon}<span class="sheet__t">${label}</span></button>`;
    sh.setAttribute("aria-labelledby", "sheet-h");
    keepFocus(sh, () => { sh.innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="sheet__head"><h2 class="sheet__h" id="sheet-h">${L2.sheet}</h2><button class="sheet__x" type="button" data-act="sheet-close" aria-label="${esc(L2.close)}">${ic("x")}</button></div>
      <p class="sheet__lbl" id="sheet-theme">${c.theme}</p>
      <div class="sheet__seg" role="group" aria-labelledby="sheet-theme">${seg}</div>
      <div class="sheet__list">
        ${sw("fx", "fx", c.effects, S.fx === "on")}
        ${sw("may", "cloud", c.may, S.may === "on")}
        ${row("palette", ic("search"), c.search)}
        ${row("refresh", ic("refresh"), c.refresh)}
        ${row("lang", `<span class="sheet__code">${c.langCode}</span>`, c.lang, ` lang="${S.lang === "vi" ? "en" : "vi"}"`)}
        ${row("top", ic("up"), c.top)}
        ${row("donate", ic("beer"), c.donate, ' aria-haspopup="dialog"')}
      </div>`; });
  }
  let sheetReturn = null;
  async function sheet(open) {
    const d = $("#sheet");
    if (open && !d.open) {
      sheetReturn = document.activeElement; d.showModal();
      const f = $(".sheet__seg [aria-pressed='true']", d); if (f) f.focus();
      if (S.fx === "on") await d.animate(S.reduced ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(28px)" }, { opacity: 1, transform: "none" }], { duration: S.reduced ? 160 : 280, easing: "cubic-bezier(.2,.9,.25,1.05)" }).finished.catch(() => {});
    } else if (!open && d.open) {
      if (S.fx === "on") await d.animate([{ opacity: 1 }, { opacity: 0, transform: S.reduced ? "none" : "translateY(16px)" }], { duration: 140, easing: "ease-in" }).finished.catch(() => {});
      d.close();
    }
  }

  // Collapsed groups are remembered like theme and effects (S4).
  const collapsed = () => { try { return JSON.parse(get("h1-groups") || "[]"); } catch (e) { return []; } };
  // Collapse really hides the body (H1-N1): [hidden] plus a .group > [hidden] rule; the section is marked for spacing.
  function setGroup(btn, open, animate) {
    const body = document.getElementById(btn.getAttribute("aria-controls")), sec = btn.closest(".group");
    btn.setAttribute("aria-expanded", open); body.hidden = !open; sec.classList.toggle("is-collapsed", !open);
    if (open && animate && motionOK()) body.animate(S.reduced ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(-8px)" }, { opacity: 1, transform: "none" }], { duration: S.reduced ? 160 : 240, easing: "cubic-bezier(.2,.8,.2,1)" });
  }
  function groupHead(id, title, meta = "") {
    const open = !collapsed().includes(id);
    return `<div class="group__head"><h2><button class="group__toggle" type="button" aria-expanded="${open}" aria-controls="${id}-body">${ic("chevd")}<span>${title}</span></button></h2><span class="group__rule" aria-hidden="true"></span>${meta}</div>`;
  }

  function appCard(s, i) {
    const t = T(), [name, sub] = svcName(s.id), v = svcStat(s), st = v.s;
    const full = /bitwarden|chung-khoan|standin/.test(s.icon);
    // One line under the name: what the app is when it is up, what is wrong when it is not (product name lives in the about popover).
    const line = st === "up" ? `<span class="app__sub">${LL().sub[s.id]}</span>`
      : `<span class="app__st">${statLabel(st)}${st === "slow" ? `<span class="app__dot"> · </span><span class="app__ms num">${tt(LL().ms, { n: v.ms })}</span>` : ""}</span>`;
    return `<li class="card app press" data-s="${st}" ${i === 0 ? 'data-demo="press"' : ""} style="--app:${s.color}">
      <a class="app__link" href="${s.url}" target="_blank" rel="noopener" title="${esc(name + " · " + sub)}">
        <span class="app__icon"><img class="${full ? "full" : ""}" src="${Q.iconBase}${s.icon}" alt="" width="40" height="40" loading="lazy" decoding="async">
          <span class="stat" data-s="${st}">${shape(st)}</span></span>
        <span class="app__name">${tileName(s.id)}</span>${line}
        ${st === "up" ? `<span class="sr">, ${t.services.up}</span>` : ""}
      </a>${aboutBtn("app:" + s.id, name)}</li>`;
  }
  // Group head: the family summary ("Cả nhà đều ổn" or "n dịch vụ cần để ý") with the running count.
  function svcSummaryLine() {
    const v = svcSummary(), L2 = LL(), bad = v.all - v.n.up;
    const head = bad ? tt(L2.needLook, { n: bad }) : L2.allGood;
    return `<span class="group__meta svc-sum" data-s="${v.worst}">${shape(v.worst)}<b>${head}</b><span class="num">${tt(L2.running, { up: v.running, all: v.all })}</span></span>`;
  }
  // Under the grid: what each shape means (borrowed from H3's legend, in H1's quiet type).
  function svcLegend() {
    const L2 = LL();
    return `<p class="svc-legend"><span class="sr">${L2.status}: </span>` + ["up", "slow", "down", "unknown"].map((k) => `<span data-s="${k}">${shape(k)}<b>${L2.fam[k]}</b><span>${L2.famTh[k]}</span></span>`).join("") + `<span class="svc-legend__every">${L2.checkEvery}</span></p>`;
  }
  // Incident row (svc=mixed only, borrowed from H3): the down service with since-when and a retry, then the others.
  function incidents() {
    const L2 = LL(), bad = C.services.filter((s) => svcStat(s).s !== "up");
    if (!bad.length) return "";
    const nm = (s) => svcName(s.id)[0], down = bad.find((s) => svcStat(s).s === "down"), rest = bad.filter((s) => s !== down);
    const nowHM = (() => { const d = ict(nowMs()); return `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}`; })();
    const mins = (hhmm) => Math.max(1, Math.round(minsOf(nowMs()) - hm(hhmm)));
    const others = rest.map((s) => { const v = svcStat(s); return `<li data-s="${v.s}">${shape(v.s)}<span>${v.s === "slow" ? tt(L2.slowNow, { x: nm(s), ms: v.ms }) : tt(L2.unknownNow, { x: nm(s), n: mins(v.last) })}</span></li>`; }).join("");
    return `<div class="inc" role="status">
      ${down ? `<div class="inc__main"><span class="inc__dot" id="inc-dot">${shape("down")}</span><p><b>${esc(tt(L2.downSince, { x: nm(down), t: svcStat(down).last }))}</b><span id="inc-sub" class="num">${esc(tt(L2.downFor, { n: mins(svcStat(down).last), t: nowHM }))}</span></p>
        <button class="btn btn--ghost press" type="button" data-act="recheck">${ic("refresh")}<span>${T().states.retry}</span></button></div>` : ""}
      ${others ? `<ul class="inc__o">${others}</ul>` : ""}</div>`;
  }

  // Key numbers (borrowed from H2: large sell figures that roll and tint on change), in H1's card language.
  // Every text sits in .sk spans so the loading skeleton paints bars on the real line boxes and the card keeps its
  // exact height in every state (B2). The name block is the source link: one ≥ 44 px target per figure.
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
      const [src, unit, ...rest] = note.split(" · ");
      const buyLine = buy == null ? sk(cap1(rest.join(" · "))) : sk(`${pr.buy} <b class="num">${buy}</b>`);
      return `
      <div class="kpi" data-k="${cls}">
        <a class="kpi__id" href="${href}" target="_blank" rel="noopener"><span class="pi pi--${cls}" aria-hidden="true">${abbr}</span><span class="kpi__nm"><b>${sk(name)}</b><span class="kpi__src">${sk(src)}${ic("ext")}</span></span></a>
        <p class="kpi__cap">${sk(`${pr.sell} · ${unit}`)}</p>
        <p class="kpi__big"><span class="kpi__v num sk" ${sellId}>${sell}</span></p>
        <p class="kpi__buy">${buyLine}</p>
        ${change}
      </div>`;
    };
    return kpi("usd", "$", pr.usd, pr.usdNote, C.links.usdSrc, fmt(c.usd.buy), fmt(S.usdSell), chg(S.usdChange, 0, pr.vsStart, "usd-chg"), 'data-demo="number" id="usd-sell"') +
      kpi("sjc", "SJC", pr.sjc, pr.sjcNote, C.links.sjcSrc, fmt(c.sjc.buy, 1), fmt(c.sjc.sell, 1), chg(c.sjc.change, 1, pr.vsStart)) +
      kpi("petrol", "E10", pr.petrol, tt(pr.petrolNote, { d: c.petrol.since }), C.links.petrolSrc, null, fmt(c.petrol.sell), chg(c.petrol.change, 0, L2.vsAdjust));
  }

  /* ---------- month grid (Nov 2026 … Jan 2027; lunar months start 10/10, 9/11, 9/12/2026, 8/1 and 6/2/2027) ---------- */
  const LUNAR_STARTS = [[Date.UTC(2026, 9, 10), 9], [Date.UTC(2026, 10, 9), 10], [Date.UTC(2026, 11, 9), 11], [Date.UTC(2027, 0, 8), 12], [Date.UTC(2027, 1, 6), 1]];
  function monthGrid(off) {
    if (!off) return C.calendar.grid;
    const y = 2026 + (off > 0 ? 1 : 0), m = off > 0 ? 1 : 11, first = Date.UTC(y, m - 1, 1), start = first - new Date(first).getUTCDay() * 864e5;
    return Array.from({ length: 42 }, (_, i) => {
      const t = start + i * 864e5, dt = new Date(t), d = dt.getUTCDate(), mm = dt.getUTCMonth() + 1;
      const [s0, lm] = LUNAR_STARTS.filter(([a]) => a <= t).pop(), ld = Math.round((t - s0) / 864e5) + 1;
      return { y: dt.getUTCFullYear(), m: mm, d, lunar: ld === 1 ? `1/${lm}` : String(ld), inMonth: mm === m, today: false, goodDay: false };
    });
  }
  function renderMonth() {
    const t = T(), L2 = LL(), off = S.month, grid = monthGrid(off);
    const evDays = { "12-25": 1, "1-1": 1, "2-6": 1 };
    const wd = t.weekdaysShort.map((d) => `<div class="wd" aria-hidden="true">${d}</div>`).join("");
    const days = grid.map((d, i) => {
      const cls = ["day", d.inMonth ? "" : "out", d.today ? "is-today" : "", d.goodDay ? "good" : "", evDays[d.m + "-" + d.d] ? "ev" : "", i % 7 === 0 ? "sun" : ""].join(" ");
      const lab = `${d.d}/${d.m}, ${S.lang === "vi" ? "âm" : "lunar"} ${d.lunar}${d.goodDay ? ", " + L2.legendGood : ""}`;
      return `<div class="${cls}" role="gridcell" aria-label="${esc(lab)}" ${d.today ? 'aria-current="date"' : ""}><span class="s" aria-hidden="true">${d.d}</span><span class="l ${d.lunar.includes("/") ? "m1" : ""}" aria-hidden="true">${d.lunar}</span></div>`;
    });
    const rows = []; for (let r = 0; r < 6; r++) rows.push(`<div role="row" style="display:contents">${days.slice(r * 7, r * 7 + 7).join("")}</div>`);
    $("#cal-h").textContent = off ? L2.month(off > 0 ? 1 : 11, off > 0 ? 2027 : 2026) : t.monthTitle;
    $("#month").innerHTML = `<div role="row" style="display:contents">${wd}</div>${rows.join("")}`;
  }

  function renderMain() {
    const t = T(), c = C, L2 = LL(), g = t.groups;
    const apps = c.services.map(appCard).join("");
    const tick = c.ticker.map((k) => `<li><b>${t.ticker.names[k.sym]}</b><div class="v num">${fmt(k.v, k.v > 1000 ? 0 : 2)}</div><div class="c num ${k.ch >= 0 ? "up" : "down"}">${k.ch >= 0 ? "+" : "−"}${fmt(Math.abs(k.ch), 2)}%</div></li>`).join("");
    const linkTiles = (arr) => arr.map((a) => `<a class="tile press" href="${a.url}" target="_blank" rel="noopener"><img src="${Q.iconBase}${a.icon}" alt="" width="26" height="26" loading="lazy" class="${/openai|grok/.test(a.icon) ? "invert-dark" : ""}"><span>${a.name}</span></a>`).join("");
    const td = t.today, w = t.weather;
    const rdays = c.weather.days.map((d, i) => `<li><b>${w.days[i]}</b><span class="t">${d.hi}° / ${d.lo}°</span><br><span class="p">${tt(w.rainPct, { p: d.rain })}</span></li>`).join("");
    const bars = c.weather.hourly.map((h) => `<li><span>${h.p}%</span><span class="bt"><i style="--p:${Math.max(0.06, h.p / 40)}"></i></span><span>${h.h}</span></li>`).join("");
    // News: the lead headline with its source and age above it (borrowed from H2), then the numbered rest.
    const news = (items, href, src, age) => items.map((h, i) => i === 0
      ? `<li class="news__lead"><a href="${href}" target="_blank" rel="noopener"><span class="news__kick"><i aria-hidden="true"></i>${src} · <span class="num">${tt(L2.ago, { n: age })}</span></span><span class="prose">${esc(h)}</span></a></li>`
      : `<li><a href="${href}" target="_blank" rel="noopener"><span aria-hidden="true">${pad(i + 1)}</span><span class="prose">${esc(h)}</span></a></li>`).join("");
    const pr = t.prices;
    // Order: apps (the front door), then the month grid right under them, then markets, shortcuts, news.
    $("#main").innerHTML = `
    <section class="group wrap" id="apps" aria-labelledby="apps-h">
      ${groupHead("apps", `<span id="apps-h">${g.apps}</span>`, svcSummaryLine())}
      <div class="apps-body" id="apps-body">${incidents()}<ul class="apps">${apps}</ul>${svcLegend()}</div>
    </section>

    <section class="group wrap" id="overview" aria-labelledby="ov-h">
      ${groupHead("overview", `<span id="ov-h">${L2.cal}</span>`)}
      <div class="calrow" id="overview-body">
        <article class="card cal" aria-labelledby="cal-h">
          <div class="card__head"><h3 id="cal-h">${t.monthTitle}</h3>
            <div class="cal__nav"><button class="icobtn" type="button" data-act="month" data-d="-1" aria-label="${esc(td.prevMonth)}">${ic("chevl")}</button><button class="pill press" type="button" data-act="month" data-d="0">${td.todayBtn}</button><button class="icobtn" type="button" data-act="month" data-d="1" aria-label="${esc(td.nextMonth)}">${ic("chev")}</button></div>
            ${aboutBtn("calendar", t.monthTitle)}</div>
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
          <div class="card__foot"><a class="lnk" href="${c.links.windy}" target="_blank" rel="noopener">${w.openWindy}${ic("ext")}</a><span style="margin-left:auto">${tt(pr.updated, { t: c.prices.updated })}</span></div>
        </article>
      </div>
    </section>

    <section class="group wrap" id="markets" aria-labelledby="mkt-h">
      ${groupHead("markets", `<span id="mkt-h">${g.markets}</span>`)}
      <div class="mkt" id="markets-body">
        <article class="card prices" data-demo="price-card" aria-labelledby="pr-h" aria-busy="false">
          <div class="card__head"><h3 id="pr-h">${pr.title}</h3>
            <span class="sbadge" id="pbadge" hidden></span>
            ${aboutBtn("prices", pr.title)}</div>
          <div class="pbody">
            <div class="kpis" id="prows">${priceKpis()}</div>
            <div class="pstate" id="pstate" hidden></div>
          </div>
          <div class="card__foot"><span class="live" id="live"><i aria-hidden="true"></i><span id="upd" class="num"></span></span><span class="sr" id="pr-live" aria-live="polite"></span></div>
        </article>
        <article class="card world" aria-labelledby="w-h">
          <div class="card__head"><h3 id="w-h">${t.ticker.title}</h3><span class="meta">${t.ticker.note}</span>${aboutBtn("world", t.ticker.title)}</div>
          <ul class="tick">${tick}</ul>
          <p class="ph-note">${L2.tvNote}</p>
          <div class="card__foot"><a class="lnk" href="${c.links.tradingview}" target="_blank" rel="noopener">${t.ticker.open}${ic("ext")}</a></div>
        </article>
      </div>
    </section>

    <section class="group wrap" id="ai" aria-labelledby="ai-h">
      ${groupHead("ai", `<span id="ai-h">${L2.shortcuts}</span>`)}
      <div class="card shortcuts" id="ai-body">
        ${aboutBtn("shortcuts", L2.shortcuts)}
        <div class="sc"><h3 class="sc__h">${t.ai.title}</h3><div class="sc__tiles">${linkTiles(c.ai)}</div></div>
        <div class="sc"><h3 class="sc__h">${t.brokers.title}</h3><div class="sc__tiles">${linkTiles(c.brokers)}</div></div>
        <div class="sc sc--dd"><h3 class="sc__h">${t.duDinh.title}</h3>
          <a class="tile tile--dd press" href="${c.duDinh.url}" target="_blank" rel="noopener"><img src="${Q.iconBase}youtube.svg" alt="" width="30" height="22"><span><b>${L2.latestVideo}</b><span>${tt(t.duDinh.latest, { n: c.duDinh.daysAgo }).split(" · ").pop()}</span></span></a></div>
      </div>
    </section>

    <section class="group wrap" id="news" aria-labelledby="news-h">
      ${groupHead("news", `<span id="news-h">${g.news}</span>`)}
      <div class="newsrow" id="news-body">
        <article class="card news" aria-labelledby="nd-h">
          <div class="card__head"><h3 id="nd-h">${t.news.domestic}</h3><span class="meta">${tt(t.news.updated, { t: "17:05" })}</span>${aboutBtn("newsDom", t.news.domestic)}</div>
          <ol>${news(t.news.domesticItems, c.links.vnexpress, "VnExpress", 20)}</ol>
          <div class="card__foot"><a class="lnk" href="${c.links.vnexpress}" target="_blank" rel="noopener">${t.news.openVne}${ic("ext")}</a></div>
        </article>
        <article class="card news" aria-labelledby="nw-h">
          <div class="card__head"><h3 id="nw-h">${t.news.world}</h3><span class="meta">${tt(t.news.updated, { t: "17:05" })}</span>${aboutBtn("newsWorld", t.news.world)}</div>
          <ol>${news(t.news.worldItems, c.links.gnews, "Google News", 35)}</ol>
          <div class="card__foot"><a class="lnk" href="${c.links.gnews}" target="_blank" rel="noopener">${t.news.openGn}${ic("ext")}</a></div>
        </article>
      </div>
    </section>`;
    $$(".group__toggle").forEach((b) => setGroup(b, b.getAttribute("aria-expanded") === "true"));
    renderMonth();
    $("#foot").innerHTML = `<div class="wrap"><img class="mk" src="${Q.brandBase}qn-mark-small.svg" alt="" width="28" height="28">
      <span>${t.footer.line} · ${tt(t.footer.build, { b: c.version.build })} · <a class="lnk" href="${c.links.github}/qdash/releases" target="_blank" rel="noopener" title="${esc(L2.release)}">${c.version.app}</a></span>
      <nav aria-label="QHome"><a class="lnk" href="${c.links.github}" target="_blank" rel="noopener">GitHub${ic("ext")}</a>
      <button class="lnk" type="button" data-act="donate" aria-haspopup="dialog" aria-controls="donate">${t.controls.donate}</button>
      <span class="beer">${ic("beer")}<img data-src="${c.links.beer}" alt="" width="40" height="40" onload="this.classList.add('ok')" onerror="this.remove()"></span></nav></div>`;
    // remote images load only when the footer comes near (they may fail offline; the box keeps its size and shows the drawn glass)
    const fio = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { $$("img[data-src]", e.target).forEach((i) => { i.src = i.dataset.src; i.removeAttribute("data-src"); }); fio.disconnect(); } }), { rootMargin: "200px" });
    fio.observe($("#foot"));
    $("#offline").innerHTML = `${ic("offline")}<span>${t.states.offline}</span><button class="banner__btn" type="button" data-act="retry">${ic("refresh")}<span>${L2.offlineRetry}</span></button>`;
    $("#idle span").textContent = t.controls.idle;
    $(".skip").textContent = t.skip;
    applyState(S.state, true);
  }

  function renderAll() {
    document.title = `${T().brand} · ${T().today.title}`;
    renderTopbar(); renderToday(); renderMay(); renderJump(); renderDock(); renderMain(); renderPaletteShell();
    observeJump();
  }

  /* ---------- clock ---------- */
  function tickClock() {
    const ms = nowMs(), d = ict(ms), c = $("#clock"), s = $("#sec");
    if (!c) return;
    const hhmm = `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}`;
    if (c.textContent !== hhmm) { c.textContent = hhmm; c.setAttribute("datetime", hhmm); }
    s.textContent = ":" + pad(d.getUTCSeconds());
    const m = minsOf(ms);
    if (slotAt(m) !== slot) { drawSky(); if (S.themePref === "auto") applyFlags(); renderToday(); }
  }

  /* ---------- states of the price card ---------- */
  // Freshness rule of the sample: fresh under 30 min (ok: 17:00 at 17:12), stale beyond (stale/offline: 16:27, 45 min).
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
    // phone: the head badge would need its own row (and change the card height), so the foot carries the age instead
    if (old) $("#upd").innerHTML = `<span class="upd-l">${tt(t.prices.updated, { t: "16:27" })}</span><span class="upd-s">${tt(st.staleAge, { n: 45 })} · 16:27</span>`;
    else $("#upd").textContent = name === "loading" ? st.loading : tt(t.prices.updated, { t: S.updated });
    if (!silent) $("#pr-live").textContent = name === "ok" ? "" : (name === "loading" ? st.loading : name === "error" ? st.error : name === "empty" ? st.empty : tt(st.staleAge, { n: 45 }));
  }

  /* ---------- popovers ---------- */
  let aboutOwner = null;
  // Phone (≤ 760 px): about and donate popovers are bottom sheets placed by CSS (borrowed from H2).
  // Wider: under the button, aligned to its card's left edge when right-aligning would leave the card (H1-N4),
  // and clamped to the content column; above the button when there is no room below.
  const sheetPops = () => innerWidth <= 760;
  function placePop(pop, btn) {
    if (sheetPops() && !pop.classList.contains("menu")) { pop.style.left = pop.style.top = ""; return; }
    const r = btn.getBoundingClientRect(), pw = pop.offsetWidth, ph = pop.offsetHeight, vw = innerWidth, vh = innerHeight;
    const col = (btn.closest(".wrap") || document.body).getBoundingClientRect();
    const lo = Math.max(12, col.left), hi = Math.min(vw - 12, col.right);
    let left = r.right - pw;
    if (left < lo) { const card = btn.closest(".card, .lg, .shortcuts"); left = card ? card.getBoundingClientRect().left : r.left; }
    left = Math.min(Math.max(lo, left), hi - pw);
    let top = r.bottom + 8;
    if (top + ph > vh - 12) top = Math.max(12, r.top - ph - 8);
    if (btn.closest(".dock") && vw >= 1100) { left = r.left - pw - 12; top = Math.min(Math.max(12, r.top + r.height / 2 - ph / 2), vh - ph - 12); }
    pop.style.left = left + "px"; pop.style.top = top + "px";
  }
  const popX = () => `<button class="pop__x" type="button" data-act="pop-x" aria-label="${esc(LL().close)}">${ic("x")}</button>`;
  function aboutContent(key) {
    const t = T(), L2 = LL();
    if (key.startsWith("app:")) {
      const s = C.services.find((x) => x.id === key.slice(4)), [name, sub] = svcName(s.id), v = svcStat(s);
      const [prod, what] = sub.includes(": ") ? sub.split(": ") : ["", sub];
      const extra = v.s === "up" || v.s === "slow" ? `<dt>${L2.resp}</dt><dd>${tt(L2.ms, { n: v.ms })}</dd>`
        : `<dt>${L2.lastCheck}</dt><dd>${v.last}${v.s === "unknown" ? ` · ${L2.tooOld}` : ""}</dd>`;
      return `<h3>${name}</h3><p class="prose">${what.charAt(0).toUpperCase() + what.slice(1)}</p><dl>${prod ? `<dt>${L2.product}</dt><dd>${prod}</dd>` : ""}<dt>${L2.status}</dt><dd class="pop__st" data-s="${v.s}">${shape(v.s)}${statLabel(v.s)}</dd>${extra}<dt>URL</dt><dd>${host(s.url)}</dd></dl>`;
    }
    if (key === "today") {
      const w = t.weather;
      return `<h3>${t.today.title}</h3><p class="prose">${L2.about.today}</p><dl><dt>${w.city}</dt><dd>${w.season} · ${w.moon}</dd><dt>${t.today.title}</dt><dd class="num">${tt(w.sunrise, { t: C.sun.rise })} · ${tt(w.sunset, { t: C.sun.set })}</dd><dt>${L2.lunarYear}</dt><dd>${t.today.year}</dd></dl><p class="small">${t.today.source}</p>`;
    }
    const titles = { prices: t.prices.title, world: t.ticker.title, shortcuts: L2.shortcuts, calendar: t.monthTitle, rain: t.weather.rainTitle, newsDom: t.news.domestic, newsWorld: t.news.world };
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
    pop.focus({ preventScroll: true });
  }
  function bindPopovers() {
    $$(".pop").forEach((pop) => pop.addEventListener("toggle", (e) => {
      if (e.newState === "closed") {
        const owner = pop.id === "about" ? aboutOwner : $(`[aria-controls="${pop.id}"]`);
        if (owner) { owner.setAttribute("aria-expanded", "false"); if (pop.contains(document.activeElement) || document.activeElement === document.body) owner.focus({ preventScroll: true }); }
      }
    }));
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

  /* ---------- command palette ---------- */
  const norm = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
  function renderPaletteShell() {
    const c = T().controls;
    $("#palette").setAttribute("aria-label", c.search);
    $("#palette").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="pal__in">${ic("search")}<input id="pal-q" type="text" role="combobox" aria-expanded="true" aria-controls="pal-list" aria-autocomplete="list" autocomplete="off" spellcheck="false" placeholder="${esc(c.searchPlaceholder)}" aria-label="${esc(c.searchHint)}"><kbd style="font:500 12px var(--font);padding:4px 7px;border-radius:7px;background:var(--glass-press)">Esc</kbd></div>
      <div class="pal__list" id="pal-list" role="listbox" aria-label="${esc(c.search)}"></div>`;
  }
  let palItems = [], palSel = 0;
  function palRefresh() {
    const t = T(), pg = t.palette, q = $("#pal-q").value.trim(), nq = norm(q);
    const items = [];
    C.services.forEach((s) => { const [n, sub] = svcName(s.id); if (!nq || norm(n + " " + sub).includes(nq)) items.push({ g: pg.groups.apps, label: n, sub, img: Q.iconBase + s.icon, run: () => window.open(s.url, "_blank", "noopener") }); });
    const acts = [() => setTheme(resolvedTheme() === "dark" ? "light" : "dark"), () => setFx(S.fx === "on" ? "off" : "on"), () => refresh(), () => setLang(S.lang === "vi" ? "en" : "vi")];
    const actIcons = ["moon", "fx", "refresh", "globe"];
    pg.actions.forEach((a, i) => { if (!nq || norm(a).includes(nq)) items.push({ g: pg.groups.actions, label: a, icon: actIcons[i], run: acts[i] }); });
    if (!nq || norm(pg.dateHit).includes(nq) || "tet".includes(nq)) items.push({ g: pg.groups.dates, label: pg.dateHit, icon: "cal", run: () => location.assign("#overview") });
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
      html.classList.add("pal-open");
      $("#pal-q").value = ""; palRefresh();
      dlg.showModal(); $("#pal-q").focus();
      await wait(S.fx === "on" ? 200 : 0);
    } else if (!open && dlg.open) { dlg.close(); await frame(); }
  }

  /* ---------- actions ---------- */
  // Theme change as a sky event (≤ 400 ms): the old page is lifted away like a curtain over the horizon, so the new
  // theme rises from below (to dark: night rises) or comes down from above (to light: daylight falls). Each pixel is
  // either old or new, never a grey mix (transform only, on the view-transition snapshots). Then the city's windows
  // light up (to dark) or the dock icon turns. Reduced motion: a short fade.
  async function setTheme(v) {
    const was = html.dataset.theme;
    S.themePref = v; put("h1-theme", v);
    const go = () => { applyFlags(); renderDock(); };
    const to = resolvedTheme();
    if (document.startViewTransition && S.fx === "on" && to !== was) {
      html.dataset.vt = S.reduced ? "fade" : to === "dark" ? "rise" : "fall";
      const vt = document.startViewTransition(go); await vt.finished.catch(() => {});
      delete html.dataset.vt;
    } else { go(); await frame(); }
    if (!motionOK() || html.dataset.theme === was) return;
    const wins = $(".sky .wins"), btn = $(".dock__theme .ico");
    const A = [];
    if (wins && html.dataset.theme === "dark") A.push(wins.animate([{ opacity: 0 }, { opacity: 1 }], { duration: S.reduced ? 160 : 200, easing: "ease-out" }));
    if (btn && !S.reduced) A.push(btn.animate([{ transform: "rotate(-90deg) scale(.6)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 200, easing: "cubic-bezier(.34,1.56,.64,1)" }));
    await Promise.all(A.map((a) => a.finished.catch(() => {})));
  }
  async function setFx(v) {
    S.fx = v; put("h1-fx", v); applyFlags(); renderDock();
    if (v === "off") { stopStars(); $$(".card.lit").forEach((c) => c.classList.remove("lit")); } else scheduleStar();
    await frame();
  }
  function setMay(v) { S.may = v; put("h1-may", v); applyFlags(); renderDock(); }
  async function setLang(v) {
    S.lang = v; put("h1-lang", v);
    const u = new URL(location.href); u.searchParams.set("lang", v); history.replaceState(null, "", u);
    const go = () => { applyFlags(); renderAll(); };
    if (document.startViewTransition && S.fx === "on") { html.dataset.vt = "fade"; await document.startViewTransition(go).finished.catch(() => {}); delete html.dataset.vt; }
    else go();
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
    const a = el.animate([{ transform: "scale(.6)", opacity: 0.9 }, { transform: "scale(1.6)", opacity: 0 }], { duration: 700, easing: "cubic-bezier(.2,.8,.2,1)", pseudoElement: "::after" });
    return a.finished.catch(() => {});
  }
  // Rolling digits (direction-aware): on a rise the new digit comes up from below, on a fall it drops from above.
  // Transform only; tabular numerals keep every digit the same width, so nothing beside the figure moves.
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
  // One-second wash behind a figure in the up / down colour (opacity of a pseudo-element only).
  function wash(el, dir) {
    if (!el || !motionOK()) return Promise.resolve();
    el.dataset.wash = dir > 0 ? "up" : "down";
    return el.animate([{ opacity: 0 }, { opacity: 1, offset: 0.18 }, { opacity: 1, offset: 0.6 }, { opacity: 0 }], { duration: 1000, easing: "ease-out", pseudoElement: "::before" }).finished.catch(() => {});
  }
  async function tick() {
    if (S.state !== "ok" && S.state !== "stale") applyState("ok", true);
    S.usdSell += 30; S.usdChange += 30;
    // the update time moves with the number (H1-N6)
    const d = ict(nowMs()); S.updated = `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}`;
    if (S.state === "ok") $("#upd").textContent = tt(T().prices.updated, { t: S.updated });
    const el = $("#usd-sell"), chg = $("#usd-chg [data-chg]");
    const p1 = roll(el, fmt(S.usdSell));
    const p2 = chg ? roll(chg, "+" + fmt(Math.abs(S.usdChange))) : null;
    $("#pr-live").textContent = `USD ${T().prices.sell} ${fmt(S.usdSell)}`;
    await Promise.all([p1, p2, wash(el.closest(".kpi__big"), 1), pulse($("#live i"))]);
  }
  // Incident retry (svc=mixed): check again (the sample stays down), say when, pulse the mark once.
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
  async function press(el) {
    el = el || $('[data-demo="press"]');
    el.classList.add("is-pressed"); await wait(140); el.classList.remove("is-pressed"); await wait(360);
  }

  /* ---------- entrance (first visit, < 600 ms: sky, Today card, apps) ---------- */
  async function entrance() {
    html.classList.remove("pre-entrance");
    if (S.fx === "off") return;
    const fade = S.reduced;
    const sky = $(".sky"), card = $("#today"), apps = $$(".app");
    const A = [];
    A.push(sky.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 260, easing: "ease-out", fill: "backwards" }));
    A.push(card.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(18px) scale(.985)" }, { opacity: 1, transform: "none" }], { duration: 320, delay: 90, easing: "cubic-bezier(.2,.9,.25,1.05)", fill: "backwards" }));
    // third beat: tiles staggered by row (then lightly by column), so the phone grid arrives row by row
    const tops = [...new Set(apps.map((a) => a.offsetTop))].sort((x, y) => x - y);
    apps.forEach((a, i) => {
      const row = tops.indexOf(a.offsetTop), col = apps.filter((b, j) => j < i && b.offsetTop === a.offsetTop).length;
      A.push(a.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "none" }], { duration: 190, delay: 170 + row * 60 + col * (tops.length > 1 ? 14 : 20), easing: "cubic-bezier(.2,.8,.2,1)", fill: "backwards" }));
    });
    // bé Mây arrives once, onto the Today card's edge; its hint follows from the cloud
    const may = $(".may__btn"), hint = $("#mayhint:not([hidden])");
    if (may) A.push(may.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translate(18px, -10px) scale(.85)" }, { opacity: 1, transform: "none" }], { duration: 260, delay: 230, easing: "cubic-bezier(.34,1.56,.64,1)", fill: "backwards" }));
    if (hint) A.push(hint.animate(fade ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateX(8px) scale(.96)" }, { opacity: 1, transform: "none" }], { duration: 200, delay: 340, easing: "cubic-bezier(.2,.8,.2,1)", fill: "backwards" }));
    await Promise.all(A.map((a) => a.finished.catch(() => {})));
  }

  /* ---------- idle mode ---------- */
  let idleT;
  const IDLE_MS = 90000;
  function setIdle(on) {
    if (S.idle === on) return;
    S.idle = on; html.classList.toggle("is-idle", on);
    if (on) { stopStars(); document.getAnimations().forEach((a) => { if (a.effect && a.effect.target && !a.effect.target.closest(".idle-veil")) a.finish && a.finish(); }); }
    else scheduleStar();
  }
  function poke() { if (S.idle && !forcedIdle) setIdle(false); clearTimeout(idleT); idleT = setTimeout(() => setIdle(true), IDLE_MS); }
  let forcedIdle = false;

  /* ---------- shooting star: night only, effects on, ≤ 1 per ~20 s, stops in idle ---------- */
  let starT;
  function stopStars() { clearTimeout(starT); starT = null; }
  function scheduleStar(first) {
    stopStars();
    if (S.fx !== "on" || S.idle || S.reduced || PAGE !== "home") return;
    starT = setTimeout(shootStar, first ? 7000 : 20000 + Math.random() * 12000);
  }
  function shootStar() {
    starT = null;
    if (slot !== "night" || document.hidden || !motionOK() || scrollY > 300) return scheduleStar();
    const g = arcGeom(), el = $(".shoot");
    // pick a lane that never crosses the glass card (no blur over moving content)
    let x, y;
    if (!g.phone && g.W - g.card.r > 260) { x = g.card.r + 40 + Math.random() * (g.W - g.card.r - 300); y = 96 + Math.random() * 50; }
    else { x = 20 + Math.random() * (g.W * 0.4); y = 70 + Math.random() * Math.max(10, g.card.t - 170); }
    const a = el.animate([
      { opacity: 0, transform: `translate(${x}px, ${y}px) rotate(24deg) scaleX(.3)` },
      { opacity: 1, offset: 0.25 },
      { opacity: 0, transform: `translate(${x + 190}px, ${y + 85}px) rotate(24deg) scaleX(1)` },
    ], { duration: 900, easing: "cubic-bezier(.3,.1,.6,1)" });
    a.finished.catch(() => {}).then(() => scheduleStar());
  }

  /* ---------- jump bar current section: the last target whose top has passed 40 % of the viewport, in document order ---------- */
  let spyRaf = 0;
  function spy() {
    spyRaf = 0;
    const ids = ["top", "apps", "overview", "markets", "ai", "news"], line = innerHeight * 0.4, as = { overview: "top" };
    let cur = "top";
    if (scrollY > 8) ids.forEach((id) => { const el = document.getElementById(id); if (el && el.getBoundingClientRect().top <= line) cur = as[id] || id; });
    if (scrollY > 8 && innerHeight + scrollY >= document.documentElement.scrollHeight - 4) cur = "news";
    $$("#jump a").forEach((a) => a.setAttribute("aria-current", a.dataset.jump === cur ? "true" : "false"));
  }
  function observeJump() { spy(); }

  /* ---------- events ---------- */
  function bind() {
    document.addEventListener("click", (e) => {
      const ab = e.target.closest("[data-about]"); if (ab) { e.preventDefault(); openAbout(ab); return; }
      const pi = e.target.closest("[data-pal]"); if (pi) { const it = palItems[+pi.dataset.pal]; palette(false).then(() => it.run()); return; }
      const gt = e.target.closest(".group__toggle");
      if (gt) {
        const open = gt.getAttribute("aria-expanded") !== "true", id = gt.getAttribute("aria-controls").replace(/-body$/, "");
        setGroup(gt, open, true);
        put("h1-groups", JSON.stringify(collapsed().filter((x) => x !== id).concat(open ? [] : [id])));
        return;
      }
      const el = e.target.closest("[data-act]");
      if (!el) return;
      const a = el.dataset.act, inSheet = !!el.closest("#sheet");
      const viaSheet = (fn) => (inSheet ? sheet(false).then(fn) : fn());
      if (a === "palette") viaSheet(() => palette(true));
      else if (a === "lang") setLang(S.lang === "vi" ? "en" : "vi");
      else if (a === "svc") { /* native anchor jump */ }
      else if (a === "theme") { setTheme(el.dataset.v); const m = $("#thememenu"); if (m.matches(":popover-open")) m.hidePopover(); }
      else if (a === "theme-menu") openPop("thememenu", el);
      else if (a === "fx") setFx(S.fx === "on" ? "off" : "on");
      else if (a === "may") setMay(S.may === "on" ? "off" : "on");
      else if (a === "refresh") viaSheet(() => refresh());
      else if (a === "top") viaSheet(() => { scrollTo({ top: 0, behavior: S.reduced || S.fx === "off" ? "auto" : "smooth" }); $(".brand").focus({ preventScroll: true }); });
      else if (a === "donate") viaSheet(() => openPop("donate", inSheet ? $(".chip--ctl") : el));
      else if (a === "dock-collapse") { S.dock = S.dock === "collapsed" ? "open" : "collapsed"; put("h1-dock", S.dock); renderDock(); }
      else if (a === "sheet") sheet(true);
      else if (a === "sheet-close") sheet(false);
      else if (a === "pop-x") { const o = el.closest(".pop"); if (o) o.hidePopover(); }
      else if (a === "recheck") recheck(el);
      else if (a === "retry") refresh();
      else if (a === "month") {
        const d = +el.dataset.d, next = d ? S.month + d : 0;
        if (next < -1 || next > 1) toast(LL().mockMonth); else { S.month = next; renderMonth(); }
      }
      else if (a === "may-x") { $("#mayhint").hidden = true; put("h1-may-hint", "seen"); $(".may__btn").focus(); }
      else if (a === "may-hi") { const h = $("#mayhint"); h.hidden = !h.hidden; if (!h.hidden && motionOK() && !S.reduced) $(".may__btn").animate([{ transform: "translateY(0)" }, { transform: "translateY(-6px)" }, { transform: "translateY(0)" }], { duration: 520, easing: "cubic-bezier(.34,1.56,.64,1)" }); }
    });
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); palette(!$("#palette").open); return; }
      if ($("#palette").open && e.target.id === "pal-q") {
        if (e.key === "ArrowDown") { e.preventDefault(); palMove(1); }
        else if (e.key === "ArrowUp") { e.preventDefault(); palMove(-1); }
        else if (e.key === "Tab") { e.preventDefault(); palMove(e.shiftKey ? -1 : 1); } // S3: focus stays in the input
        else if (e.key === "Enter" && !e.isComposing && palItems[palSel]) { e.preventDefault(); const it = palItems[palSel]; palette(false).then(() => it.run()); }
      }
    });
    document.addEventListener("input", (e) => { if (e.target.id === "pal-q") palRefresh(); });
    $("#palette").addEventListener("close", () => html.classList.remove("pal-open"));
    // the sheet: a tap on the backdrop closes it; Escape closes it (animated); focus returns to the opener
    $("#sheet").addEventListener("click", (e) => {
      const d = e.currentTarget, r = d.getBoundingClientRect();
      if (e.target === d && (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom)) sheet(false);
    });
    $("#sheet").addEventListener("cancel", (e) => { e.preventDefault(); sheet(false); });
    $("#sheet").addEventListener("close", () => { if (sheetReturn && sheetReturn.isConnected && !$("#palette").open && !$(".pop:popover-open")) sheetReturn.focus({ preventScroll: true }); });
    $("#palette").addEventListener("click", (e) => { if (e.target === e.currentTarget) palette(false); });
    // hover light that follows the pointer (fine pointers, effects on)
    const fine = mq("(hover: hover) and (pointer: fine)");
    let lit = null;
    document.addEventListener("pointermove", (e) => {
      if (!fine.matches || S.fx !== "on") return;
      const card = e.target.closest && e.target.closest(".card");
      if (lit && lit !== card) lit.classList.remove("lit");
      lit = card; if (!card) return;
      const r = card.getBoundingClientRect();
      card.style.setProperty("--mx", (e.clientX - r.left) + "px"); card.style.setProperty("--my", (e.clientY - r.top) + "px");
      card.classList.add("lit");
    }, { passive: true });
    ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"].forEach((ev) => addEventListener(ev, poke, { passive: true, capture: true }));
    addEventListener("scroll", () => { if (!spyRaf) spyRaf = requestAnimationFrame(spy); }, { passive: true });
    // keep an open popover attached to its button while the page scrolls
    addEventListener("scroll", () => { const o = $(".pop:popover-open"); if (!o) return; const own = o.id === "about" ? aboutOwner : $(`[aria-controls="${o.id}"]`); if (own) placePop(o, own); }, { passive: true });
    let rz; addEventListener("resize", () => { clearTimeout(rz); rz = setTimeout(drawSky, 150); });
    document.addEventListener("visibilitychange", () => { if (document.hidden) stopStars(); else scheduleStar(); });
    mq("(prefers-reduced-motion: reduce)").addEventListener("change", (e) => { if (P.get("reduced") !== "1") { S.reduced = e.matches; applyFlags(); } });
    bindPopovers();
  }
  /* ---------- 404 ---------- */
  // 404: bé Mây lost among the clouds, the way home, the language switch and the six most-used apps as exits.
  function render404() {
    const t = T(), L2 = LL(), other = S.lang === "vi" ? "en" : "vi";
    document.title = `404 · ${t.brand}`;
    const exits = ["pass", "files", "photos", "music", "films", "plans"].map((id) => {
      const s = C.services.find((x) => x.id === id);
      return `<li><a class="tile press" href="${s.url}" rel="noopener"><img src="${Q.iconBase}${s.icon}" alt="" width="26" height="26"><span>${tileName(id)}</span></a></li>`;
    }).join("");
    $("#nf").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="nf__may" aria-hidden="true">${mayCloud("lost")}<svg class="nf__q" viewBox="0 0 24 24">${IC.help}</svg></div>
      <p class="nf__code">404</p><h1>${t.notFound.title}</h1><p class="nf__body">${t.notFound.body}</p>
      <p class="nf__req"><span>${L2.noPage}</span> <code>${esc(location.pathname)}</code></p>
      <div class="nf__acts"><a class="btn press" href="./?lang=${S.lang}">${ic("home")}${L2.home}</a><a class="btn btn--ghost press" href="?lang=${other}" lang="${other}">${ic("globe")}${t.controls.lang}</a></div>
      <p class="nf__lost">${L2.lost}</p><ul class="nf__apps">${exits}</ul>`;
    html.lang = S.lang;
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
  };

  /* ---------- start ---------- */
  applyFlags();
  if (PAGE === "404") {
    drawSky(); render404(); html.classList.remove("pre-entrance");
    if (S.entrance && S.fx === "on") $("#nf").animate([{ opacity: 0, transform: S.reduced ? "none" : "translateY(14px)" }, { opacity: 1, transform: "none" }], { duration: 320, easing: "cubic-bezier(.2,.9,.25,1)" });
    return;
  }
  renderAll();
  drawSky(); applyFlags();
  bind();
  setInterval(tickClock, 1000);
  setInterval(drawSky, 5 * 60000); // sun and moon move a little every five minutes
  poke();
  if (S.entrance) entrance(); else html.classList.remove("pre-entrance");
  scheduleStar(true);
})();
