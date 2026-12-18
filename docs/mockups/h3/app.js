/* H3 "Trạm điều khiển" (Control room) mockup: a family home's mission control. Plain ES, no framework, no build.
   Content comes from ../shared/data.js (window.QD); strings that data.js does not have yet live in X below
   (proposed additions to shared/data.js). */
(() => {
  "use strict";
  const QD = window.QD, C = QD.common, root = document.documentElement;
  const P = new URLSearchParams(location.search);
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const store = {
    get: (k) => { try { return localStorage.getItem("qd-h3-" + k); } catch (e) { return null; } },
    set: (k, v) => { try { localStorage.setItem("qd-h3-" + k, v); } catch (e) { /* storage blocked */ } },
  };
  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const t = QD.t;

  /* ---------- strings missing from shared/data.js (vi reference, en per 08-GLOSSARY) ---------- */
  const X = {
    vi: {
      calendar: "Lịch", lunar: "Âm lịch", goodFor: "Hợp", avoid: "Kỵ", upcoming: "Sắp tới",
      lunarYear: "Năm âm lịch đã qua {p}%", weather: "Thời tiết", moonLit: "sáng {p}%", next: "Tiếp theo",
      hourly: "Khả năng mưa theo giờ", windy: "Bản đồ mưa Windy (ECMWF)", windyNote: "Khung giữ chỗ: bản thật nhúng bản đồ Windy tại đây.",
      next6: "6 giờ tới", rise: "Mọc", set: "Lặn",
      board: "Bảng trạng thái", checks30: "30 lần kiểm tra gần nhất", latency: "Độ trễ", service: "Dịch vụ",
      unknown: "Chưa rõ",
      fam: { up: "Nhanh", slow: "Hơi chậm", down: "Đang ngừng", unknown: "Chưa rõ" },
      legend: { up: "dưới 400 ms", slow: "từ 400 ms", down: "không phản hồi", unknown: "quá 3 phút chưa có kết quả" },
      allGood: "Cả nhà đều ổn", allGoodSub: "{up}/{all} dịch vụ đang chạy · kiểm tra lúc {t}",
      needLook: "{n} dịch vụ cần để ý",
      downSince: "{x} ngừng phản hồi từ {t}", downFor: "{n} phút · {k} lần kiểm tra lỗi liên tiếp",
      slowNow: "{x} hơi chậm · {ms} ms", unknownNow: "{x} chưa rõ · {n} phút chưa có kết quả",
      checking: "Đang kiểm tra…", stillDown: "Kiểm tra lại lúc {t}: vẫn chưa phản hồi",
      checked: "Kiểm tra mỗi 60 giây · lần cuối {t}", memNote: "chỉ giữ trong bộ nhớ, không lưu lịch sử",
      lastAt: "Kiểm tra lúc {t}", lastOk: "Lần cuối có kết quả: {t}", showAll: "Xem từng dịch vụ",
      sample: "Số liệu mẫu", change: "Thay đổi", monthTitle: "Tháng {m}, {y}", dayDetails: "Chi tiết hôm nay",
      truc: "Trực", directions: "Hướng tốt", element: "Ngũ hành", tomorrow: "Ngày mai", holiday: "Ngày lễ", opensNew: "mở thẻ mới",
      groupNav: "Chuyển nhanh tới nhóm", dock: "Điều khiển nhanh", donateBody: "Quét mã QR bằng ứng dụng ngân hàng. Cảm ơn bạn!",
      qrAlt: "Mã QR ủng hộ QHome", imgFail: "Ảnh chưa tải được (ngoại tuyến?)", home: "Về trang chủ",
      noMatch: "Không tìm thấy", keySel: "chọn", keyOpen: "mở", keyClose: "đóng", release: "Ghi chú phát hành", closeHint: "Đóng lời nhắc",
      e404: "Mã 404 · không có trang này", searchOpen: "Mở tìm kiếm", refreshed: "Đã làm mới dữ liệu lúc {t}", more: "Thêm",
      close: "Đóng", short: { refresh: "Làm mới", top: "Lên đầu" }, reconnect: "Thử kết nối lại",
      stillOffline: "Kiểm tra lúc {t}: vẫn chưa có mạng", checkingNet: "Đang kiểm tra kết nối…",
      about: {
        today: "Giờ, ngày dương và âm lịch, can chi, ngày hoàng đạo hay hắc đạo và đếm ngược tới Tết. Dữ liệu lịch từ QMystic.",
        weather: "Thời tiết TP.HCM lúc này: nhiệt độ, cảm giác, độ ẩm, gió, chất lượng không khí, đường đi của mặt trời và pha trăng.",
        calendar: "Lịch tháng có ngày âm dưới mỗi ngày dương. Chấm vàng là ngày hoàng đạo. Chi tiết của hôm nay ở cuối thẻ.",
        rain: "Khả năng mưa trong 6 giờ tới, 3 ngày tới và theo giờ; bản đồ mưa Windy (ECMWF) mở trong thẻ mới.",
        ai: "Lối tắt tới các trợ lý AI, mở trong thẻ mới.",
        board: "Trạm kiểm tra từng ứng dụng mỗi 60 giây. Mỗi vạch là một lần kiểm tra, cao theo độ trễ; trạm chỉ giữ 30 lần gần nhất trong bộ nhớ, không lưu lịch sử. Số liệu mẫu.",
        ticker: "Giá thế giới từ TradingView: vàng, dầu thô, chỉ số USD, Bitcoin. Bản mẫu hiện số minh hoạ.",
        prices: "Giá mua, bán và mức thay đổi của USD (Vietcombank), vàng miếng SJC (PNJ) và xăng E10 RON 95-V (Petrolimex Vùng 1). Quá 30 phút chưa cập nhật thì thẻ hiện nhãn “Cũ”.",
        brokers: "Mở bảng giá và đặt lệnh tại các công ty chứng khoán.",
        dudinh: "Video mới nhất của kênh Đu đỉnh trên YouTube; chấm sáng lên một lần khi có video mới.",
        newsD: "Tiêu đề mới từ VnExpress, cập nhật mỗi 30 phút.", newsW: "Tiêu đề thế giới từ Google News, cập nhật mỗi 30 phút.",
      },
      apps: {
        pass: "Két mật khẩu của gia đình: lưu, chia sẻ, tự điền.", files: "Tệp của gia đình: tải lên, chia sẻ liên kết, truy cập SFTP.",
        photos: "Album ảnh và video gia đình, sao lưu từ điện thoại.", music: "Thư viện nhạc riêng, nghe trên web và điện thoại.",
        films: "Phim và chương trình tại nhà, xem trên mọi thiết bị.", plans: "Sự kiện, việc cần làm và lịch của gia đình.",
        astro: "Lá số, chọn ngày, gieo quẻ, phong thủy, văn khấn, từ điển.", stocks: "Báo cáo thị trường chứng khoán mỗi ngày.",
        law: "Tra cứu văn bản luật Việt Nam.",
      },
    },
    en: {
      calendar: "Calendar", lunar: "Lunar", goodFor: "Good for", avoid: "Avoid", upcoming: "Coming up",
      lunarYear: "{p}% of the lunar year gone", weather: "Weather", moonLit: "{p}% lit", next: "Next",
      hourly: "Chance of rain by hour", windy: "Windy rain map (ECMWF)", windyNote: "Placeholder: the product embeds the Windy map here.",
      next6: "Next 6 hours", rise: "Rise", set: "Set",
      board: "Status board", checks30: "Last 30 checks", latency: "Latency", service: "Service",
      unknown: "Unknown",
      fam: { up: "Fast", slow: "A bit slow", down: "Down", unknown: "Unknown" },
      legend: { up: "under 400 ms", slow: "400 ms or more", down: "no answer", unknown: "no result for 3 min" },
      allGood: "All good at home", allGoodSub: "{up}/{all} services up · checked at {t}",
      needLook: "{n} services need a look",
      downSince: "{x} not answering since {t}", downFor: "{n} min · {k} failed checks in a row",
      slowNow: "{x} a bit slow · {ms} ms", unknownNow: "{x} unknown · no result for {n} min",
      checking: "Checking…", stillDown: "Checked again at {t}: still not answering",
      checked: "Checked every 60 s · last at {t}", memNote: "kept in memory only, no history stored",
      lastAt: "Checked at {t}", lastOk: "Last result: {t}", showAll: "Show each service",
      sample: "Sample data", change: "Change", monthTitle: "{M} {y}", dayDetails: "Today in detail",
      truc: "Day officer", directions: "Good directions", element: "Element", tomorrow: "Tomorrow", holiday: "Holiday", opensNew: "opens in a new tab",
      groupNav: "Jump to a group", dock: "Quick controls", donateBody: "Scan the QR code with a banking app. Thank you!",
      qrAlt: "QHome donation QR code", imgFail: "Image not loaded (offline?)", home: "Back home",
      noMatch: "No matches", keySel: "select", keyOpen: "open", keyClose: "close", release: "Release notes", closeHint: "Close the hint",
      e404: "Code 404 · no such page", searchOpen: "Open search", refreshed: "Data refreshed at {t}", more: "More",
      close: "Close", short: { refresh: "Refresh", top: "Back to top" }, reconnect: "Try to reconnect",
      stillOffline: "Checked at {t}: still offline", checkingNet: "Checking the connection…",
      about: {
        today: "Time, solar and lunar dates, can chi, auspicious or inauspicious day and the countdown to Tết. Calendar data from QMystic.",
        weather: "Ho Chi Minh City now: temperature, feels-like, humidity, wind, air quality, the sun's path and the moon phase.",
        calendar: "Month view with the lunar date under each solar date. A gold dot marks an auspicious day. Today's details are at the bottom.",
        rain: "Chance of rain for the next 6 hours, the next 3 days and by hour; the Windy rain map (ECMWF) opens in a new tab.",
        ai: "Shortcuts to AI assistants, opening in a new tab.",
        board: "The station checks every app each 60 seconds. Each bar is one check, as tall as its latency; only the last 30 are kept in memory, no history is stored. Sample data.",
        ticker: "World prices from TradingView: gold, crude oil, USD index, Bitcoin. The mockup shows sample values.",
        prices: "Buy, sell and change for USD (Vietcombank), SJC gold bars (PNJ) and E10 RON 95-V petrol (Petrolimex Region 1). Figures not updated for 30 minutes are marked “Stale”.",
        brokers: "Open the price board and place orders at the brokers.",
        dudinh: "Latest video of the Đu đỉnh YouTube channel; the dot lights up once when a new video appears.",
        newsD: "Fresh headlines from VnExpress, updated every 30 minutes.", newsW: "World headlines from Google News, updated every 30 minutes.",
      },
      apps: {
        pass: "The family password vault: store, share, autofill.", files: "Family files: upload, share links, SFTP access.",
        photos: "Family photo and video albums, backed up from phones.", music: "Our own music library, on the web and on phones.",
        films: "Films and shows at home, on every device.", plans: "Family events, to-dos and calendar.",
        astro: "Charts, choosing days, divination, feng shui, prayers, dictionary.", stocks: "A daily stock market report.",
        law: "Search Vietnamese legal documents.",
      },
    },
  };

  /* ---------- state ---------- */
  const S = {
    lang: root.lang === "en" ? "en" : "vi",
    state: "ok", idle: false, calMonth: 12, calYear: 2026, may: root.dataset.may !== "off",
    usd: { ...C.prices.usd }, updated: C.prices.updated, palIdx: 0, palItems: [],
  };
  const L = () => QD[S.lang], XL = () => X[S.lang];
  const fmt = (n, d) => QD.fmt(S.lang, n, d);
  const pad = (n) => String(n).padStart(2, "0");

  /* time: the mockup clock starts at ?now= (or QD.common.now) and runs in real seconds, shown in ICT */
  let BASE = new Date(P.get("now") || C.now);
  if (isNaN(BASE)) BASE = new Date(C.now);
  const T0 = performance.now();
  const ict = (d) => { const x = new Date(d.getTime() + 7 * 3600e3); return { h: x.getUTCHours(), m: x.getUTCMinutes(), s: x.getUTCSeconds() }; };
  const clockNow = () => ict(new Date(BASE.getTime() + (performance.now() - T0)));
  const mins = (s) => { const [h, m] = s.split(":"); return +h * 60 + +m; };
  const hm = (m) => { m = ((m % 1440) + 1440) % 1440; return `${pad(Math.floor(m / 60))}:${pad(m % 60)}`; };
  const start = ict(BASE), MIN = start.h * 60 + start.m;
  const RISE = mins(C.sun.rise), SET = mins(C.sun.set);
  const SKY = (() => {
    const s = P.get("sky");
    if (/^(dawn|day|golden|dusk|night|rain)$/.test(s || "")) return s;
    if (MIN >= 300 && MIN < 390) return "dawn";
    if (MIN >= 390 && MIN < 990) return "day";
    if (MIN >= 990 && MIN < SET) return "golden";
    if (MIN >= SET && MIN < 1110) return "dusk";
    return "night";
  })();
  const greetKey = (() => {
    const h = start.h;
    if (h >= 4 && h < 6) return "dawn"; if (h < 11 && h >= 6) return "morning"; if (h >= 11 && h < 13) return "noon";
    if (h >= 13 && h < 18) return "afternoon"; if (h >= 18 && h < 22) return "evening"; return "night";
  })();

  /* deterministic sample series (mulberry32 seeded by id) */
  const seed = (s) => { let h = 2166136261; for (const c of s) h = Math.imul(h ^ c.charCodeAt(0), 16777619); return h >>> 0; };
  const rng = (s) => { let a = seed(s); return () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let x = Math.imul(a ^ (a >>> 15), 1 | a); x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x; return ((x ^ (x >>> 14)) >>> 0) / 4294967296; }; };

  /* services: status from the last check, plus the last 30 checks (one a minute) that the server keeps in memory.
     No history beyond that: the look needs nothing 02-CONTRACT does not already pay for.
     ?svc=mixed: Ảnh slow (820 ms), Phim down, Nhạc unknown (last result too old). */
  const MODE = P.get("svc") === "mixed" ? "mixed" : "up";
  const MIX = { photos: { st: "slow", ms: 820, n: 6 }, films: { st: "down", n: 14 }, music: { st: "unknown", n: 9 } };
  const SVC = C.services.map((s) => {
    const r = rng(s.id), mx = MODE === "mixed" ? MIX[s.id] : null, st = mx ? mx.st : "up", checks = [];
    for (let i = 0; i < 30; i++) {
      if (mx && i >= 30 - mx.n) checks.push(st === "slow" ? { st, ms: Math.round(mx.ms * (0.9 + r() * 0.16)) } : { st, ms: null });
      else checks.push({ st: "up", ms: Math.round(s.ms * (0.7 + r() * 0.6)) });
    }
    const ms = st === "up" ? s.ms : st === "slow" ? mx.ms : null;
    if (ms) checks[29].ms = ms;
    return { ...s, st, ms, checks, n: mx ? mx.n : 0, since: mx ? hm(MIN - mx.n) : "", last: hm(MIN - (st === "unknown" ? mx.n : 0)) };
  });
  const RANK = { up: 0, slow: 1, unknown: 2, down: 3 };
  const worst = () => SVC.reduce((w, s) => (RANK[s.st] > RANK[w] ? s.st : w), "up");
  const running = () => SVC.filter((s) => s.st === "up" || s.st === "slow").length;
  const stWord = (st) => (st === "unknown" ? XL().unknown : L().services[st]);

  /* ---------- icons (inline sprite, drawn for this mockup) ---------- */
  const ICONS = {
    info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5.5"/><circle cx="12" cy="7.6" r=".6" fill="currentColor"/>',
    search: '<circle cx="11" cy="11" r="6.5"/><path d="M16 16l4.5 4.5"/>',
    sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4"/>',
    moon: '<path d="M19.5 14.6A7.8 7.8 0 1 1 9.4 4.5a6.3 6.3 0 0 0 10.1 10.1z"/>',
    auto: '<circle cx="12" cy="12" r="8"/><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor"/>',
    fx: '<path d="M11 3.5l1.7 4.8 4.8 1.7-4.8 1.7L11 16.5l-1.7-4.8L4.5 10l4.8-1.7z"/><path d="M18 14.5l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8z"/>',
    cloud: '<path d="M7 18.5h10.2a3.8 3.8 0 0 0 .4-7.6 5.8 5.8 0 0 0-11.1-1.3A4.5 4.5 0 0 0 7 18.5z"/>',
    refresh: '<path d="M19.5 11A7.5 7.5 0 0 0 6 6.8M4.5 3.5v3.8h3.8M4.5 13A7.5 7.5 0 0 0 18 17.2M19.5 20.5v-3.8h-3.8"/>',
    up: '<path d="M12 19V5.5M6.5 11l5.5-5.5 5.5 5.5"/>', down: '<path d="M12 5v13.5M6.5 13l5.5 5.5 5.5-5.5"/>',
    beer: '<path d="M5.5 8.5h9v10a2 2 0 0 1-2 2h-5a2 2 0 0 1-2-2z"/><path d="M14.5 11h2.2a2 2 0 0 1 2 2v2.4a2 2 0 0 1-2 2h-2.2"/><path d="M5.5 8.5a2.6 2.6 0 0 1 2.9-3.4 3 3 0 0 1 5.2-.4 2.3 2.3 0 0 1 .9 3.8"/><path d="M8.5 12v5M11.5 12v5"/>',
    chev: '<path d="M6.5 9.5l5.5 5.5 5.5-5.5"/>', left: '<path d="M14.5 6.5L9 12l5.5 5.5"/>', right: '<path d="M9.5 6.5L15 12l-5.5 5.5"/>',
    ext: '<path d="M8.5 15.5l7-7M10 8.5h5.5V14"/>', close: '<path d="M7 7l10 10M17 7L7 17"/>',
    globe: '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.6 2.6 3.6 5.4 3.6 8.5s-1 5.9-3.6 8.5c-2.6-2.6-3.6-5.4-3.6-8.5s1-5.9 3.6-8.5z"/>',
    offline: '<path d="M3 8.5a14 14 0 0 1 4-2.4M10.5 5.1A14 14 0 0 1 21 8.5M6 12a9.5 9.5 0 0 1 3.4-2M14.6 10a9.5 9.5 0 0 1 3.4 2M9 15.4a5 5 0 0 1 6 0"/><circle cx="12" cy="19" r=".8" fill="currentColor"/><path d="M4 4l16 16"/>',
    home: '<path d="M4 11l8-6.5 8 6.5M6.5 9.5V19h11V9.5"/>', grid: '<rect x="4" y="4" width="6.5" height="6.5" rx="1.6"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.6"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.6"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.6"/>',
    chart: '<path d="M4 19.5h16M6.5 16l4-5 3 3 4.5-6.5"/>', news: '<rect x="4" y="5" width="16" height="14" rx="2"/><path d="M7.5 9h9M7.5 12.5h9M7.5 16h5"/>',
    spark: '<path d="M12 4.5v3M12 16.5v3M4.5 12h3M16.5 12h3M7 7l1.8 1.8M15.2 15.2L17 17M7 17l1.8-1.8M15.2 8.8L17 7"/>',
    dots: '<circle cx="6" cy="12" r="1.4" fill="currentColor"/><circle cx="12" cy="12" r="1.4" fill="currentColor"/><circle cx="18" cy="12" r="1.4" fill="currentColor"/>',
    umbrella: '<path d="M3.5 12a8.5 8.5 0 0 1 17 0zM12 12v6.2a1.8 1.8 0 0 1-3.6 0M12 3.5V2.5"/>',
    cal: '<rect x="4" y="5.5" width="16" height="14.5" rx="2.4"/><path d="M4 10h16M8.5 3.5v4M15.5 3.5v4"/>',
    heart: '<path d="M12 19.5s-7-4.3-7-9.4A3.9 3.9 0 0 1 12 8a3.9 3.9 0 0 1 7 2.1c0 5.1-7 9.4-7 9.4z"/>',
  };
  const ic = (n, cls = "") => `<svg class="i ${cls}" aria-hidden="true" focusable="false"><use href="#i-${n}"/></svg>`;
  const sprite = () => `<svg width="0" height="0" style="position:absolute" aria-hidden="true">${Object.entries(ICONS).map(([k, v]) => `<symbol id="i-${k}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">${v}</symbol>`).join("")}</svg>`;
  /* status glyphs: shape and colour (circle up, triangle slow, square down, ring unknown) */
  const glyph = (st) => `<svg class="glyph g-${st}" viewBox="0 0 10 10" aria-hidden="true">${st === "up" ? '<circle cx="5" cy="5" r="4"/>'
    : st === "slow" ? '<path d="M5 1l4.2 7.6H.8z"/>' : st === "down" ? '<rect x="1.2" y="1.2" width="7.6" height="7.6" rx="1.6"/>'
    : '<circle cx="5" cy="5" r="3.2" fill="none" stroke="currentColor" stroke-width="1.6"/>'}</svg>`;
  /* price direction: a drawn triangle (the font has no arrow glyphs) */
  const tri = (dir) => `<svg class="tri" viewBox="0 0 10 10" aria-hidden="true"><path d="${dir === "up" ? "M5 1.6l4 6.8H1z" : "M5 8.4l4-6.8H1z"}"/></svg>`;
  const iconSrc = (f) => QD.iconBase + f;
  const MONO = { "openai.svg": 1, "grok.svg": 1 };

  /* ---------- small builders ---------- */
  let popN = 0;
  const about = (title, body, extra = "") => {
    const id = "ab-" + (++popN);
    return `<button class="about" type="button" popovertarget="${id}" style="anchor-name:--${id}" aria-label="${esc(t(L().controls.about, { x: title }))}">${ic("info")}</button>
      <div id="${id}" class="pop" popover style="position-anchor:--${id}"><p class="pop-t">${esc(title)}</p><p>${esc(body)}</p>${extra}
        <button class="pop-x" type="button" popovertarget="${id}" popovertargetaction="hide" aria-label="${esc(XL().close)}">${ic("close")}</button></div>`;
  };
  const stripTags = (s) => String(s).replace(/<[^>]+>/g, "");
  const panel = (id, cls, title, aboutText, body, meta = "", attrs = "") => `
    <article class="panel ${cls} boot" id="${id}" aria-labelledby="${id}-t" ${attrs}>
      <span class="hl" aria-hidden="true"><i></i></span>
      <header class="ph"><h3 id="${id}-t">${title}</h3><span class="pmeta">${meta}</span>${about(stripTags(title), aboutText)}</header>
      ${body}
    </article>`;
  const ext = (href, inner, cls = "") => `<a class="${cls}" href="${esc(href)}" target="_blank" rel="noopener">${inner}</a>`;
  const splitTpl = (tpl, key) => { const i = tpl.indexOf("{" + key + "}"); return [tpl.slice(0, i).trim(), tpl.slice(i + key.length + 2)]; };
  const group = (key, n, body, label = L().groups[key]) => {
    const open = store.get("grp-" + key) !== "closed";
    return `<section class="group" id="g-${key}" aria-labelledby="gh-${key}">
      <h2 class="gh boot" id="gh-${key}"><button type="button" aria-expanded="${open}" aria-controls="gb-${key}" data-act="group" data-key="${key}">
        <span class="gi" aria-hidden="true">${pad(n)}</span><span class="gt">${esc(label)}</span><span class="gl" aria-hidden="true"></span>${ic("chev", "gc")}</button></h2>
      <div class="gb" id="gb-${key}" ${open ? "" : "hidden"}>${body}</div></section>`;
  };

  /* number with rolling digits: each digit is a 0–9 strip moved with transform */
  const rollHTML = (str) => [...str].map((ch) => /\d/.test(ch)
    ? `<span class="rd" aria-hidden="true"><span class="rs" style="transform:translateY(-${+ch * 10}%)">${"0123456789".split("").map((d) => `<span>${d}</span>`).join("")}</span></span>`
    : `<span class="rc" aria-hidden="true">${esc(ch)}</span>`).join("");
  const roll = (str, attrs = "") => `<span class="roll" ${attrs} data-v="${esc(str)}"><span class="sr">${esc(str)}</span>${rollHTML(str)}</span>`;

  /* ---------- header ---------- */
  const JUMPS = () => { const l = L(); return [["apps", "grid", l.groups.apps], ["overview", "home", l.groups.overview], ["ai", "spark", l.groups.ai], ["markets", "chart", l.groups.markets], ["news", "news", l.jumpNews]]; };
  function chipHTML() {
    const l = L(), w = worst(), run = running();
    const summary = t(l.services.summary, { up: run, all: SVC.length });
    const list = SVC.map((s) => `${l.services.items[s.id][0]}: ${stWord(s.st)}${s.ms ? `, ${s.ms} ms` : ""}`).join("; ");
    return `<a class="svc-chip w-${w}" href="#g-apps" aria-label="${esc(summary + ". " + list)}">
      <span class="chip-led">${glyph(w)}</span><span class="lbl-l">${esc(summary)}</span><span class="lbl-s" aria-hidden="true">${run}/${SVC.length}</span>
      <span class="meter" aria-hidden="true">${SVC.map((s) => `<i class="m-${s.st}"></i>`).join("")}</span></a>`;
  }
  function renderHeader() {
    const l = L(), x = XL();
    $("#hdr").innerHTML = `
      <div class="top-bar"><div class="wrap top-row">
        <a class="brand" href="./" aria-label="${esc(l.brand)}"><img class="on-dark" src="${QD.brandBase}qn-home.svg" alt="" width="128" height="32"><img class="on-light" src="${QD.brandBase}qn-home-on-light.svg" alt="" width="128" height="32"></a>
        <nav class="jump" aria-label="${esc(x.groupNav)}">${JUMPS().map(([k, , v]) => `<a href="#${k === "ai" ? "ai" : "g-" + k}" data-jump="${k}">${esc(v)}</a>`).join("")}</nav>
        <div class="top-act">
          <span id="chip-slot">${chipHTML()}</span>
          <button class="btn btn-search" type="button" data-act="palette" aria-keyshortcuts="Control+K Meta+K" aria-label="${esc(x.searchOpen)}">${ic("search")}<span class="lbl">${esc(l.controls.search)}</span><kbd>Ctrl K</kbd></button>
          <button class="btn btn-lang" type="button" data-act="lang" lang="${S.lang === "vi" ? "en" : "vi"}" aria-label="${esc(l.controls.lang)}">${ic("globe")}<span>${esc(l.controls.langCode)}</span></button>
        </div>
      </div></div>`;
  }

  /* ---------- Today: the masthead (lunar date is the hero figure) ---------- */
  function moonSVG(size, phase, illum) {
    const r = 10, c = 12, waxing = phase < 0.5, rx = Math.abs(1 - 2 * illum) * r, gib = illum > 0.5;
    const lit = waxing
      ? `M${c} ${c - r} A${r} ${r} 0 0 1 ${c} ${c + r} A${rx} ${r} 0 0 ${gib ? 1 : 0} ${c} ${c - r}z`
      : `M${c} ${c - r} A${r} ${r} 0 0 0 ${c} ${c + r} A${rx} ${r} 0 0 ${gib ? 0 : 1} ${c} ${c - r}z`;
    return `<svg class="moon" viewBox="0 0 24 24" width="${size}" height="${size}" aria-hidden="true"><circle cx="12" cy="12" r="10" class="moon-dark"/><path d="${lit}" class="moon-lit"/></svg>`;
  }
  function maySVG() {
    return `<svg class="may-svg" viewBox="0 0 80 60" aria-hidden="true">
      <path class="may-body" d="M18 50h44a13 13 0 0 0 2-25.8A19 19 0 0 0 28.6 17 14 14 0 0 0 18 50z"/>
      <path class="may-scarf" d="M26 44.5c8 3.2 20 3.4 30-.4l1.6 4.4c-11 4.2-24 4-33.4.2z"/><path class="may-scarf" d="M49 46.5l3.6 9.5 4.2-1.6-3-8.8z"/>
      <ellipse class="may-eye" cx="35" cy="33" rx="2.4" ry="3.1"/><ellipse class="may-eye" cx="48" cy="33" rx="2.4" ry="3.1"/>
      <circle class="may-shine" cx="35.8" cy="31.8" r=".9"/><circle class="may-shine" cx="48.8" cy="31.8" r=".9"/>
      <ellipse class="may-blush" cx="29.5" cy="38.5" rx="3.4" ry="2"/><ellipse class="may-blush" cx="53.5" cy="38.5" rx="3.4" ry="2"/>
      <path class="may-mouth" d="M39 38.2q2.5 2.6 5 0"/></svg>`;
  }
  function nextEvent() {
    const w = L().weather, isDay = MIN >= RISE && MIN < SET;
    return { isDay, text: isDay ? t(w.sunset, { t: C.sun.set }) : MIN < RISE ? t(w.sunrise, { t: C.sun.rise }) : t(w.sunriseTomorrow, { t: C.sun.riseTomorrow }) };
  }
  /* the clock: tabular digits, the colons drawn a little tighter so "17:12" reads as one figure */
  const clockHTML = (k) => `${pad(k.h)}<span class="cc">:</span>${pad(k.m)}<span class="ss"><span class="cc">:</span>${pad(k.s)}</span>`;
  const dateHTML = (s) => { const i = s.indexOf(", "); return i < 0 ? `<span>${esc(s)}</span>` : `<span>${esc(s.slice(0, i + 1))}</span> <span>${esc(s.slice(i + 2))}</span>`; };
  function renderToday() {
    const l = L(), x = XL(), d = l.today, w = l.weather, cg = C.calendar.grid.find((g) => g.today);
    const tet = d.events[d.events.length - 1], soon = d.events[0];
    const [cdA, cdB] = splitTpl(d.countdown, "n");
    const yearPct = Math.round(((354 - tet.days) / 354) * 100); // Tết 2026 (17/2/2026) to Tết 2027 (6/2/2027) = 354 days
    const ticks = Array.from({ length: 11 }, (_, i) => `<i style="left:${((i + 1) / 12) * 100}%"></i>`).join("");
    const k = clockNow(), ne = nextEvent();
    const tipHidden = store.get("tip") === "x" || !S.may;
    return `<section class="panel p-today boot" id="today" aria-labelledby="today-t">
      <span class="hl" aria-hidden="true"><i></i></span>
      <header class="ph"><h2 id="today-t">${esc(d.title)}</h2><p class="greet greet-h">${esc(l.greeting[greetKey])}</p>
        <p class="may-tip" id="may-tip" ${tipHidden ? "hidden" : ""}><span>${esc(l.may.hint)}</span><button type="button" data-act="tip" aria-label="${esc(x.closeHint)}">${ic("close")}</button></p>
        <span class="may-wrap" ${S.may ? "" : "hidden"}><span class="may" role="img" aria-label="${esc(l.controls.may)}">${maySVG()}</span></span>
        ${about(d.title, x.about.today)}</header>
      <div class="mast">
        <div class="m-now">
          <p class="greet">${esc(l.greeting[greetKey])}</p>
          <p class="clock"><time id="clock" datetime="${pad(k.h)}:${pad(k.m)}">${clockHTML(k)}</time></p>
          <p class="solar">${dateHTML(l.dateLong)}</p>
          <p class="skyline">${ic(ne.isDay ? "sun" : "moon")}<span>${esc(ne.text)}</span><span class="sep-dot" aria-hidden="true">·</span><span>${esc(w.city)} <b>${C.weather.tempC}°C</b></span></p>
        </div>
        <div class="m-lunar">
          <span class="lbl">${esc(x.lunar)}</span>
          <div class="lun"><span class="lun-n">${esc(cg.lunar)}</span><span class="lun-t"><b>${esc(d.lunar)}</b><span>${esc(d.year)}</span></span></div>
          <p class="canchi">${esc(d.canchi)}</p>
          <p class="dayk"><span class="badge b-good">${ic("spark")}${esc(d.dayKind)}</span><span class="truc">${esc(d.truc)}</span></p>
          <p class="hk"><span class="lbl">${esc(x.goodFor)}</span>${d.good.map((g) => `<span class="chip">${esc(g)}</span>`).join("")}<span class="chip more" title="${esc(x.more)}">${esc(d.goodMore)}</span></p>
        </div>
        <div class="m-tet">
          <p class="tet-h"><span class="tet-n">${esc(tet.name)}</span><span class="tet-d">${esc(tet.date)}</span></p>
          <p class="tet-c">${esc(cdA)} <b>${tet.days}</b> ${esc(cdB.trim())}</p>
          <div class="tet-bar" role="img" aria-label="${esc(t(x.lunarYear, { p: yearPct }))}"><span style="transform:scaleX(${yearPct / 100})"></span>${ticks}</div>
          <p class="tet-p">${esc(t(x.lunarYear, { p: yearPct }))}</p>
          <p class="tet-next"><span>${esc(x.next)}: <b>${esc(soon.name)}</b> · ${esc(soon.date)}</span><span class="tn-c">${esc(t(d.countdown, { n: soon.days }))}</span></p>
        </div>
      </div>
    </section>`;
  }

  /* ---------- apps: launcher tiles (family words) + status board (instruments) ---------- */
  function tilePop(s) {
    const l = L(), x = XL(), [name] = l.services.items[s.id];
    const line = s.st === "down" ? t(x.downSince, { x: name, t: s.since }) : s.st === "unknown" ? t(x.lastOk, { t: s.last }) : `${stWord(s.st)} · ${s.ms} ms`;
    return `<p class="pop-st st-${s.st}">${glyph(s.st)}<span>${esc(line)}</span></p><p class="pop-m">${esc(t(x.lastAt, { t: s.st === "unknown" ? s.last : hm(MIN) }))} · ${esc(new URL(s.url).host + new URL(s.url).pathname.replace(/\/$/, ""))}</p>`;
  }
  function renderTiles() {
    const l = L(), x = XL();
    return `<ul class="tiles" role="list">${SVC.map((s, i) => {
      const [name, sub] = l.services.items[s.id];
      return `<li class="tile press t-${s.st} boot" ${i === 0 ? 'data-demo="press"' : ""} style="--app:${s.color}">
        <span class="hl" aria-hidden="true"><i></i></span>
        <a class="tile-a" href="${esc(s.url)}" target="_blank" rel="noopener">
          <span class="tile-ic"><img src="${iconSrc(s.icon)}" alt="" width="28" height="28">${glyph(s.st)}</span>
          <span class="tile-n">${esc(name)}</span><span class="tile-s">${esc(sub)}</span>
          <span class="tile-st st-${s.st}">${glyph(s.st)}<span>${esc(x.fam[s.st])}</span></span>
        </a>
        <span class="tile-ab">${about(name, x.apps[s.id], tilePop(s))}</span>
      </li>`;
    }).join("")}</ul>`;
  }
  /* one bar per check, as tall as the latency (400 ms = full height); down = full red; unknown = a hollow stub */
  function strip(s) {
    const H = 18;
    return `<svg class="strip" viewBox="0 0 178 ${H}" preserveAspectRatio="none" aria-hidden="true">${s.checks.map((c, i) => {
      const x = i * 6;
      if (c.st === "unknown") return `<rect class="k-unknown" x="${x + 0.5}" y="${H - 4.5}" width="3" height="4" rx="1"/>`;
      const h = c.st === "down" ? H : Math.max(3, Math.min(H, Math.sqrt(c.ms / 400) * H));
      return `<rect class="k-${c.st}" x="${x}" y="${(H - h).toFixed(1)}" width="4" height="${h.toFixed(1)}" rx="1.2"/>`;
    }).join("")}</svg>`;
  }
  function gaugeSVG() {
    const n = SVC.length, R = 15, circ = 2 * Math.PI * R, seg = circ / n, gap = 2.4;
    return `<svg class="gauge" viewBox="0 0 40 40" aria-hidden="true"><g transform="rotate(-90 20 20)">${SVC.map((s, i) => `<circle class="ring-s r-${s.st}" cx="20" cy="20" r="${R}" stroke-dasharray="${(seg - gap).toFixed(2)} ${(circ - seg + gap).toFixed(2)}" stroke-dashoffset="${(-i * seg).toFixed(2)}"/>`).join("")}</g></svg>`;
  }
  function boardSummary() {
    const x = XL(), n = SVC.length, run = running(), bad = SVC.filter((s) => s.st !== "up").length;
    const head = bad ? `${glyph(worst())}${esc(t(x.needLook, { n: bad }))}` : `${ic("heart", "hearti")}${esc(x.allGood)}`;
    return `<div class="b-sum ${bad ? "s-bad" : "s-ok"}">${gaugeSVG()}<p><b>${head}</b><span>${esc(t(x.allGoodSub, { up: run, all: n, t: hm(MIN) }))}</span></p></div>`;
  }
  /* incident banner (only when something is wrong): the down service with time, duration and a retry, then the rest */
  function incidents() {
    const l = L(), x = XL(), bad = SVC.filter((s) => s.st !== "up");
    if (!bad.length) return "";
    const nm = (s) => l.services.items[s.id][0], down = bad.find((s) => s.st === "down"), rest = bad.filter((s) => s !== down);
    const others = rest.map((s) => `<li class="st-${s.st}">${glyph(s.st)}<span>${esc(s.st === "slow" ? t(x.slowNow, { x: nm(s), ms: s.ms }) : t(x.unknownNow, { x: nm(s), n: s.n }))}</span></li>`).join("");
    return `<div class="incidents boot" role="status">
      ${down ? `<div class="inc" id="inc"><span class="pulse-dot inc-dot" id="inc-dot">${glyph("down")}</span><p><b>${esc(t(x.downSince, { x: nm(down), t: down.since }))}</b><span id="inc-sub">${esc(t(x.downFor, { n: down.n, k: down.n }))}</span></p>
        <button class="btn btn-s" type="button" data-act="recheck">${ic("refresh")}<span>${esc(l.states.retry)}</span></button></div>` : ""}
      ${others ? `<ul class="inc-o">${others}</ul>` : ""}</div>`;
  }
  function renderBoard() {
    const l = L(), x = XL();
    const rows = SVC.map((s) => `<tr class="r-${s.st}"><th scope="row"><span class="tr-n">${glyph(s.st)}<span>${esc(l.services.items[s.id][0])}</span></span></th>
      <td class="tr-k">${strip(s)}</td><td class="tr-ms">${s.ms ? `<b>${s.ms}</b><small>ms</small>` : `<span class="tr-na">${esc(s.st === "down" ? l.services.down : x.unknown)}</span>`}</td></tr>`).join("");
    const legend = ["up", "slow", "down", "unknown"].map((st) => `<li class="st-${st}">${glyph(st)}<b>${esc(stWord(st))}</b><span>${esc(x.legend[st])}</span></li>`).join("");
    const body = `${boardSummary()}
      <details class="trd" id="trd"><summary>${esc(x.showAll)}${ic("chev")}</summary>
        <table class="tr"><thead><tr><th scope="col">${esc(x.service)}</th><th scope="col">${esc(x.checks30)}</th><th scope="col">${esc(x.latency)}</th></tr></thead><tbody>${rows}</tbody></table>
      </details>
      <ul class="legend">${legend}</ul>
      <p class="b-foot">${esc(t(x.checked, { t: hm(MIN) }))} · ${esc(x.memNote)}</p>`;
    return panel("board", "p-board", esc(x.board), x.about.board, body, `<span class="tag">${esc(x.sample)}</span>`);
  }

  /* ---------- overview: weather, calendar, rain, AI ---------- */
  function sunArc() {
    const x = XL(), p = Math.min(1, Math.max(0, (MIN - RISE) / (SET - RISE))), isDay = MIN >= RISE && MIN < SET;
    const th = Math.PI * (1 - p), sx = 150 + 128 * Math.cos(th), sy = 96 - 74 * Math.sin(th);
    const mp = Math.min(1, Math.max(0, ((MIN < 720 ? MIN + 1440 : MIN) - 720) / 750)); // first-quarter moon: up ~12:00 to ~00:30
    const mth = Math.PI * (1 - mp), mx = 150 + 128 * Math.cos(mth), my = 96 - 74 * Math.sin(mth);
    const next = nextEvent().text;
    return `<figure class="arc"><svg class="arc-sky" viewBox="0 0 300 120" preserveAspectRatio="xMidYMin meet" aria-hidden="true">
        <path d="M34 44h52a12 12 0 0 0-3-23.6 17 17 0 0 0-32.4-3A12 12 0 0 0 34 44z"/><path d="M196 30h40a9 9 0 0 0-2-17.8 13 13 0 0 0-25-2.4A9 9 0 0 0 196 30z"/><path d="M120 70h30a7 7 0 0 0-1.6-13.8 10 10 0 0 0-19-1.6A7 7 0 0 0 120 70z"/></svg>
      <svg class="arc-draw" viewBox="0 0 300 104" role="img" aria-label="${esc(next)}">
        <defs><radialGradient id="sunglow"><stop offset="0" stop-color="var(--sun)" stop-opacity=".55"/><stop offset="1" stop-color="var(--sun)" stop-opacity="0"/></radialGradient>
        <linearGradient id="arcfill" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--sun)" stop-opacity=".18"/><stop offset="1" stop-color="var(--sun)" stop-opacity="0"/></linearGradient>
        <linearGradient id="horizon" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--glow)" stop-opacity="0"/><stop offset="1" stop-color="var(--glow)" stop-opacity=".5"/></linearGradient></defs>
        <rect class="arc-glow" x="0" y="56" width="300" height="40" fill="url(#horizon)"/>
        <path class="arc-path" d="M22 96A128 74 0 0 1 278 96"/>
        ${isDay ? `<path class="arc-fill" d="M22 96A128 74 0 0 1 ${sx.toFixed(1)} ${sy.toFixed(1)}L${sx.toFixed(1)} 96z"/><path class="arc-done" d="M22 96A128 74 0 0 1 ${sx.toFixed(1)} ${sy.toFixed(1)}"/>` : ""}
        <path class="arc-horizon" d="M6 96H294"/>
        ${isDay ? `<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="22" fill="url(#sunglow)"/><circle class="arc-sun" cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="7"/>`
          : `<g transform="translate(${(mx - 9).toFixed(1)} ${(my - 9).toFixed(1)}) scale(.75)">${moonSVG(24, C.moon.phase, C.moon.illum).replace('<svg class="moon"', '<svg class="moon" x="0" y="0"')}</g>`}
      </svg>
      <p class="arc-t"><span>${esc(x.rise)} <b>${esc(C.sun.rise)}</b></span><span>${esc(x.set)} <b>${esc(C.sun.set)}</b></span></p>
      <figcaption class="arc-next">${ic(isDay ? "sun" : "moon")}<span>${esc(next)}</span></figcaption></figure>`;
  }
  function renderWeather() {
    const l = L(), w = l.weather, x = XL(), W = C.weather;
    const [hL] = splitTpl(w.humidity, "h"), [wL, wV] = splitTpl(w.wind, "w"), [aL, aV] = splitTpl(w.aqi, "a");
    const aqiCat = aV.replace(/^\s*·\s*/, "");
    const body = `
      <div class="wx-now">
        <span class="wx-deg">${W.tempC}<sup>°C</sup></span>
        <div class="wx-desc"><p class="wx-sky">${esc(w.sky)}</p><p class="muted">${esc(t(w.feels, { t: W.feelsC }))}</p></div>
      </div>
      <dl class="reads">
        <div><dt>${esc(hL)}</dt><dd><b>${W.humidity}</b>%</dd></div>
        <div><dt>${esc(wL)}</dt><dd><b>${W.windKmh}</b> ${esc(wV.trim())}</dd></div>
        <div class="aqi"><dt>${esc(aL)}</dt><dd><b>${W.aqi}</b> <span class="aqi-c">${esc(aqiCat)}</span><span class="aqi-bar" aria-hidden="true"><i style="left:${(W.aqi / 300) * 100}%"></i></span></dd></div>
        <div class="moon-r"><dt>${esc(w.moon)}</dt><dd>${moonSVG(20, C.moon.phase, C.moon.illum)}<span>${esc(t(x.moonLit, { p: Math.round(C.moon.illum * 100) }))}</span></dd></div>
      </dl>
      ${sunArc()}`;
    return panel("weather", "p-weather", `${esc(x.weather)} · ${esc(w.city)}`, x.about.weather, body, `<span class="tag">${esc(w.season)}</span>`);
  }

  /* calendar: Nov 2026 – Jan 2027 (lunar month starts observed/known: 10/10, 9/11, 9/12/2026, 8/1, 6/2/2027) */
  const LUNAR_STARTS = [[Date.UTC(2026, 9, 10), 9], [Date.UTC(2026, 10, 9), 10], [Date.UTC(2026, 11, 9), 11], [Date.UTC(2027, 0, 8), 12], [Date.UTC(2027, 1, 6), 1]];
  function lunarOf(ts) { let r = null; for (const [s, m] of LUNAR_STARTS) if (ts >= s) r = { d: (ts - s) / 864e5 + 1, m }; return r; }
  function monthGrid(y, m) {
    if (y === 2026 && m === 12) return C.calendar.grid;
    const first = Date.UTC(y, m - 1, 1), dow = new Date(first).getUTCDay(), start0 = first - dow * 864e5, out = [];
    for (let i = 0; i < 42; i++) {
      const ts = start0 + i * 864e5, dt = new Date(ts), lu = lunarOf(ts);
      const dd = dt.getUTCDate(), mm = dt.getUTCMonth() + 1;
      out.push({ d: dd, m: mm, y: dt.getUTCFullYear(), lunar: lu ? (lu.d === 1 ? `1/${lu.m}` : String(lu.d)) : "", inMonth: mm === m, today: false,
        holiday: (mm === 1 && dd === 1) ? "tet-duong-lich" : (lu && lu.m === 1 && lu.d === 1) ? "tet" : null, goodDay: false });
    }
    return out;
  }
  function monthTitle() {
    if (S.calYear === 2026 && S.calMonth === 12) return L().monthTitle;
    const M = new Intl.DateTimeFormat("en-US", { month: "long", timeZone: "UTC" }).format(Date.UTC(S.calYear, S.calMonth - 1, 1));
    return t(XL().monthTitle, { m: S.calMonth, M, y: S.calYear });
  }
  function calTable() {
    const l = L(), x = XL(), g = monthGrid(S.calYear, S.calMonth), rows = [];
    for (let r = 0; r < 6; r++) rows.push(g.slice(r * 7, r * 7 + 7));
    const lbl = (c) => [`${c.d}/${c.m}/${c.y}`, `${x.lunar} ${c.lunar}`, c.today ? l.today.todayBtn : "", c.goodDay ? l.today.dayKind : "", c.holiday ? x.holiday : ""].filter(Boolean).join(", ");
    return `<table class="cal" aria-label="${esc(monthTitle())}"><thead><tr>${l.weekdaysShort.map((w, i) => `<th scope="col" class="${i === 0 ? "sun" : ""}">${esc(w)}</th>`).join("")}</tr></thead>
      <tbody>${rows.map((r) => `<tr>${r.map((c) => `<td class="${c.inMonth ? "" : "out"}${c.today ? " today" : ""}${c.goodDay ? " good" : ""}${c.holiday ? " hol" : ""}${c.lunar.includes("/") ? " l1" : ""}" aria-label="${esc(lbl(c))}"${c.today ? ' aria-current="date"' : ""}><span class="cs">${c.d}</span><span class="cl">${esc(c.lunar)}</span></td>`).join("")}</tr>`).join("")}</tbody></table>`;
  }
  function renderCalendar() {
    const l = L(), x = XL(), d = l.today;
    const atMin = S.calMonth === 11 && S.calYear === 2026, atMax = S.calMonth === 1 && S.calYear === 2027;
    const body = `
      <div class="cal-nav">
        <button class="ib" type="button" data-act="cal-prev" aria-label="${esc(d.prevMonth)}" ${atMin ? "disabled" : ""}>${ic("left")}</button>
        <p class="cal-m" aria-live="polite">${esc(monthTitle())}</p>
        <button class="ib" type="button" data-act="cal-next" aria-label="${esc(d.nextMonth)}" ${atMax ? "disabled" : ""}>${ic("right")}</button>
        <button class="btn btn-s" type="button" data-act="cal-today">${esc(d.todayBtn)}</button>
      </div>
      <div class="cal-box">${calTable()}</div>
      <p class="cal-leg"><span><i class="lg-good"></i>${esc(d.dayKind)}</span><span><i class="lg-hol"></i>${esc(x.holiday)}</span></p>
      <ol class="events" aria-label="${esc(x.upcoming)}">${d.events.map((e) => `<li><span class="ev-n">${esc(e.name)}</span><span class="ev-d">${esc(e.date)}</span><span class="ev-c">${esc(t(d.countdown, { n: e.days }))}</span></li>`).join("")}</ol>
      <details class="dd"><summary>${esc(x.dayDetails)}${ic("chev")}</summary>
        <dl><div class="dd-w"><dt>${esc(x.goodFor)}</dt><dd>${esc(d.good.join(", "))} ${esc(d.goodMore)}</dd></div><div class="dd-w"><dt>${esc(x.avoid)}</dt><dd>${esc(d.bad)}</dd></div>
        <div class="dd-w"><dt>${esc(x.truc)}</dt><dd>${esc(d.truc)}</dd></div><div class="dd-w"><dt>${esc(x.directions)}</dt><dd>${esc(d.directions)}</dd></div><div><dt>${esc(x.element)}</dt><dd>${esc(d.element)}</dd></div>
        <div><dt>${esc(x.tomorrow)}</dt><dd>${esc(d.tomorrow)}</dd></div></dl><p class="src">${esc(d.source)}</p></details>
      ${ext(C.services.find((s) => s.id === "astro").url, `${esc(d.openCalendar)}${ic("ext")}`, "lnk")}`;
    return panel("calendar", "p-cal", esc(x.calendar), x.about.calendar, body);
  }
  function renderRain() {
    const l = L(), w = l.weather, x = XL(), W = C.weather;
    const hi = Math.max(...W.days.map((d) => d.hi)), lo = Math.min(...W.days.map((d) => d.lo)) - 2;
    const body = `
      <div class="rain-l">
        <p class="rain-sum">${ic("umbrella")}<span><small>${esc(x.next6)}</small>${esc(w.rainSummary)}</span></p>
        <p class="sr">${esc(w.srForecast)}</p>
        <ul class="days" aria-hidden="true">${W.days.map((d, i) => `<li><span class="dname">${esc(w.days[i])}</span>
          <span class="trange"><b>${d.lo}°</b><span class="tbar"><i style="left:${((d.lo - lo) / (hi - lo + 2)) * 100}%;right:${((hi + 2 - d.hi) / (hi - lo + 2)) * 100}%"></i></span><b>${d.hi}°</b></span>
          <span class="rp">${esc(t(w.rainPct, { p: d.rain }))}</span></li>`).join("")}</ul>
        <figure class="bars" aria-hidden="true"><figcaption>${esc(x.hourly)}</figcaption>
          <div class="bars-plot">${W.hourly.map((h) => `<div class="bar-c"><span class="bar-v">${h.p}%</span><span class="hb"><i style="transform:scaleY(${Math.max(0.04, h.p / 100)})"></i></span><span class="bar-h">${esc(h.h)}</span></div>`).join("")}</div></figure>
      </div>
      <div class="windy" role="img" aria-label="${esc(x.windy)}">
        <svg class="windy-map" viewBox="0 0 320 200" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
          <path class="wm-grid" d="M0 40H320M0 80H320M0 120H320M0 160H320M64 0V200M128 0V200M192 0V200M256 0V200"/>
          <path class="wm-coast" d="M0 110C40 100 70 118 104 106S140 74 168 80 214 110 248 96 290 60 320 66"/>
          <path class="wm-river" d="M140 0C136 22 158 40 150 62S160 74 168 80"/>
          <circle class="wm-cloud" cx="236" cy="60" r="34"/><circle class="wm-cloud" cx="70" cy="70" r="24"/>
          <circle class="wm-pin-h" cx="150" cy="62" r="10"/><circle class="wm-pin" cx="150" cy="62" r="4.5"/></svg>
        <div class="windy-cap"><strong>${esc(x.windy)}</strong><span>${esc(x.windyNote)}</span>${ext(C.links.windy, `${esc(w.openWindy)}${ic("ext")}`, "btn btn-s")}</div>
      </div>`;
    return panel("rain", "p-rain", esc(w.rainTitle), x.about.rain, body);
  }
  function renderAI() {
    const l = L(), x = XL();
    const body = `<ul class="links">${C.ai.map((a) => `<li>${ext(a.url, `<img src="${iconSrc(a.icon)}" alt="" width="24" height="24" class="${MONO[a.icon] ? "mono" : ""}"><span>${esc(a.name)}</span>${ic("ext", "lx")}`, "lk press")}</li>`).join("")}</ul>`;
    return panel("ai", "p-ai", esc(l.ai.title), x.about.ai, body);
  }

  /* ---------- markets ---------- */
  function spark(vals, st, w = 160, h = 26) {
    const hi = Math.max(...vals), lo = Math.min(...vals), rg = hi - lo || 1;
    const max = hi + rg * 0.12, min = lo - rg * 0.25, n = vals.length - 1;
    const d = vals.map((v, i) => `${i ? "L" : "M"}${((i / n) * (w - 4) + 2).toFixed(1)} ${(h - 3 - ((v - min) / (max - min)) * (h - 6)).toFixed(1)}`).join("");
    return `<svg class="spark s-${st}" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none" aria-hidden="true"><path class="sp-a" d="${d}L${w - 2} ${h}L2 ${h}z"/><path class="sp-l" d="${d}"/></svg>`;
  }
  function renderTicker() {
    const l = L(), x = XL();
    const cells = C.ticker.map((tk) => {
      const r = rng(tk.sym), pts = []; let v = 100;
      for (let i = 0; i < 16; i++) { v += (r() - 0.5) * 1.6 + tk.ch * 0.18; pts.push(v); }
      const dir = tk.ch >= 0 ? "up" : "down", dg = tk.v > 1000 ? (tk.v > 10000 ? 0 : 1) : 2;
      return `<li class="tk"><span class="tk-n">${esc(l.ticker.names[tk.sym])}<small>${tk.sym}</small></span><span class="tk-v">${fmt(tk.v, dg)}</span>
        <span class="tk-c c-${dir}">${tri(dir)}${fmt(Math.abs(tk.ch), 2)}%</span>${spark(pts, dir)}</li>`;
    }).join("");
    const body = `<ul class="ticker">${cells}</ul>
      <p class="tk-foot"><span class="tag">${esc(x.sample)}</span><span class="muted">${esc(l.ticker.note)}</span>${ext(C.links.tradingview, `${esc(l.ticker.open)}${ic("ext")}`, "lnk")}</p>`;
    return panel("ticker", "p-ticker", esc(l.ticker.title), x.about.ticker, body);
  }
  const chg = (v, digits, note) => {
    const p = L().prices;
    if (v === 0) return `<span class="chg c-flat">${esc(p.unchanged)}</span>`;
    return `<span class="chg c-${v > 0 ? "up" : "down"}">${tri(v > 0 ? "up" : "down")}${fmt(Math.abs(v), digits)}</span>${note ? `<small>${esc(note)}</small>` : ""}`;
  };
  /* sizer = an invisible copy that holds the card at the height of the real table in every state */
  function priceRows(sizer = false) {
    const l = L(), p = l.prices, x = XL(), c = C.prices, id = (v) => (sizer ? "" : v);
    const src = (note, href) => { const i = note.indexOf(" · "); return `${ext(href, esc(note.slice(0, i)) + ic("ext"), "src-l")}<span class="unit">${esc(note.slice(i + 3))}</span>`; };
    return `<table class="prices"><thead><tr><th scope="col"><span class="sr">${esc(p.title)}</span></th><th scope="col">${esc(p.buy)}</th><th scope="col">${esc(p.sell)}</th><th scope="col">${esc(x.change)}</th></tr></thead><tbody>
      <tr ${id('id="usd-row"')}><th scope="row"><span class="pn">${esc(p.usd)}</span><span class="pnote">${src(p.usdNote, C.links.usdSrc)}</span></th><td>${fmt(S.usd.buy)}</td>
        <td class="strong">${roll(fmt(S.usd.sell), id('data-demo="number" id="usd-sell"'))}</td><td ${id('id="usd-chg"')}>${chg(S.usd.change, 0, p.vsStart)}</td></tr>
      <tr><th scope="row"><span class="pn">${esc(p.sjc)}</span><span class="pnote">${src(p.sjcNote, C.links.sjcSrc)}</span></th><td>${fmt(c.sjc.buy, 1)}</td><td class="strong">${roll(fmt(c.sjc.sell, 1))}</td><td>${chg(c.sjc.change, 1)}</td></tr>
      <tr><th scope="row"><span class="pn">${esc(p.petrol)}</span><span class="pnote">${src(t(p.petrolNote, { d: c.petrol.since }), C.links.petrolSrc)}</span></th><td><span class="muted" aria-label="—">—</span></td><td class="strong">${roll(fmt(c.petrol.sell))}</td><td>${chg(c.petrol.change, 0)}</td></tr>
      </tbody></table>`;
  }
  function skeleton() {
    const row = `<tr><th scope="row"><span class="pn"><span class="sk" style="width:46%"></span></span><span class="pnote"><span class="sk sk-s" style="width:70%"></span><span class="sk sk-s" style="width:44%"></span></span></th><td><span class="sk" style="width:58px"></span></td><td class="strong"><span class="sk sk-l" style="width:84px"></span></td><td><span class="sk" style="width:48px"></span></td></tr>`;
    const p = L().prices;
    return `<table class="prices is-sk" aria-hidden="true"><thead><tr><th></th><th>${esc(p.buy)}</th><th>${esc(p.sell)}</th><th>${esc(XL().change)}</th></tr></thead><tbody>${row}${row}${row}</tbody></table>`;
  }
  function priceBody() {
    const s = L().states, st = S.state, sizer = `<div class="p-sizer" aria-hidden="true" inert>${priceRows(true)}</div>`;
    if (st === "loading") return `${skeleton()}<p class="sr">${esc(s.loading)}</p>${sizer}`;
    if (st === "error") return `<div class="state-box">${ic("offline", "st-ic err")}<p class="st-t">${esc(s.error)}</p><button class="btn btn-s" type="button" data-act="retry">${ic("refresh")}${esc(s.retry)}</button></div>${sizer}`;
    if (st === "empty") return `<div class="state-box">${ic("chart", "st-ic")}<p class="st-t">${esc(s.empty)}</p><button class="btn btn-s" type="button" data-act="retry">${ic("refresh")}${esc(s.retry)}</button></div>${sizer}`;
    return priceRows();
  }
  /* freshness: figures count as fresh for 30 minutes; the stale sample is older than that (saved at 16:27) */
  const STALE_MIN = 45;
  function priceMeta() {
    const s = L().states, p = L().prices, st = S.state;
    if (st === "loading") return `<span class="tag">${esc(s.loading)}</span>`;
    if (st === "stale" || st === "offline") return `<span class="badge b-stale" title="${esc(t(p.updated, { t: hm(MIN - STALE_MIN) }))}">${glyph("slow")}${esc(t(s.staleAge, { n: STALE_MIN }))}</span>`;
    if (st === "error") return `<span class="badge b-down">${glyph("down")}${esc(s.error)}</span>`;
    if (st === "empty") return "";
    return `<span class="fresh"><span class="pulse-dot" id="fresh-dot">${glyph("up")}</span><span id="upd">${esc(t(p.updated, { t: S.updated }))}</span></span>`;
  }
  function renderPrices() {
    const x = XL(), p = L().prices;
    return panel("prices", "p-prices", esc(p.title), x.about.prices, `<div class="pbody" id="pbody">${priceBody()}</div>`, priceMeta(), `data-demo="price-card" data-state="${S.state}" aria-busy="${S.state === "loading"}"`);
  }
  function renderBrokers() {
    const l = L(), x = XL();
    return panel("brokers", "p-brokers", esc(l.brokers.title), x.about.brokers,
      `<ul class="links">${C.brokers.map((b) => `<li>${ext(b.url, `<img src="${iconSrc(b.icon)}" alt="" width="24" height="24"><span>${esc(b.name)}</span>${ic("ext", "lx")}`, "lk press")}</li>`).join("")}</ul>`);
  }
  function renderDuDinh() {
    const l = L(), x = XL();
    return panel("dudinh", "p-dd", esc(l.duDinh.title), x.about.dudinh,
      ext(C.duDinh.url, `<img src="${QD.iconBase}youtube.svg" alt="" width="40" height="28"><span class="dd-t"><b>${esc(t(l.duDinh.latest, { n: C.duDinh.daysAgo }))}</b><span>YouTube · @autuchungkhoan</span></span>${ic("ext", "lx")}`, "dd-card press"));
  }

  /* ---------- news ---------- */
  function renderNews(kind) {
    const l = L(), n = l.news, x = XL(), dom = kind === "d";
    const items = dom ? n.domesticItems : n.worldItems, href = dom ? C.links.vnexpress : C.links.gnews;
    const body = `<ol class="news">${items.map((h, i) => `<li>${ext(href, `<span class="nn" aria-hidden="true">${pad(i + 1)}</span><span class="nt">${esc(h)}</span>`, "nl")}</li>`).join("")}</ol>
      <p class="n-foot">${ext(href, `${esc(dom ? n.openVne : n.openGn)}${ic("ext")}`, "lnk")}</p>`;
    return panel(dom ? "news-d" : "news-w", "p-news", esc(dom ? n.domestic : n.world), dom ? x.about.newsD : x.about.newsW, body, `<span class="muted">${esc(t(n.updated, { t: C.prices.updated }))}</span>`);
  }

  /* ---------- footer, dock, phone bar, palette ---------- */
  function renderFooter() {
    const l = L(), x = XL();
    $("#ftr").innerHTML = `<div class="wrap foot-in">
      <img class="foot-mark on-dark" src="${QD.brandBase}qn-mark.svg" alt="" width="56" height="56"><img class="foot-mark on-light" src="${QD.brandBase}qn-mark-on-light.svg" alt="" width="56" height="56">
      <div class="foot-t"><p><strong>${esc(l.footer.line)}</strong></p>
      <p class="muted">${esc(t(l.footer.build, { b: C.version.build }))} · ${ext(C.links.github, `${esc(C.version.app)} · ${esc(x.release)}`)} · ${ext(C.links.github, "GitHub")}</p></div>
      <button class="btn foot-beer" type="button" popovertarget="pop-donate"><span class="beer">${ic("beer")}<img data-src="${C.links.beer}" alt="" width="22" height="22" loading="lazy" data-fallback></span>${esc(l.controls.donate)}</button></div>`;
  }
  /* the dock: a collapsed QN mark on wide screens (icon buttons with tips); on the phone the same controls form a
     labelled sheet above the section bar (title and close, theme, two switches, three actions, the donation row) */
  function renderDock() {
    const l = L(), c = l.controls, x = XL(), pref = root.dataset.pref, open = store.get("dock") === "open";
    const seg = [["light", "sun", c.light], ["dark", "moon", c.dark], ["auto", "auto", c.autoHint]];
    const sw = '<span class="dk-sw" aria-hidden="true"></span>';
    $("#dock-root").innerHTML = `<div class="dock lg ${open ? "" : "closed"}" id="dock" role="group" aria-label="${esc(x.dock)}"><span class="lg__lens" aria-hidden="true"></span>
      <button class="dk dk-qn" type="button" data-act="dock" aria-expanded="${open}" aria-controls="dock-items" aria-label="${esc(open ? c.collapse : c.expand)}" data-tip="${esc(open ? c.collapse : c.expand)}">
        <img class="on-dark" src="${QD.brandBase}qn-mark-small.svg" alt="" width="26" height="26"><img class="on-light" src="${QD.brandBase}qn-mark-small-on-light.svg" alt="" width="26" height="26"></button>
      <div class="dk-items" id="dock-items">
        <p class="dk-head"><span class="dk-h" aria-hidden="true">${esc(x.dock)}</span><button class="dk dk-x" type="button" data-act="sheet-close" aria-label="${esc(x.close)}">${ic("close")}</button></p>
        <span class="dk-cap" aria-hidden="true">${esc(c.theme)}</span>
        <div class="seg" role="radiogroup" aria-label="${esc(c.theme)}">${seg.map(([k, i, lab]) => `<button class="dk" type="button" role="radio" aria-checked="${pref === k}" data-act="theme" data-v="${k}" aria-label="${esc(lab)}" data-tip="${esc(lab)}">${ic(i)}<span class="dk-l">${esc(c[k])}</span></button>`).join("")}</div>
        <span class="sep" aria-hidden="true"></span>
        <button class="dk dk-tg" type="button" data-act="fx" aria-pressed="${root.dataset.fx === "on"}" aria-label="${esc(c.effects)}" data-tip="${esc(c.effects)}">${ic("fx")}<span class="dk-l">${esc(c.effects)}</span>${sw}</button>
        <button class="dk dk-tg" type="button" data-act="may" aria-pressed="${S.may}" aria-label="${esc(c.may)}" data-tip="${esc(c.may)}">${ic("cloud")}<span class="dk-l">${esc(c.may)}</span>${sw}</button>
        <span class="sep" aria-hidden="true"></span>
        <button class="dk" type="button" data-act="palette" aria-label="${esc(c.searchHint)}" data-tip="${esc(c.searchHint)}">${ic("search")}<span class="dk-l">${esc(c.search)}</span></button>
        <button class="dk" type="button" data-act="refresh" aria-label="${esc(c.refresh)}" data-tip="${esc(c.refresh)}">${ic("refresh")}<span class="dk-l">${esc(x.short.refresh)}</span></button>
        <button class="dk" type="button" data-act="top" aria-label="${esc(c.top)}" data-tip="${esc(c.top)}">${ic("up")}<span class="dk-l">${esc(x.short.top)}</span></button>
        <button class="dk dk-beer" type="button" popovertarget="pop-donate" aria-label="${esc(c.donate)}" data-tip="${esc(c.donate)}">${ic("beer")}<span class="dk-l">${esc(c.donate)}</span>${ic("right", "dk-go")}</button>
      </div></div>`;
    $("#pop-donate").innerHTML = `<p class="pop-t">${esc(c.donate)}</p><p>${esc(x.donateBody)}</p>
      <div class="qr"><img src="${C.links.donateQR}" alt="${esc(x.qrAlt)}" width="176" height="176" loading="lazy" data-fallback><span class="qr-fb">${esc(x.imgFail)}</span></div>`;
  }
  function renderBar() {
    const x = XL(), c = L().controls, bar = $("#bar");
    bar.setAttribute("aria-label", x.groupNav);
    bar.innerHTML = `<span class="lg__lens" aria-hidden="true"></span>${JUMPS().map(([k, i, v]) => `<a class="bi" href="#${k === "ai" ? "ai" : "g-" + k}" data-jump="${k}">${ic(i)}<span>${esc(v)}</span></a>`).join("")}
      <button class="bi bi-dock" type="button" data-act="sheet" aria-expanded="false" aria-controls="dock" aria-label="${esc(c.expand)}">${ic("dots")}</button>`;
  }
  function renderPalette() {
    const l = L(), x = XL();
    $("#pal").setAttribute("aria-label", l.controls.search);
    $("#pal").innerHTML = `<span class="lg__lens" aria-hidden="true"></span>
      <div class="pal-in">${ic("search")}<input id="pal-q" type="search" role="combobox" aria-expanded="true" aria-controls="pal-list" aria-autocomplete="list" autocomplete="off" spellcheck="false" placeholder="${esc(l.controls.searchPlaceholder)}" aria-label="${esc(l.controls.search)}"><kbd>Esc</kbd></div>
      <ul id="pal-list" role="listbox" aria-label="${esc(l.controls.search)}"></ul>
      <p class="pal-foot"><span><kbd class="kk">${ic("up")}</kbd><kbd class="kk">${ic("down")}</kbd>${esc(x.keySel)}</span><span><kbd>Enter</kbd>${esc(x.keyOpen)}</span><span><kbd>Esc</kbd>${esc(x.keyClose)}</span></p>`;
  }

  /* ---------- page ---------- */
  const narrow = matchMedia("(max-width: 759px)");
  function renderMain() {
    popN = 0;
    $("#main").innerHTML = [
      `<div class="mast-wrap">${renderToday()}</div>`,
      group("apps", 1, `${incidents()}<div class="grid g-apps">${renderTiles()}${renderBoard()}</div>`),
      group("overview", 2, `<div class="grid g-ov">${renderWeather()}${renderCalendar()}${renderRain()}${renderAI()}</div>`),
      group("markets", 3, `<div class="grid g-mk">${renderPrices()}${renderTicker()}${renderBrokers()}${renderDuDinh()}</div>`),
      group("news", 4, `<div class="grid g-news">${renderNews("d")}${renderNews("w")}</div>`),
    ].join("");
    $("#trd").open = !narrow.matches; // the per-service table is shown on wide screens; on the phone it is one tap away
  }
  function renderAll() {
    const l = L();
    root.lang = S.lang;
    document.title = `${l.brand} · ${l.greeting[greetKey]}`;
    $("#skip").textContent = l.skip;
    $(".veil-pill").textContent = l.controls.idle;
    renderHeader(); renderMain(); renderFooter(); renderDock(); renderBar(); renderPalette();
    applyState(); bindFallbacks(); spy();
    if (!$("#i-info")) document.body.insertAdjacentHTML("afterbegin", sprite());
  }

  /* ---------- motion helpers ---------- */
  const fxOn = () => root.dataset.fx === "on" && !S.idle;
  const reduced = () => root.dataset.reduced === "1";
  const SPRING = "linear(0, 0.22 7%, 0.6 17%, 0.92 29%, 1.05 40%, 1.07 48%, 1.03 62%, 1 100%)";
  const done = (a) => a.finished.then(() => {}, () => {});
  const animate = (el, kf, o) => (el && el.animate ? done(el.animate(kf, o)) : Promise.resolve());

  /* entrance: Today, then the app doors row by row, then the rest; under 600 ms */
  function entrance() {
    if (!fxOn()) return Promise.resolve();
    const vh = innerHeight, rm = reduced(), runs = [];
    const els = $$(".boot").filter((e) => { const r = e.getBoundingClientRect(); return r.bottom > 0 && r.top < vh && r.height; });
    let i = 0;
    els.forEach((el) => {
      const tile = el.classList.contains("tile"), row = tile ? Math.floor([...el.parentNode.children].indexOf(el) / (narrow.matches ? 3 : 3)) : 0;
      const delay = tile ? 120 + row * 60 + ([...el.parentNode.children].indexOf(el) % 3) * 22 : Math.min(i++ * 40, 260);
      const kf = rm ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: tile ? "translateY(8px) scale(.97)" : "translateY(10px) scale(.985)" }, { opacity: 1, transform: "none" }];
      runs.push(animate(el, kf, { duration: rm ? 200 : 280, delay: Math.min(delay, 230), easing: "cubic-bezier(.2,.8,.2,1)", fill: "backwards" }));
    });
    $$(".meter i, .ring-s").forEach((el, j) => runs.push(animate(el, [{ opacity: 0.15 }, { opacity: 1 }], { duration: 160, delay: 160 + (j % 9) * 26, fill: "backwards" })));
    return Promise.all(runs);
  }
  function pulse(el) {
    if (!el || !fxOn()) return Promise.resolve();
    const ring = document.createElement("span"); ring.className = "ring"; el.appendChild(ring);
    const kf = reduced() ? [{ opacity: 0.7 }, { opacity: 0 }] : [{ opacity: 0.75, transform: "scale(1)" }, { opacity: 0, transform: "scale(2.8)" }];
    return animate(ring, kf, { duration: 750, easing: "cubic-bezier(.2,.7,.3,1)" }).then(() => ring.remove());
  }
  function rollTo(el, str, dir) {
    if (!el) return Promise.resolve();
    const old = el.dataset.v; el.dataset.v = str; $(".sr", el).textContent = str;
    const digits = $$(".rd, .rc", el);
    if (old.length !== str.length || !fxOn()) { digits.forEach((d) => d.remove()); el.insertAdjacentHTML("beforeend", rollHTML(str)); return Promise.resolve(); }
    if (reduced()) {
      digits.forEach((d) => d.remove()); el.insertAdjacentHTML("beforeend", rollHTML(str));
      return animate(el, [{ opacity: 0.2 }, { opacity: 1 }], { duration: 260 });
    }
    const runs = []; let k = 0;
    [...str].forEach((ch, i) => {
      if (!/\d/.test(ch) || ch === old[i]) return;
      const s = $(".rs", digits[i]); const from = +old[i] * 10, to = +ch * 10;
      s.style.transform = `translateY(-${to}%)`;
      runs.push(animate(s, [{ transform: `translateY(-${from}%)` }, { transform: `translateY(-${to}%)` }], { duration: 620, delay: k++ * 60, easing: SPRING }));
    });
    return Promise.all(runs);
  }

  /* ---------- theme, effects, language, state ---------- */
  const autoTheme = () => (MIN < RISE || MIN >= SET ? "dark" : "light");
  /* the favicon follows the theme on the page (the QN mark drawn for dark or for light) */
  const favicon = (theme) => { const f = $('link[rel="icon"]'); if (f) f.href = QD.brandBase + (theme === "dark" ? "qn-mark-small.svg" : "qn-mark-small-on-light.svg"); };
  function setTheme(pref, persist = true) {
    const theme = pref === "auto" ? autoTheme() : pref;
    const apply = () => {
      root.dataset.pref = pref; root.dataset.theme = theme;
      $$('[data-act="theme"]').forEach((b) => b.setAttribute("aria-checked", String(b.dataset.v === pref)));
      $('meta[name="theme-color"]').content = theme === "dark" ? "#0E0D0B" : "#F1ECE3"; favicon(theme);
    };
    if (persist) store.set("theme", pref);
    if (document.startViewTransition && fxOn() && root.dataset.theme !== theme) {
      const vt = document.startViewTransition(apply);
      return vt.finished.then(() => {}, () => {});
    }
    apply(); return Promise.resolve();
  }
  function setFx(on) {
    root.dataset.fx = on ? "on" : "off"; store.set("fx", root.dataset.fx);
    const b = $('[data-act="fx"]'); if (b) b.setAttribute("aria-pressed", String(on));
    if (!on) document.getAnimations().forEach((a) => a.finish && a.finish());
    return Promise.resolve();
  }
  function setLang(lang) {
    if (lang === S.lang) return Promise.resolve();
    const apply = () => { S.lang = lang; store.set("lang", lang); const u = new URL(location.href); u.searchParams.set("lang", lang); history.replaceState(null, "", u); renderAll(); };
    if (document.startViewTransition && fxOn()) return document.startViewTransition(apply).finished.then(() => { const b = $('[data-act="lang"]'); if (b) b.focus(); }, () => {});
    apply(); const b = $('[data-act="lang"]'); if (b) b.focus(); return Promise.resolve();
  }
  const STATES = ["ok", "loading", "stale", "error", "empty", "offline"];
  function applyState() {
    const card = $('[data-demo="price-card"]'); if (!card) return;
    card.dataset.state = S.state;
    $("#pbody").innerHTML = priceBody(); card.setAttribute("aria-busy", String(S.state === "loading"));
    $(".pmeta", card).innerHTML = priceMeta();
    const off = $("#offline");
    if (S.state === "offline") {
      off.innerHTML = `${ic("offline")}<p><b>${esc(L().states.offline)}</b><span id="off-sub" class="muted"></span></p>
        <button class="btn btn-s" type="button" data-act="reconnect">${ic("refresh")}<span>${esc(XL().reconnect)}</span></button>`;
      off.hidden = false;
    } else off.hidden = true;
  }
  /* what the price card now shows, said once to assistive technology */
  function announceState() {
    const s = L().states, p = L().prices, st = S.state;
    $("#live").textContent = `${p.title}: ${st === "loading" ? s.loading : st === "error" ? s.error : st === "empty" ? s.empty
      : st === "offline" ? s.offline : st === "stale" ? t(s.staleAge, { n: STALE_MIN }) : t(p.updated, { t: S.updated })}`;
  }
  function setState(name) {
    S.state = STATES.includes(name) ? name : "ok"; applyState(); announceState();
    if (!fxOn()) return Promise.resolve();
    return animate($("#pbody"), [{ opacity: 0.35 }, { opacity: 1 }], { duration: 220, easing: "ease-out" });
  }
  function refresh() {
    const prev = S.state; S.state = "loading"; applyState();
    return new Promise((res) => setTimeout(() => {
      S.state = prev === "offline" ? "offline" : "ok";
      const k = clockNow(); S.updated = `${pad(k.h)}:${pad(k.m)}`; applyState();
      $("#live").textContent = t(XL().refreshed, { t: S.updated });
      pulse($("#fresh-dot")).then(res);
    }, 650));
  }
  /* a live number change: the sell figure rolls, the row is tinted for a second, the freshness dot pulses once */
  function tick() {
    if (S.state !== "ok") { S.state = "ok"; applyState(); }
    S.usd.sell += 30; S.usd.change += 30;
    const k = clockNow(); S.updated = `${pad(k.h)}:${pad(k.m)}`;
    const p = L().prices;
    const a = rollTo($("#usd-sell"), fmt(S.usd.sell), "up");
    $("#usd-chg").innerHTML = chg(S.usd.change, 0, p.vsStart);
    $("#upd").textContent = t(p.updated, { t: S.updated });
    const row = $("#usd-row"), runs = [a, pulse($("#fresh-dot"))];
    if (row && fxOn()) {
      const tint = document.createElement("span"); tint.className = "row-tint"; $("th", row).appendChild(tint);
      runs.push(animate(tint, [{ opacity: 0 }, { opacity: 1, offset: 0.15 }, { opacity: 1, offset: 0.6 }, { opacity: 0 }], { duration: 1000, easing: "ease-out" }).then(() => tint.remove()));
    }
    return Promise.all(runs);
  }
  /* incident retry: check again (sample: still down), with a status line and one pulse */
  function recheck(btn) {
    const sub = $("#inc-sub"), x = XL(); if (!sub || btn.disabled) return Promise.resolve();
    btn.disabled = true; $("span", btn).textContent = x.checking;
    return new Promise((res) => setTimeout(() => {
      const k = clockNow(); sub.textContent = t(x.stillDown, { t: `${pad(k.h)}:${pad(k.m)}:${pad(k.s)}` });
      $("span", btn).textContent = L().states.retry; btn.disabled = false;
      $("#live").textContent = sub.textContent;
      pulse($("#inc-dot")).then(res);
    }, 700));
  }

  function reconnect(btn) {
    const x = XL(); if (btn.disabled) return Promise.resolve();
    btn.disabled = true; $("span", btn).textContent = x.checkingNet;
    return new Promise((res) => setTimeout(() => {
      if (navigator.onLine && P.get("state") !== "offline") { setState("ok"); res(); return; }
      const k = clockNow(), sub = $("#off-sub"); if (sub) sub.textContent = t(x.stillOffline, { t: `${pad(k.h)}:${pad(k.m)}:${pad(k.s)}` });
      $("span", btn).textContent = x.reconnect; btn.disabled = false;
      $("#live").textContent = sub ? sub.textContent : ""; res();
    }, 700));
  }

  /* ---------- palette ---------- */
  const norm = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
  function palItems(q) {
    const l = L(), pg = l.palette, x = XL(), out = [], nq = norm(q.trim());
    const hit = (s) => !nq || norm(s).includes(nq);
    SVC.forEach((s) => { const [n, sub] = l.services.items[s.id]; if (hit(n + " " + sub)) out.push({ g: "apps", label: n, sub, st: s.st, stw: x.fam[s.st], icon: iconSrc(s.icon), run: () => window.open(s.url, "_blank", "noopener") }); });
    const acts = [() => setTheme(root.dataset.theme === "dark" ? "light" : "dark"), () => setFx(root.dataset.fx !== "on"), refresh, () => setLang(S.lang === "vi" ? "en" : "vi")];
    pg.actions.forEach((a, i) => { if (hit(a)) out.push({ g: "actions", label: a, ic: ["moon", "fx", "refresh", "globe"][i], run: acts[i] }); });
    if (hit(pg.dateHit) || !nq) out.push({ g: "dates", label: pg.dateHit, ic: "cal", run: () => { $("#today").scrollIntoView({ block: "center" }); } });
    if (nq) out.push({ g: "web", label: t(pg.webHit, { q: q.trim() }), ic: "globe", run: () => window.open("https://www.google.com/search?q=" + encodeURIComponent(q.trim()), "_blank", "noopener") });
    return out;
  }
  function drawPal() {
    const q = $("#pal-q").value, items = palItems(q), list = $("#pal-list"), pg = L().palette;
    S.palItems = items; S.palIdx = Math.min(S.palIdx, Math.max(0, items.length - 1));
    let html = "", g = "";
    items.forEach((it, i) => {
      if (it.g !== g) { g = it.g; html += `<li class="pal-g" role="presentation">${esc(pg.groups[g])}</li>`; }
      html += `<li class="pal-o" role="option" id="po-${i}" aria-selected="${i === S.palIdx}" data-i="${i}">${it.icon ? `<img src="${it.icon}" alt="" width="20" height="20">` : ic(it.ic)}<span>${esc(it.label)}${it.sub ? `<small>${esc(it.sub)}</small>` : ""}</span>${it.st ? `<em class="pal-st st-${it.st}">${glyph(it.st)}${esc(it.stw)}</em>` : ""}</li>`;
    });
    list.innerHTML = html || `<li class="pal-empty" role="presentation">${esc(XL().noMatch)}</li>`;
    $("#pal-q").setAttribute("aria-activedescendant", items.length ? "po-" + S.palIdx : "");
    const sel = $(`#po-${S.palIdx}`); if (sel) sel.scrollIntoView({ block: "nearest" });
  }
  function palette(open) {
    const d = $("#pal");
    if (open) {
      if (d.open) return Promise.resolve();
      $("#pal-q").value = ""; S.palIdx = 0; drawPal(); d.showModal(); $("#pal-q").focus();
      if (!fxOn()) return Promise.resolve();
      return animate(d, reduced() ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(-8px) scale(.98)" }, { opacity: 1, transform: "none" }], { duration: 200, easing: "cubic-bezier(.2,.8,.2,1)" });
    }
    if (!d.open) return Promise.resolve();
    if (!fxOn()) { d.close(); return Promise.resolve(); }
    return animate(d, [{ opacity: 1 }, { opacity: 0 }], { duration: 120 }).then(() => { if (d.open) d.close(); });
  }
  function runPal(i) { const it = S.palItems[i]; if (!it) return; palette(false).then(() => it.run()); }

  /* ---------- idle ---------- */
  let idleTimer = 0;
  function setIdle(on) {
    if (on === S.idle) return Promise.resolve();
    S.idle = on; root.classList.toggle("is-idle", on);
    const v = $(".veil");
    if (on) {
      document.getAnimations().forEach((a) => { if (!v.contains(a.effect && a.effect.target)) a.finish && a.finish(); });
      return root.dataset.fx === "on" ? animate(v, [{ opacity: 0 }, { opacity: 1 }], { duration: 500, easing: "ease-out" }) : Promise.resolve();
    }
    armIdle();
    return root.dataset.fx === "on" ? animate(v, [{ opacity: 1 }, { opacity: 0 }], { duration: 180 }) : Promise.resolve();
  }
  function armIdle() { clearTimeout(idleTimer); idleTimer = setTimeout(() => setIdle(true), 90000); }
  ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"].forEach((e) => addEventListener(e, () => { if (S.idle) setIdle(false); else armIdle(); }, { passive: true }));

  /* ---------- interactions ---------- */
  function closeSheet(focus) { root.classList.remove("sheet-open"); const b = $('[data-act="sheet"]'); if (b) { b.setAttribute("aria-expanded", "false"); if (focus) b.focus(); } }
  document.addEventListener("click", (e) => {
    const opt = e.target.closest(".pal-o"); if (opt) { runPal(+opt.dataset.i); return; }
    if (e.target === $("#pal")) { palette(false); return; }
    if (root.classList.contains("sheet-open") && !e.target.closest("#dock, [data-act=sheet]")) closeSheet(false);
    const b = e.target.closest("[data-act]"); if (!b) return;
    const a = b.dataset.act;
    if (a === "palette") palette(true);
    else if (a === "lang") setLang(S.lang === "vi" ? "en" : "vi");
    else if (a === "theme") setTheme(b.dataset.v);
    else if (a === "fx") setFx(root.dataset.fx !== "on");
    else if (a === "may") { S.may = !S.may; root.dataset.may = S.may ? "on" : "off"; store.set("may", root.dataset.may); b.setAttribute("aria-pressed", String(S.may)); const w = $(".may-wrap"); if (w) w.hidden = !S.may; const tp = $("#may-tip"); if (tp) tp.hidden = !S.may || store.get("tip") === "x"; }
    else if (a === "tip") { $("#may-tip").hidden = true; store.set("tip", "x"); }
    else if (a === "refresh" || a === "retry") refresh();
    else if (a === "recheck") recheck(b);
    else if (a === "reconnect") reconnect(b);
    else if (a === "top") { scrollTo({ top: 0, behavior: fxOn() && !reduced() ? "smooth" : "auto" }); $("#main").focus({ preventScroll: true }); }
    else if (a === "dock") {
      const d = $("#dock"), open = d.classList.contains("closed"); d.classList.toggle("closed", !open); store.set("dock", open ? "open" : "closed");
      const c = L().controls; b.setAttribute("aria-expanded", String(open)); b.setAttribute("aria-label", open ? c.collapse : c.expand); b.dataset.tip = open ? c.collapse : c.expand;
      if (open && fxOn()) animate($("#dock-items"), [{ opacity: 0, transform: "translateX(6px)" }, { opacity: 1, transform: "none" }], { duration: 200, easing: "ease-out" });
    } else if (a === "sheet-close") closeSheet(true);
    else if (a === "sheet") {
      const d = $("#dock"), open = !root.classList.contains("sheet-open"); root.classList.toggle("sheet-open", open); b.setAttribute("aria-expanded", String(open));
      if (open) { if (fxOn()) animate(d, reduced() ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "none" }], { duration: 220, easing: "cubic-bezier(.2,.8,.2,1)" }); const f = $('#dock .seg [aria-checked="true"]') || $("#dock .seg .dk"); if (f) f.focus(); }
    } else if (a === "group") {
      const open = b.getAttribute("aria-expanded") !== "true"; b.setAttribute("aria-expanded", String(open));
      store.set("grp-" + b.dataset.key, open ? "open" : "closed");
      const body = $("#" + b.getAttribute("aria-controls")); body.hidden = !open;
      if (open && fxOn()) animate(body, [{ opacity: 0 }, { opacity: 1 }], { duration: 200 });
      spy();
    } else if (a === "cal-prev" || a === "cal-next" || a === "cal-today") {
      if (a === "cal-today") { S.calMonth = 12; S.calYear = 2026; }
      else { let m = S.calMonth + (a === "cal-next" ? 1 : -1), y = S.calYear; if (m < 1) { m = 12; y--; } if (m > 12) { m = 1; y++; } S.calMonth = m; S.calYear = y; }
      const cal = $("#calendar"), wasOpen = $(".dd", cal).open;
      cal.outerHTML = renderCalendar().replace(' boot"', '"');
      $("#calendar .dd").open = wasOpen;
      const nb = $(`#calendar [data-act="${a}"]`); if (nb && !nb.disabled) nb.focus(); else $('#calendar [data-act="cal-today"]').focus();
    }
  });
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); palette(!$("#pal").open); return; }
    if (e.target.id === "pal-q") {
      const n = S.palItems.length, step = (k) => { S.palIdx = (S.palIdx + k + n) % Math.max(n, 1); drawPal(); };
      if (e.key === "ArrowDown") { e.preventDefault(); step(1); }
      else if (e.key === "ArrowUp") { e.preventDefault(); step(-1); }
      else if (e.key === "Tab") { e.preventDefault(); if (n) step(e.shiftKey ? -1 : 1); } // focus stays in the input
      else if (e.key === "Enter") { e.preventDefault(); runPal(S.palIdx); }
      else if (e.key === "Escape") { e.preventDefault(); palette(false); return; }
    }
    if (e.key === "Escape" && root.classList.contains("sheet-open")) closeSheet(true);
  });
  document.addEventListener("input", (e) => { if (e.target.id === "pal-q") { S.palIdx = 0; drawPal(); } });
  document.addEventListener("close", (e) => { if (e.target.id === "pal") { const b = $(".btn-search"); if (b && document.activeElement === document.body) b.focus(); } }, true);

  /* pointer-following hover light (effects on, fine pointers only); moves the light with transform */
  const fine = matchMedia("(hover: hover) and (pointer: fine)");
  let hlEl = null, raf = 0, px = 0, py = 0;
  document.addEventListener("pointermove", (e) => {
    if (!fine.matches || !fxOn() || reduced()) return;
    const p = e.target.closest && e.target.closest(".panel, .tile"); hlEl = p; px = e.clientX; py = e.clientY;
    if (!p || raf) return;
    raf = requestAnimationFrame(() => { raf = 0; if (!hlEl) return; const r = hlEl.getBoundingClientRect(), i = $(".hl i", hlEl), s = i ? i.offsetWidth / 2 : 0; if (i) i.style.transform = `translate(${(px - r.left - s).toFixed(0)}px, ${(py - r.top - s).toFixed(0)}px)`; });
  }, { passive: true });

  /* popover positioning fallback (browsers without CSS anchor positioning) */
  const anchorCSS = CSS.supports && CSS.supports("position-area: bottom");
  document.addEventListener("toggle", (e) => {
    const pop = e.target; if (!pop.classList || !pop.classList.contains("pop") || e.newState !== "open" || anchorCSS || narrow.matches) return;
    const btn = $(`[popovertarget="${pop.id}"]`); if (!btn) return;
    const r = btn.getBoundingClientRect(), w = pop.offsetWidth, h = pop.offsetHeight;
    let x = Math.min(Math.max(8, r.right - w), innerWidth - w - 8), y = r.bottom + 8;
    if (y + h > innerHeight - 8) y = Math.max(8, r.top - h - 8);
    pop.style.left = x + "px"; pop.style.top = y + "px";
  }, true);

  /* images that may fail offline get a designed box */
  /* the footer's remote image loads only when the footer comes near (native lazy loading starts ~3,000 px early) */
  const lazyIO = "IntersectionObserver" in window ? new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { e.target.src = e.target.dataset.src; lazyIO.unobserve(e.target); } }), { rootMargin: "300px" }) : null;
  function bindFallbacks() {
    $$("img[data-src]").forEach((img) => (lazyIO ? lazyIO.observe(img) : (img.src = img.dataset.src))); $$("img[data-fallback]").forEach((img) => { img.addEventListener("error", () => img.classList.add("failed"), { once: true }); if (img.complete && !img.naturalWidth && img.loading !== "lazy") img.classList.add("failed"); }); }

  /* scroll spy: in document order, the last target whose top has passed the line under the sticky header wins;
     at the top of the page the first one; at the very bottom the last one. Collapsed or hidden targets are skipped. */
  let spyRaf = 0;
  function spy() {
    const items = JUMPS().map(([k]) => [k, document.getElementById(k === "ai" ? "ai" : "g-" + k)]).filter(([, el]) => el && el.getClientRects().length);
    if (!items.length) return;
    const line = narrow.matches ? 24 : 96;
    let cur = items[0][0];
    if (scrollY > 4) items.forEach(([k, el]) => { if (el.getBoundingClientRect().top <= line) cur = k; });
    if (scrollY > 4 && innerHeight + scrollY >= document.documentElement.scrollHeight - 4) cur = items[items.length - 1][0];
    $$("[data-jump]").forEach((a) => { if (a.dataset.jump === cur) a.setAttribute("aria-current", "true"); else a.removeAttribute("aria-current"); });
  }
  addEventListener("scroll", () => { if (!spyRaf) spyRaf = requestAnimationFrame(() => { spyRaf = 0; spy(); }); }, { passive: true });
  addEventListener("resize", () => spy(), { passive: true });

  /* clock: plain text update once a second (no animation) */
  function clockLoop() {
    const k = clockNow(), el = $("#clock");
    if (el) { el.innerHTML = clockHTML(k); el.setAttribute("datetime", `${pad(k.h)}:${pad(k.m)}:${pad(k.s)}`); }
    setTimeout(clockLoop, 1000 - ((performance.now() - T0 + BASE.getMilliseconds()) % 1000));
  }

  addEventListener("offline", () => setState("offline"));
  addEventListener("online", () => { if (S.state === "offline") setState("ok"); });
  matchMedia("(prefers-reduced-motion: reduce)").addEventListener("change", (e) => { if (P.get("reduced") !== "1") root.dataset.reduced = e.matches ? "1" : "0"; });

  /* ---------- 404 page ---------- */
  function render404() {
    const l = L(), x = XL();
    root.lang = S.lang;
    document.title = `404 · ${l.brand}`;
    $("#skip").textContent = l.skip;
    $("#nf").innerHTML = `
      <div class="nf-card panel">
        <div class="nf-head"><img class="on-dark" src="${QD.brandBase}qn-mark.svg" alt="" width="72" height="72"><img class="on-light" src="${QD.brandBase}qn-mark-on-light.svg" alt="" width="72" height="72">
          <span class="nf-code" aria-hidden="true">${roll("404")}</span></div>
        <p class="nf-st"><span class="svc-st st-down">${glyph("down")}<span>${esc(x.e404)}</span></span><code class="nf-path">GET ${esc(location.pathname)}</code></p>
        <h1>${esc(l.notFound.title)}</h1><p class="nf-b">${esc(l.notFound.body)}</p>
        <div class="nf-may">${maySVG().replace("M39 38.2q2.5 2.6 5 0", "M39 40q2.5 -2.6 5 0")}</div>
        <div class="nf-act"><a class="btn btn-gold" href="./${S.lang === "en" ? "?lang=en" : ""}">${ic("home")}${esc(x.home)}</a>
          <button class="btn btn-lang" type="button" data-act="lang404" lang="${S.lang === "vi" ? "en" : "vi"}">${ic("globe")}<span>${esc(l.controls.lang)}</span></button></div>
        <ul class="nf-links">${SVC.slice(0, 6).map((s) => `<li>${ext(s.url, `<img src="${iconSrc(s.icon)}" alt="" width="20" height="20">${esc(l.services.items[s.id][0])}`, "lk press")}</li>`).join("")}</ul>
      </div>`;
    if (!$("#i-info")) document.body.insertAdjacentHTML("afterbegin", sprite());
  }

  /* ---------- boot ---------- */
  const isHome = document.body.dataset.page === "home";
  root.dataset.sky = SKY;
  if (!isHome) {
    render404();
    document.addEventListener("click", (e) => { if (e.target.closest('[data-act="lang404"]')) { S.lang = S.lang === "vi" ? "en" : "vi"; store.set("lang", S.lang); render404(); } });
    if (P.get("entrance") !== "0" && fxOn()) animate($(".nf-card"), reduced() ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "none" }], { duration: 360, easing: "cubic-bezier(.2,.8,.2,1)" });
    return;
  }
  root.dataset.svc = MODE;
  favicon(root.dataset.theme); $('meta[name="theme-color"]').content = root.dataset.theme === "dark" ? "#0E0D0B" : "#F1ECE3";
  S.state = STATES.includes(P.get("state")) ? P.get("state") : "ok";
  renderAll();
  clockLoop(); armIdle();
  if (P.get("entrance") !== "0") entrance();

  window.demo = {
    entrance: () => entrance(),
    press: () => {
      const el = $('[data-demo="press"]'); if (!el || !fxOn()) return Promise.resolve();
      if (reduced()) return animate(el, [{ opacity: 1 }, { opacity: 0.72 }, { opacity: 1 }], { duration: 320 });
      el.classList.add("pressing");
      return Promise.all([
        animate(el, [{ transform: "scale(1)" }, { transform: "scale(.965)", offset: 0.3 }, { transform: "scale(1)" }], { duration: 520, easing: SPRING }),
        animate(el, [{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 0 }], { duration: 520, pseudoElement: "::after" }),
      ]).then(() => el.classList.remove("pressing"));
    },
    setTheme: (v) => setTheme(v === "dark" ? "dark" : v === "light" ? "light" : "auto"),
    tick: () => tick(),
    palette: (open) => palette(open !== false),
    effects: (on) => setFx(on !== false),
    setState: (name) => setState(name),
    idle: (on) => setIdle(on !== false),
  };
})();
