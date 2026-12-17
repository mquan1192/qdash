/* QHome mockup H2 "Bản tin buổi sáng" (Morning paper). Plain ES, no framework, no build.
   Every visible string comes from ../shared/data.js (window.QD) except the H2-only labels in LOC below,
   which are proposed for shared/data.js. Implements the demo contract in ../README.md. */
(() => {
  "use strict";
  const QD = window.QD, C = QD.common, IC = QD.iconBase, BR = QD.brandBase;
  const html = document.documentElement;
  const q = new URLSearchParams(location.search);
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const store = {
    get(k) { try { return localStorage.getItem("qh2." + k); } catch (e) { return null; } },
    set(k, v) { try { localStorage.setItem("qh2." + k, v); } catch (e) { /* storage blocked: keep in memory */ } },
  };
  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  // Template with escaped text and trusted HTML values: tpl("Còn {n} ngày", {n: "<b>51</b>"}).
  const tpl = (str, vars) => String(str).split(/(\{\w+\})/).map((p) => {
    const m = p.match(/^\{(\w+)\}$/);
    return m && vars && m[1] in vars ? vars[m[1]] : esc(p);
  }).join("");
  const raf2 = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  const settle = async (el) => {
    await raf2();
    const list = (el ? el.getAnimations({ subtree: true }) : document.getAnimations());
    await Promise.all(list.map((a) => a.finished.catch(() => {})));
  };
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));

  /* H2-only strings (vi reference, en complete). Proposed addition to shared/data.js. */
  const LOC = {
    vi: {
      upcoming: "Sắp tới", dayDetail: "Chi tiết ngày", good: "Hợp", bad: "Kỵ", close: "Đóng",
      hideHint: "Ẩn lời nhắc", home: "Về trang chủ", correction: "Đính chính",
      units: { usd: "đ", sjc: "tr", petrol: "đ/lít" },
      releaseNotes: "Ghi chú phát hành", noResults: "Không có kết quả phù hợp",
      palHelp: ["chọn", "mở", "đóng"], hourly: "Khả năng mưa 12 giờ tới",
      windy: "Bản đồ mưa Windy · ECMWF", windyNote: "Bản đồ tải khi có mạng",
      donateNote: "Quét mã để mời admin một ly", jump: "Đi tới mục", status: "Tình trạng",
      seal: ["Hoàng", "đạo"], days: "ngày", clock: "Giờ TP.HCM", cal: "Lịch", dock: "Điều khiển nhanh",
      about: {
        hero: "Ngày dương, ngày âm và can chi theo giờ TP.HCM. Ngày hoàng đạo, hắc đạo và việc hợp, kỵ lấy từ QMystic.",
        prices: "Giá USD bán tiền mặt của Vietcombank, vàng miếng SJC do PNJ niêm yết và xăng E10 RON 95-V của Petrolimex Vùng 1. Số liệu tự làm mới; số cũ được gắn nhãn kèm tuổi.",
        ticker: "Vàng, dầu thô, chỉ số USD và Bitcoin từ TradingView. Giá trị trong bản mẫu chỉ để minh hoạ.",
        domestic: "Tiêu đề mới nhất của VnExpress, máy chủ QHome lấy về rồi hiển thị trực tiếp, không qua iframe.",
        world: "Tiêu đề thế giới từ Google News, cập nhật cùng lúc với tin trong nước.",
        rain: "Khả năng mưa ở TP.HCM trong 6 giờ tới và 3 ngày, kèm bản đồ mưa Windy theo mô hình ECMWF.",
        cal: "Lịch tháng có ngày âm dưới mỗi ngày dương. Chấm vàng là ngày hoàng đạo; mùng 1 âm lịch ghi rõ tháng.",
        ai: "Lối tắt tới các trợ lý AI cả nhà hay dùng.",
        brokers: "Vào nhanh bảng giá và đặt lệnh ở các công ty chứng khoán.",
        duDinh: "Video mới nhất của kênh YouTube Đu đỉnh. Chấm sáng nhấp nháy một lần khi có video mới.",
        apps: "Ứng dụng tự lưu trữ của QHome. Chấm cho biết tình trạng: tròn đặc là đang hoạt động, vòng tròn là chậm, hình vuông là ngừng.",
      },
    },
    en: {
      upcoming: "Coming up", dayDetail: "Day details", good: "Good for", bad: "Avoid", close: "Close",
      hideHint: "Hide tip", home: "Back to home", correction: "Correction",
      units: { usd: "VND", sjc: "m", petrol: "VND/l" },
      releaseNotes: "Release notes", noResults: "No matching results",
      palHelp: ["select", "open", "close"], hourly: "Chance of rain, next 12 hours",
      windy: "Windy rain map · ECMWF", windyNote: "The map loads when online",
      donateNote: "Scan the code to buy the admin a drink", jump: "Go to section", status: "Status",
      seal: ["Auspicious", "day"], days: "days", clock: "Ho Chi Minh City time", cal: "Calendar", dock: "Quick controls",
      about: {
        hero: "Solar and lunar date and the sexagenary (can chi) day in Ho Chi Minh City time. Auspicious days and what they suit come from QMystic.",
        prices: "Vietcombank's cash USD sell rate, SJC gold bars as listed by PNJ, and Petrolimex Region 1 E10 RON 95-V petrol. Figures refresh on their own; stale figures are labelled with their age.",
        ticker: "Gold, crude oil, the USD index and Bitcoin from TradingView. Values in this mockup are illustrative.",
        domestic: "Latest VnExpress headlines, fetched by the QHome server and shown natively, not in an iframe.",
        world: "World headlines from Google News, refreshed together with the Vietnam news.",
        rain: "Chance of rain in Ho Chi Minh City for the next 6 hours and 3 days, with the Windy rain map (ECMWF model).",
        cal: "Month calendar with the lunar date under each solar date. A gold dot marks an auspicious day; the first of a lunar month shows its month.",
        ai: "Shortcuts to the AI assistants the family uses.",
        brokers: "Quick access to the brokers' price boards and orders.",
        duDinh: "Latest video of the Đu đỉnh YouTube channel. The dot pulses once when a new video appears.",
        apps: "QHome's self-hosted apps. The dot shows status: a filled circle is up, a ring is slow, a square is down.",
      },
    },
  };

  /* ---------- state ---------- */
  const STATES = ["ok", "loading", "stale", "error", "empty", "offline"];
  const pLang = q.get("lang");
  const S = {
    lang: pLang === "en" || pLang === "vi" ? pLang : (store.get("lang") === "en" ? "en" : "vi"),
    themeMode: ["light", "dark", "auto"].includes(q.get("theme")) ? q.get("theme") : (store.get("theme") || "auto"),
    fx: (q.get("fx") || store.get("fx") || "on") !== "off",
    may: store.get("may") !== "off",
    reducedParam: q.get("reduced") === "1",
    state: STATES.includes(q.get("state")) ? q.get("state") : "ok",
    base: Date.parse(q.get("now") || C.now) || Date.parse(C.now),
    t0: performance.now(),
    sky: q.get("sky") || "auto",
    usd: { ...C.prices.usd },
    updated: C.prices.updated,
    month: 12,
    idle: false,
  };
  const mqReduce = matchMedia("(prefers-reduced-motion: reduce)");
  const L = () => QD[S.lang];
  const X = () => LOC[S.lang];
  const fmt = (n, d) => QD.fmt(S.lang, n, d);

  /* ---------- time (always Ho Chi Minh City, UTC+7) ---------- */
  const nowMs = () => S.base + (performance.now() - S.t0);
  const ict = (ms) => { const d = new Date(ms + 7 * 36e5); return { h: d.getUTCHours(), m: d.getUTCMinutes(), s: d.getUTCSeconds() }; };
  const hm = (s) => { const [h, m] = s.split(":").map(Number); return h * 60 + m; };
  const minNow = () => { const x = ict(nowMs()); return x.h * 60 + x.m + x.s / 60; };
  const pad = (n) => String(n).padStart(2, "0");
  const clock = (sec) => { const x = ict(nowMs()); return `${pad(x.h)}:${pad(x.m)}` + (sec ? `:${pad(x.s)}` : ""); };
  const autoTheme = () => { const m = minNow(); return m < hm(C.sun.rise) || m >= hm(C.sun.set) ? "dark" : "light"; };
  function skyNow() {
    if (S.sky !== "auto") return S.sky;
    const m = minNow(), r = hm(C.sun.rise), s = hm(C.sun.set);
    if (m >= r - 40 && m < r + 45) return "dawn";
    if (m >= r + 45 && m < s - 60) return "day";
    if (m >= s - 60 && m < s) return "golden";
    if (m >= s && m < s + 50) return "dusk";
    return "night";
  }
  function greetKey() {
    const h = ict(nowMs()).h;
    if (h >= 4 && h < 6) return "dawn";
    if (h >= 6 && h < 11) return "morning";
    if (h >= 11 && h < 13) return "noon";
    if (h >= 13 && h < 18) return "afternoon";
    if (h >= 18 && h < 22) return "evening";
    return "night";
  }
  const motion = () => (!S.fx ? "off" : (S.reducedParam || mqReduce.matches) ? "reduced" : "full");
  function applyMotion() { html.dataset.motion = motion(); }

  /* ---------- icons (one inline set, 24 grid, 1.75 stroke) ---------- */
  const P = {
    search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4 4"/>',
    sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4"/>',
    moon: '<path d="M19.5 14.5A7.5 7.5 0 1 1 9.5 4.5a6 6 0 0 0 10 10z"/>',
    auto: '<circle cx="12" cy="12" r="8"/><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor" stroke="none"/>',
    fx: '<path d="M10 3.5 11.6 8 16 9.6 11.6 11.2 10 15.7 8.4 11.2 4 9.6 8.4 8z"/><path d="M17.5 14v5M15 16.5h5"/>',
    cloud: '<path d="M7.5 18.5h9.5a4 4 0 0 0 .4-8 5.5 5.5 0 0 0-10.6 1.2A3.4 3.4 0 0 0 7.5 18.5z"/>',
    refresh: '<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3"/><path d="M19.5 4.5v4h-4"/>',
    up: '<path d="M12 19V5M6.5 10.5 12 5l5.5 5.5"/>',
    beer: '<path d="M5.5 8.5h9V19a1.5 1.5 0 0 1-1.5 1.5H7A1.5 1.5 0 0 1 5.5 19z"/><path d="M14.5 11h2a2 2 0 0 1 2 2v2.5a2 2 0 0 1-2 2h-2"/><path d="M5.5 8.5a2.4 2.4 0 0 1 2.3-3.1 2.8 2.8 0 0 1 4.6-.3 2.3 2.3 0 0 1 2.1 3.4"/><path d="M8.5 12v5.5M11.5 12v5.5"/>',
    chev: '<path d="m6.5 9.5 5.5 5.5 5.5-5.5"/>',
    left: '<path d="m14.5 6-6 6 6 6"/>',
    right: '<path d="m9.5 6 6 6-6 6"/>',
    info: '<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/><circle cx="12" cy="7.8" r=".6" fill="currentColor"/>',
    close: '<path d="m6.5 6.5 11 11M17.5 6.5l-11 11"/>',
    ext: '<path d="M13.5 5.5h5v5M18.5 5.5l-7.5 7.5M17.5 14v4a1 1 0 0 1-1 1h-10a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1h4"/>',
    off: '<path d="M3.5 3.5l17 17M8.5 16.5a5 5 0 0 1 7 0M5 12.8a10 10 0 0 1 3.6-2.4M12 19.5h.01M19 12.8a10 10 0 0 0-5.1-2.8M2 9.2a14.5 14.5 0 0 1 4.2-2.7M22 9.2A14.5 14.5 0 0 0 10.5 5.6"/>',
    warn: '<path d="M12 4 21 19.5H3z"/><path d="M12 10v4.5"/><circle cx="12" cy="17" r=".6" fill="currentColor"/>',
    collapse: '<path d="m9.5 6 6 6-6 6"/>',
    star: '<path d="M12 3.5 13.9 9.6 20.5 9.8 15.2 13.6 17.2 20 12 16.1 6.8 20 8.8 13.6 3.5 9.8 10.1 9.6z"/>',
  };
  const ico = (n, cls = "") => `<svg class="ico ${cls}" viewBox="0 0 24 24" aria-hidden="true" focusable="false">${P[n]}</svg>`;
  const tri = (dir) => `<svg class="tri" viewBox="0 0 10 10" aria-hidden="true"><path d="${dir > 0 ? "M5 1.5 9 8.5H1z" : "M5 8.5 1 1.5h8z"}"/></svg>`;

  /* ---------- about popovers (A16): button + solid popover, tap and keyboard ---------- */
  let pops = [];
  function about(id, name, body) {
    pops.push(`<div class="pop" id="pop-${id}" popover role="dialog" aria-labelledby="pop-${id}-h">
      <p class="pop__h" id="pop-${id}-h">${esc(name)}</p>${body}
      <button class="pop__x" type="button" popovertarget="pop-${id}" popovertargetaction="hide" aria-label="${esc(X().close)}">${ico("close")}</button></div>`);
    return `<button class="about" type="button" popovertarget="pop-${id}" aria-label="${esc(QD.t(L().controls.about, { x: name }))}">${ico("info")}</button>`;
  }

  /* ---------- section head (A15: collapsible groups) ---------- */
  function secHead(id, title, meta = "", collapsible = true) {
    const label = collapsible
      ? `<button class="sec__toggle" type="button" aria-expanded="true" aria-controls="${id}-body">${esc(title)}${ico("chev", "chev")}</button>`
      : esc(title);
    return `<div class="sec__head"><h2 class="sec__title" id="${id}-h">${label}</h2><div class="sec__meta">${meta}</div></div>`;
  }

  /* ---------- icon helpers ---------- */
  const isMono = (f) => /openai|grok/.test(f);
  function appIcon(file, alt = "") {
    if (/qn-mark-flat/.test(file)) {
      return `<img class="th-light" src="${BR}qn-mark-flat-on-light.svg" alt="${esc(alt)}" width="28" height="28">` +
        `<img class="th-dark" src="${BR}qn-mark-small.svg" alt="${esc(alt)}" width="28" height="28">`;
    }
    const still = /navidrome/.test(file) ? ` data-still="${IC + file}"` : "";
    const src = still ? "data:image/gif;base64,R0lGODlhAQABAAAAACw=" : IC + file;
    return `<img${still} class="${isMono(file) ? "mono" : ""}" src="${src}" alt="${esc(alt)}" width="28" height="28" decoding="async">`;
  }
  // shared/icons/navidrome.svg spins forever (SMIL); strip the loop so no icon animates without interaction.
  function stillIcons() {
    $$("img[data-still]").forEach(async (img) => {
      try {
        const txt = await (await fetch(img.dataset.still)).text();
        img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(txt.replace(/<animateTransform[\s\S]*?\/>/g, ""));
      } catch (e) { img.src = img.dataset.still; }
    });
  }

  /* ---------- top bar: jump links, search, services chip, language ---------- */
  const JUMPS = [["apps", "apps"], ["overview", "overview"], ["markets", "markets"], ["news", "news"], ["ai", "ai"]];
  const jumpLabel = (k) => (k === "news" ? L().jumpNews : L().groups[k]);
  function upCount() { return C.services.length; }
  function chipLabel() {
    const l = L(), names = C.services.map((s) => `${l.services.items[s.id][0]}: ${l.services.up}`).join(", ");
    return `${QD.t(l.services.summary, { up: upCount(), all: C.services.length })}. ${names}`;
  }
  function renderTop() {
    const l = L();
    $("#skip").textContent = l.skip;
    $("#topbar").innerHTML = `<div class="topbar__in">
      <a class="topbar__mark" href="#top" aria-label="${esc(l.brand)}" tabindex="-1"><img src="${BR}qn-mark-small.svg" alt="" width="22" height="22"></a>
      <nav class="jump" aria-label="${esc(X().jump)}">${JUMPS.map(([id, k]) => `<a href="#${id}" data-jump="${id}">${esc(jumpLabel(k))}</a>`).join("")}</nav>
      <div class="topbar__tools">
        <button class="tb-search" type="button" data-act="palette" aria-keyshortcuts="Control+K Meta+K">${ico("search")}<span class="tb-search__t">${esc(l.controls.search)}</span><kbd class="kbd">Ctrl K</kbd></button>
        <a class="chip" href="#apps" data-act="apps" aria-label="${esc(chipLabel())}" title="${esc(chipLabel())}"><span class="dot dot--up" aria-hidden="true"></span><span class="chip__long">${esc(QD.t(l.services.summary, { up: upCount(), all: C.services.length }))}</span><span class="chip__short" aria-hidden="true">${upCount()}/${C.services.length}</span></a>
        <button class="lang" type="button" data-act="lang" aria-label="${esc(l.controls.lang)}" lang="${S.lang === "vi" ? "en" : "vi"}">${esc(l.controls.langCode)}</button>
      </div></div>`;
  }

  /* ---------- masthead: ears, lockup, double rule with a year-end star ---------- */
  function sunArc() {
    const m = minNow(), r = hm(C.sun.rise), s = hm(C.sun.set);
    const day = m >= r && m < s;
    const f = day ? (m - r) / (s - r) : ((m - s + 1440) % 1440) / (1440 - (s - r));
    const cx = 60, cy = 46, R = 40, a = Math.PI * (1 - f);
    const x = cx + R * Math.cos(a), y = cy - R * Math.sin(a) * (day ? 1 : 0.55);
    const track = day ? `M20 46 A40 40 0 0 1 100 46` : `M20 46 A40 22 0 0 1 100 46`;
    const done = day ? `M20 46 A40 40 0 0 1 ${x.toFixed(1)} ${y.toFixed(1)}` : `M20 46 A40 22 0 0 1 ${x.toFixed(1)} ${y.toFixed(1)}`;
    const body = day
      ? `<circle class="arc__sun-glow" cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="8"/><circle class="arc__sun" cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="4.5"/>`
      : `<circle class="arc__moon" cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="5"/><path class="arc__moon-dark" d="M${(x - 0.6).toFixed(1)} ${(y - 5).toFixed(1)}a5 5 0 0 0 0 10a2.6 5 0 0 1 0-10z"/>`;
    return `<svg class="arc" viewBox="0 0 120 54" aria-hidden="true"><path class="arc__track" d="${track}"/><path class="arc__done" d="${done}"/><path class="arc__hz" d="M8 46h104"/>${body}</svg>`;
  }
  function nextSunEvent() {
    const w = L().weather, m = minNow();
    if (m < hm(C.sun.rise)) return QD.t(w.sunrise, { t: C.sun.rise });
    if (m < hm(C.sun.set)) return QD.t(w.sunset, { t: C.sun.set });
    return QD.t(w.sunriseTomorrow, { t: C.sun.riseTomorrow });
  }
  function renderMast() {
    const l = L(), x = X();
    $("#masthead").innerHTML = `<div class="mast">
      <div class="ear ear--l">
        <p class="ear__clock" aria-label="${esc(x.clock)}"><time id="clock" class="num">${clock(true)}</time></p>
        <p class="ear__sub">${esc(l.weather.city)} · ${esc(nextSunEvent())}</p>
      </div>
      <h1 class="mast__brand"><a href="#top" id="top" aria-label="${esc(l.brand)}">
        <img class="th-light" src="${BR}qn-home-on-light.svg" alt="${esc(l.brand)}" width="232" height="58">
        <img class="th-dark" src="${BR}qn-home.svg" alt="${esc(l.brand)}" width="232" height="58"></a></h1>
      <div class="ear ear--r">
        <div class="seal" aria-hidden="true"><span>${esc(x.seal[0])}</span><span>${esc(x.seal[1])}</span></div>
        <p class="ear__sub ear__sub--r">${esc(l.today.lunarShort)}<br>${esc(l.today.year)}</p>
      </div>
    </div>
    <div class="rule2" aria-hidden="true"><span class="rule2__star">${ico("star")}</span></div>`;
  }

  /* ---------- apps: desktop side rail / phone strip near the top ---------- */
  function renderApps() {
    const l = L(), x = X();
    const items = C.services.map((s, i) => {
      const [name, sub] = l.services.items[s.id];
      const host = s.url.replace(/^https:\/\//, "").replace(/\/$/, "");
      const ab = about("app-" + s.id, name, `<p>${esc(sub)}</p><p class="pop__status"><span class="dot dot--up" aria-hidden="true"></span>${esc(l.services.up)} · <span class="num">${fmt(s.ms)} ms</span></p><p class="pop__src">${esc(host)}</p>`);
      return `<li class="app"${i === 0 ? ' data-demo="press"' : ""} style="--app:${s.color}">
        <a class="app__link lit" href="${esc(s.url)}" aria-describedby="st-${s.id}">
          <span class="app__icon">${appIcon(s.icon)}<span class="dot dot--up app__dot" aria-hidden="true"></span></span>
          <span class="app__txt"><span class="app__name">${esc(name)}</span><span class="app__sub">${esc(sub)}</span></span>
          <span class="sr-only" id="st-${s.id}">${esc(x.status)}: ${esc(l.services.up)}</span>
        </a>${ab}</li>`;
    }).join("");
    $("#apps").innerHTML = `<div class="rail__box">
      <div class="rail__head"><h2 class="rail__title" id="apps-h">${esc(l.groups.apps)}</h2>
        <span class="rail__count num"><span class="dot dot--up" aria-hidden="true"></span>${upCount()}/${C.services.length}</span>${about("apps", l.groups.apps, `<p>${esc(x.about.apps)}</p>`)}</div>
      <ul class="apps" role="list">${items}</ul></div>`;
  }

  /* ---------- overview: headline date, dateline, weather, countdown, calendar ---------- */
  function lunarOf(y, m, d) { // month starts (1st of lunar month), Oct 2026 – Feb 2027
    const starts = [[Date.UTC(2026, 9, 10), 9], [Date.UTC(2026, 10, 9), 10], [Date.UTC(2026, 11, 9), 11], [Date.UTC(2027, 0, 8), 12], [Date.UTC(2027, 1, 6), 1]];
    const t = Date.UTC(y, m - 1, d);
    let cur = starts[0];
    for (const s of starts) if (t >= s[0]) cur = s;
    const day = Math.round((t - cur[0]) / 864e5) + 1;
    return day === 1 ? `1/${cur[1]}` : String(day);
  }
  function monthGrid(month) {
    if (month === 12) return C.calendar.grid;
    const y = month === 1 ? 2027 : 2026, m0 = month - 1;
    const first = new Date(Date.UTC(y, m0, 1)), start = Date.UTC(y, m0, 1 - first.getUTCDay());
    return Array.from({ length: 42 }, (_, i) => {
      const dt = new Date(start + i * 864e5), yy = dt.getUTCFullYear(), mm = dt.getUTCMonth() + 1, dd = dt.getUTCDate();
      return { y: yy, m: mm, d: dd, lunar: lunarOf(yy, mm, dd), inMonth: mm === month, today: false, holiday: mm === 1 && dd === 1 ? "tet-duong-lich" : (mm === 2 && dd === 6 ? "tet" : null), goodDay: false };
    });
  }
  function monthTitle(month) {
    if (month === 12) return L().monthTitle;
    const y = month === 1 ? 2027 : 2026;
    return S.lang === "vi" ? `Tháng ${month}, ${y}` : new Intl.DateTimeFormat("en-GB", { month: "long", year: "numeric", timeZone: "UTC" }).format(Date.UTC(y, month - 1, 1));
  }
  function calTable() {
    const l = L(), g = monthGrid(S.month);
    const head = l.weekdaysShort.map((w, i) => `<th scope="col"${i === 0 ? ' class="sun"' : ""}>${esc(w)}</th>`).join("");
    let rows = "";
    for (let r = 0; r < 6; r++) {
      rows += "<tr>" + g.slice(r * 7, r * 7 + 7).map((c, i) => {
        const cls = ["c", c.inMonth ? "" : "out", c.today ? "today" : "", c.goodDay ? "good" : "", c.lunar.includes("/") ? "l1" : "", c.holiday ? "hol" : "", i === 0 ? "sun" : ""].filter(Boolean).join(" ");
        return `<td class="${cls}"${c.today ? ' aria-current="date"' : ""}><span class="c__d num">${c.d}</span><span class="c__l num">${esc(c.lunar)}</span></td>`;
      }).join("") + "</tr>";
    }
    return `<table class="cal__grid"><caption class="sr-only">${esc(monthTitle(S.month))}</caption><thead><tr>${head}</tr></thead><tbody>${rows}</tbody></table>`;
  }
  function renderCal() {
    const box = $("#cal");
    if (!box) return;
    $(".cal__month", box).textContent = monthTitle(S.month);
    $(".cal__body", box).innerHTML = calTable();
    $('[data-act="cal-prev"]', box).disabled = S.month === 11;
    $('[data-act="cal-next"]', box).disabled = S.month === 1;
    $('[data-act="cal-today"]', box).setAttribute("aria-pressed", String(S.month === 12));
  }
  function renderOverview() {
    const l = L(), x = X(), td = l.today, w = l.weather, wd = C.weather;
    const dm = l.dateLong.match(/^(.*?),\s*(\d+)\s+(.*)$/) || [null, l.dateLong, "", ""];
    const [ , weekday, dayNum, rest] = dm;
    const events = td.events.map((e, i) => `<li class="ev${i === td.events.length - 1 ? " ev--tet" : ""}">
        <span class="ev__top" aria-hidden="true"><span class="ev__n num">${e.days}</span><span class="ev__u">${esc(x.days)}</span></span>
        <span class="ev__name">${esc(e.name)} <span class="ev__date num">· ${esc(e.date)}</span></span>
        <span class="sr-only">${esc(QD.t(td.countdown, { n: e.days }))}</span></li>`).join("");
    const aqiDot = `<span class="aqi-dot" aria-hidden="true"></span>`;
    $("#overview").innerHTML = `<h2 class="sr-only" id="overview-h">${esc(l.groups.overview)}</h2>
    <div class="hero">
      <div class="hero__main">
        <div class="hero__kick"><p class="kicker" id="greet">${esc(l.greeting[greetKey()])}</p>${about("hero", td.title, `<p>${esc(x.about.hero)}</p><p class="pop__src">${esc(td.source)}</p>`)}</div>
        <p class="headdate"><span class="headdate__n num" aria-hidden="true">${esc(dayNum)}</span><span class="headdate__t"><span class="headdate__wd">${esc(weekday)}</span><span class="headdate__rest">${esc(rest)}</span></span><span class="sr-only">${esc(l.dateLong)}</span></p>
        <p class="dateline"><span class="dateline__lunar">${esc(td.lunar)}</span><span class="sep" aria-hidden="true">·</span><span>${esc(td.year)}</span><span class="stamp">${esc(td.dayKind)}</span></p>
        <p class="dateline dateline--sub">${esc(td.canchi)}</p>
        <details class="daydet"><summary>${esc(x.dayDetail)}${ico("chev", "chev")}</summary>
          <dl class="daydet__list">
            <div><dt>${esc(x.good)}</dt><dd>${td.good.map((g) => `<span class="tag">${esc(g)}</span>`).join("")}<span class="tag tag--more">${esc(td.goodMore)}</span></dd></div>
            <div><dt>${esc(x.bad)}</dt><dd>${esc(td.bad)}</dd></div>
            <div class="wide"><dd>${esc(td.truc)}</dd></div>
            <div class="wide"><dd>${esc(td.directions)}</dd></div>
            <div class="wide"><dd>${esc(td.element)}</dd></div>
            <div class="wide"><dd>${esc(td.tomorrow)}</dd></div>
          </dl><p class="daydet__src">${esc(td.source)}</p></details>
        <div class="wx" id="wx">
          ${sunArc()}
          <p class="wx__line"><span class="wx__temp num">${wd.tempC}°</span>
            <span class="wx__bits"><span class="wx__l"><span class="wx__city">${esc(w.city)}</span><span class="wx__city">${esc(w.sky)}</span></span>
            <span class="wx__l"><span>${esc(QD.t(w.feels, { t: wd.feelsC }))}</span><span>${esc(QD.t(w.humidity, { h: wd.humidity }))}</span><span>${esc(QD.t(w.wind, { w: wd.windKmh }))}</span><span class="wx__aqi">${aqiDot}${esc(QD.t(w.aqi, { a: wd.aqi }))}</span></span>
            <span class="wx__l"><span>${esc(nextSunEvent())}</span><span>${esc(w.moon)}</span><span>${esc(w.season)}</span></span></span></p>
          <div class="may" id="may"></div>
        </div>
        <div class="upc"><p class="upc__h">${esc(x.upcoming)}</p><ol class="evs" role="list">${events}</ol></div>
      </div>
      <div class="box cal" id="cal">
        <div class="box__head"><h3 class="box__title">${esc(x.cal)}</h3>${about("cal", x.cal, `<p>${esc(x.about.cal)}</p>`)}</div>
        <div class="cal__bar">
          <button class="ibtn" type="button" data-act="cal-prev" aria-label="${esc(td.prevMonth)}">${ico("left")}</button>
          <p class="cal__month" aria-live="polite"></p>
          <button class="ibtn" type="button" data-act="cal-next" aria-label="${esc(td.nextMonth)}">${ico("right")}</button>
        </div>
        <div class="cal__body"></div>
        <div class="cal__foot"><span class="legend"><span class="gdot" aria-hidden="true"></span>${esc(td.dayKind)}</span>
          <button class="tbtn" type="button" data-act="cal-today">${esc(td.todayBtn)}</button>
          <a class="tlink" href="https://qhome.cloud/khk/">${esc(td.openCalendar)}${ico("ext")}</a></div>
      </div>
    </div>`;
    renderCal();
  }

  /* ---------- markets: key numbers (designed states), ticker strip, brokers, Đu đỉnh ---------- */
  function priceCols() {
    const l = L(), p = C.prices, pr = l.prices, u = X().units, k = S.usd;
    const ch = (v, unit, base) => v === 0
      ? `<span class="chg chg--flat">${esc(pr.unchanged)}</span>`
      : `<span class="chg ${v > 0 ? "chg--up" : "chg--down"}">${tri(v)}<span class="num" data-chg>${fmt(Math.abs(v))}</span>&nbsp;${esc(unit)}${base ? ` <span class="chg__base">${esc(base)}</span>` : ""}</span>`;
    const col = (key, label, sell, digits, unit, buy, change, note, src, base) => `<div class="kn">
        <p class="kn__label"><span class="sk">${esc(label)}</span>${buy != null ? `<span class="kn__side sk">${esc(pr.sell)}</span>` : ""}</p>
        <p class="kn__big"><span class="kn__v num sk"${key === "usd" ? ' data-demo="number" id="usd-sell"' : ""}>${fmt(sell, digits)}</span><span class="kn__unit sk">${esc(unit)}</span></p>
        <p class="kn__buy sk${buy == null ? " kn__buy--none" : ""}">${buy != null ? `${esc(pr.buy)} <span class="num">${fmt(buy, digits)}</span>` : "&nbsp;"}</p>
        <p class="kn__chg sk">${change}</p>
        <p class="kn__note sk"><a href="${esc(src)}" rel="noopener" target="_blank">${esc(note)}</a></p></div>`;
    return col("usd", pr.usd, k.sell, 0, u.usd, k.buy, ch(k.change, u.usd, pr.vsStart), pr.usdNote, C.links.usdSrc) +
      col("sjc", pr.sjc, p.sjc.sell, 1, u.sjc, p.sjc.buy, ch(p.sjc.change, u.sjc), pr.sjcNote, C.links.sjcSrc) +
      col("petrol", pr.petrol, p.petrol.sell, 0, u.petrol, null, ch(p.petrol.change, u.petrol), QD.t(pr.petrolNote, { d: p.petrol.since }), C.links.petrolSrc);
  }
  function priceState() {
    const l = L(), st = l.states, s = S.state;
    const badge = s === "stale" || s === "offline"
      ? `<span class="badge badge--stale">${ico("warn")}${esc(QD.t(st.staleAge, { n: 12 }))}</span>` : "";
    let over = "";
    if (s === "error") over = `<div class="kp__over" role="alert">${ico("warn", "big")}<p>${esc(st.error)}</p><button class="btn" type="button" data-act="retry">${ico("refresh")}${esc(st.retry)}</button></div>`;
    if (s === "empty") over = `<div class="kp__over"><p class="kp__dash num" aria-hidden="true">—</p><p>${esc(st.empty)}</p></div>`;
    return { badge, over };
  }
  function renderPriceCard() {
    const card = $("#prices");
    if (!card) return;
    const l = L(), { badge, over } = priceState();
    card.dataset.state = S.state;
    card.setAttribute("aria-busy", String(S.state === "loading"));
    $(".kp__badge", card).innerHTML = badge + (S.state === "loading" ? `<span class="badge">${esc(l.states.loading)}</span>` : "");
    $(".kp__cols", card).innerHTML = priceCols();
    $(".kp__over-slot", card).innerHTML = over;
    $(".kp__upd", card).textContent = QD.t(l.prices.updated, { t: S.updated });
    $("#offline").hidden = S.state !== "offline";
    $("#offline").innerHTML = `${ico("off")}<span>${esc(l.states.offline)}</span>`;
  }
  function renderMarkets() {
    const l = L(), x = X(), tk = l.ticker;
    const ticks = C.ticker.map((t) => {
      const d = { XAUUSD: 1, USOIL: 2, DXY: 2, BTCUSD: 0 }[t.sym];
      return `<li class="tk"><span class="tk__name">${esc(tk.names[t.sym])}</span><span class="tk__sym">${t.sym}</span>
        <span class="tk__v num">${fmt(t.v, d)}</span><span class="chg ${t.ch >= 0 ? "chg--up" : "chg--down"}">${tri(t.ch)}<span class="num">${fmt(Math.abs(t.ch), 2)}%</span></span></li>`;
    }).join("");
    const pill = (b) => `<a class="pill lit" href="${esc(b.url)}" rel="noopener" target="_blank"><img src="${IC + b.icon}" alt="" width="22" height="22">${esc(b.name)}</a>`;
    $("#markets").innerHTML = secHead("markets", l.groups.markets) + `<div class="sec__body" id="markets-body">
      <article class="box kp lit" id="prices" data-demo="price-card" aria-labelledby="prices-h">
        <div class="box__head"><h3 class="box__title" id="prices-h">${esc(l.prices.title)}</h3>
          <span class="kp__badge"></span>
          <span class="kp__live"><span class="pulse" id="pulse" aria-hidden="true"></span><span class="kp__upd num"></span></span>
          ${about("prices", l.prices.title, `<p>${esc(x.about.prices)}</p>`)}</div>
        <div class="kp__wrap"><div class="kp__cols"></div><div class="kp__over-slot"></div></div>
      </article>
      <div class="ticker">
        <div class="ticker__head"><p class="ticker__t">${esc(tk.title)}</p><p class="ticker__note">${esc(tk.note)}</p>
          <div class="ticker__end"><a class="tlink" href="${esc(C.links.tradingview)}" rel="noopener" target="_blank">${esc(tk.open)}${ico("ext")}</a>${about("ticker", tk.title, `<p>${esc(x.about.ticker)}</p>`)}</div></div>
        <ul class="tks" role="list">${ticks}</ul>
      </div>
      <div class="mrow">
        <div class="mcell"><div class="mcell__head"><h3 class="mcell__t">${esc(l.brokers.title)}</h3>${about("brokers", l.brokers.title, `<p>${esc(x.about.brokers)}</p>`)}</div>
          <div class="pills">${C.brokers.map(pill).join("")}</div></div>
        <div class="mcell"><div class="mcell__head"><h3 class="mcell__t">${esc(l.duDinh.title)}</h3>${about("dudinh", l.duDinh.title, `<p>${esc(x.about.duDinh)}</p>`)}</div>
          <a class="dd lit" href="${esc(C.duDinh.url)}" rel="noopener" target="_blank"><img src="${IC}youtube.svg" alt="" width="30" height="21"><span class="dd__t">${esc(QD.t(l.duDinh.latest, { n: C.duDinh.daysAgo }))}</span>${ico("ext")}</a></div>
      </div></div>`;
    renderPriceCard();
  }

  /* ---------- news: readable columns + the weather box ---------- */
  function newsCol(id, title, items, src, srcLabel, aboutTxt) {
    const l = L();
    const upd = QD.t(l.news.updated, { t: S.updated });
    const [lead, ...rest] = items;
    return `<article class="col" aria-labelledby="${id}-h">
      <div class="col__head"><h3 class="col__t" id="${id}-h">${esc(title)}</h3>${about(id, title, `<p>${esc(aboutTxt)}</p>`)}</div>
      <p class="col__meta"><span class="num">${esc(upd)}</span><a class="tlink" href="${esc(src)}" rel="noopener" target="_blank">${esc(srcLabel)}${ico("ext")}</a></p>
      <ol class="hl" role="list"><li class="hl__lead"><a href="${esc(src)}" rel="noopener" target="_blank">${esc(lead)}</a></li>
      ${rest.map((h) => `<li><a href="${esc(src)}" rel="noopener" target="_blank">${esc(h)}</a></li>`).join("")}</ol></article>`;
  }
  function renderNews() {
    const l = L(), x = X(), w = l.weather, wd = C.weather;
    const maxP = 30;
    const bars = wd.hourly.map((h) => `<li><span class="bar" style="--p:${Math.min(1, h.p / maxP).toFixed(3)}"></span><span class="bar__p num">${h.p}%</span><span class="bar__h num">${esc(h.h)}</span></li>`).join("");
    const days = wd.days.map((d, i) => `<li><span class="rd__name">${esc(w.days[i])}</span><span class="rd__t num">${d.hi}° <span class="lo">${d.lo}°</span></span><span class="rd__p num">${esc(QD.t(w.rainPct, { p: d.rain }))}</span></li>`).join("");
    $("#news").innerHTML = secHead("news", l.groups.news) + `<div class="sec__body news" id="news-body">
      ${newsCol("nd", l.news.domestic, l.news.domesticItems, C.links.vnexpress, l.news.openVne, x.about.domestic)}
      ${newsCol("nw", l.news.world, l.news.worldItems, C.links.gnews, l.news.openGn, x.about.world)}
      <article class="col col--wx box" aria-labelledby="rain-h">
        <div class="col__head"><h3 class="col__t" id="rain-h">${esc(w.rainTitle)}</h3>${about("rain", w.rainTitle, `<p>${esc(x.about.rain)}</p>`)}</div>
        <p class="rain__sum">${esc(w.rainSummary)}</p>
        <p class="sr-only">${esc(w.srForecast)}</p>
        <ul class="rd" role="list" aria-hidden="true">${days}</ul>
        <p class="rain__cap" aria-hidden="true">${esc(x.hourly)}</p>
        <ol class="bars" role="list" aria-hidden="true">${bars}</ol>
        <a class="windy" href="${esc(C.links.windy)}" rel="noopener" target="_blank">
          <span class="windy__map" aria-hidden="true"><span class="windy__pin"></span></span>
          <span class="windy__cap"><span>${esc(x.windy)}</span><span class="windy__note">${esc(x.windyNote)}</span></span>
          <span class="windy__open">${esc(w.openWindy)}${ico("ext")}</span></a>
      </article></div>`;
  }

  /* ---------- AI ---------- */
  function renderAI() {
    const l = L(), x = X();
    $("#ai").innerHTML = secHead("ai", l.groups.ai, about("ai", l.ai.title, `<p>${esc(x.about.ai)}</p>`)) + `<div class="sec__body" id="ai-body">
      <ul class="ais" role="list">${C.ai.map((a) => `<li><a class="aitile lit" href="${esc(a.url)}" rel="noopener" target="_blank"><span class="aitile__i">${appIcon(a.icon)}</span><span class="aitile__n">${esc(a.name)}</span>${ico("ext")}</a></li>`).join("")}</ul></div>`;
  }

  /* ---------- footer (A9) ---------- */
  function renderFooter() {
    const l = L(), x = X();
    $("#footer").innerHTML = `<div class="colophon__in">
      <img class="th-light colophon__mark" src="${BR}qn-mark-flat-on-light.svg" alt="" width="28" height="28">
      <img class="th-dark colophon__mark" src="${BR}qn-mark-small.svg" alt="" width="28" height="28">
      <p>${esc(l.footer.line)} · <span class="num">${esc(QD.t(l.footer.build, { b: C.version.build }))}</span></p>
      <p class="colophon__links"><a href="${esc(C.links.github)}" rel="noopener" target="_blank">${esc(C.version.app)} · ${esc(x.releaseNotes)}</a>
        <a href="${esc(C.links.github)}" rel="noopener" target="_blank">GitHub</a>
        <button class="tlink tlink--btn" type="button" popovertarget="pop-donate">${ico("beer")}${esc(l.controls.donate)}</button></p></div>`;
  }

  /* ---------- phone section bar (glass) ---------- */
  function renderSecbar() {
    $("#secbar").setAttribute("aria-label", X().jump);
    $("#secbar").innerHTML = `<span class="glass__lens" aria-hidden="true"></span>` +
      JUMPS.map(([id, k]) => `<a class="secbar__a" href="#${id}" data-jump="${id}">${esc(jumpLabel(k))}</a>`).join("");
  }

  /* ---------- floating control dock (glass) ---------- */
  let dockOpen = !matchMedia("(max-width: 719px)").matches && store.get("dock") !== "closed";
  function renderDock() {
    const c = L().controls;
    const b = (act, icon, label, extra = "") => `<button class="dk" type="button" data-act="${act}" aria-label="${esc(label)}" title="${esc(label)}"${extra}>${ico(icon)}</button>`;
    const d = $("#dock");
    d.setAttribute("aria-label", X().dock);
    d.dataset.open = String(dockOpen);
    d.innerHTML = `<span class="glass__lens" aria-hidden="true"></span>
      <button class="dk dk--brand" type="button" data-act="dock" aria-expanded="${dockOpen}" aria-controls="dock-items" aria-label="${esc(dockOpen ? c.collapse : c.expand)}" title="${esc(dockOpen ? c.collapse : c.expand)}">
        <img src="${BR}qn-mark-small.svg" alt="" width="24" height="24" class="th-dark"><img src="${BR}qn-mark-flat-on-light.svg" alt="" width="24" height="24" class="th-light"></button>
      <div class="dock__items" id="dock-items"${dockOpen ? "" : " hidden"}>
        <div class="seg" role="group" aria-label="${esc(c.theme)}">
          ${b("theme-light", "sun", c.light, ` aria-pressed="${S.themeMode === "light"}"`)}
          ${b("theme-dark", "moon", c.dark, ` aria-pressed="${S.themeMode === "dark"}"`)}
          ${b("theme-auto", "auto", c.autoHint, ` aria-pressed="${S.themeMode === "auto"}"`)}
        </div>
        <span class="dock__sep" aria-hidden="true"></span>
        ${b("fx", "fx", c.effects, ` aria-pressed="${S.fx}"`)}
        ${b("may", "cloud", c.may, ` aria-pressed="${S.may}"`)}
        ${b("palette", "search", c.searchHint, ' aria-keyshortcuts="Control+K Meta+K"')}
        ${b("refresh", "refresh", c.refresh)}
        ${b("top", "up", c.top)}
        <button class="dk" type="button" popovertarget="pop-donate" aria-label="${esc(c.donate)}" title="${esc(c.donate)}">${ico("beer")}</button>
      </div>`;
  }
  function donatePop() {
    const c = L().controls, x = X();
    pops.push(`<div class="pop pop--donate" id="pop-donate" popover role="dialog" aria-labelledby="pop-donate-h">
      <p class="pop__h" id="pop-donate-h">${esc(c.donate)}</p>
      <div class="qr"><svg class="qr__ph" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h2v2h-2zM18 14h2v2h-2zM16 16h2v2h-2zM14 18h2v2h-2zM18 18h2v2h-2zM6.5 6.5h1v1h-1zM16.5 6.5h1v1h-1zM6.5 16.5h1v1h-1z"/></svg><img src="${esc(C.links.donateQR)}" alt="${esc(c.donate)}: QR" width="200" height="200" loading="lazy"></div>
      <p class="pop__beer"><img src="${esc(C.links.beer)}" alt="" width="28" height="28" loading="lazy"><span>${esc(x.donateNote)}</span></p>
      <button class="pop__x" type="button" popovertarget="pop-donate" popovertargetaction="hide" aria-label="${esc(x.close)}">${ico("close")}</button></div>`);
  }

  /* ---------- bé Mây (A13) ---------- */
  const MAY_SVG = `<svg viewBox="0 0 72 56" aria-hidden="true" class="may__svg">
    <path class="may__body" d="M18 46h36a12 12 0 0 0 1.6-23.9A16 16 0 0 0 25 20.6 12.7 12.7 0 0 0 18 46z"/>
    <ellipse class="may__eye" cx="30" cy="33" rx="2.1" ry="2.6"/><ellipse class="may__eye" cx="44" cy="33" rx="2.1" ry="2.6"/>
    <circle class="may__blush" cx="25.5" cy="38.5" r="2.6"/><circle class="may__blush" cx="48.5" cy="38.5" r="2.6"/>
    <path class="may__mouth" d="M34.5 38.2q2.5 2.2 5 0"/>
    <path class="may__scarf" d="M17 44.5c11 3.4 27 3.4 38.5 0l.8 3.6c-12 3.6-28.6 3.6-40 0z"/>
    <path class="may__scarf may__tail" d="M47 46.6l4.4 7.4 3.6-1.8-3-6.9z"/></svg>`;
  let mayHint = store.get("mayHint") !== "done";
  function renderMay() {
    const m = $("#may"), l = L(), x = X();
    m.hidden = !S.may;
    m.innerHTML = `<button class="may__btn" type="button" data-act="may-hint" aria-label="${esc(l.controls.may)}" aria-expanded="${mayHint}" aria-controls="may-tip">${MAY_SVG}</button>
      <div class="may__tip" id="may-tip" role="note"${mayHint ? "" : " hidden"}><p>${esc(l.may.hint)}</p>
      <button class="may__x" type="button" data-act="may-dismiss" aria-label="${esc(x.hideHint)}">${ico("close")}</button></div>`;
  }

  /* ---------- command palette (Ctrl/⌘ K), glass ---------- */
  const norm = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
  let palItems = [], palSel = 0;
  function renderPaletteShell() {
    const l = L(), c = l.controls, x = X();
    $("#palette").setAttribute("aria-label", c.search);
    $("#palette").innerHTML = `<span class="glass__lens" aria-hidden="true"></span>
      <div class="pal__in">${ico("search")}<input id="pal-q" type="text" role="combobox" aria-expanded="true" aria-controls="pal-list" aria-autocomplete="list" autocomplete="off" spellcheck="false" placeholder="${esc(c.searchPlaceholder)}" aria-label="${esc(c.search)}"><kbd class="kbd">Esc</kbd></div>
      <div class="pal__list" id="pal-list" role="listbox" aria-label="${esc(c.search)}"></div>
      <p class="pal__foot"><span><kbd class="kbd">↑</kbd><kbd class="kbd">↓</kbd> ${esc(x.palHelp[0])}</span><span><kbd class="kbd">Enter</kbd> ${esc(x.palHelp[1])}</span><span><kbd class="kbd">Esc</kbd> ${esc(x.palHelp[2])}</span></p>`;
  }
  function palData(query) {
    const l = L(), pg = l.palette.groups, qn = norm(query.trim());
    const apps = C.services.map((s) => { const [n, sub] = l.services.items[s.id]; return { g: "apps", label: n, sub, icon: s.icon, run: () => { location.href = s.url; } }; });
    const acts = [
      { g: "actions", label: l.palette.actions[0], icon: "moon", run: () => setThemeMode(html.dataset.theme === "dark" ? "light" : "dark", true) },
      { g: "actions", label: l.palette.actions[1], icon: "fx", run: () => setFx(!S.fx) },
      { g: "actions", label: l.palette.actions[2], icon: "refresh", run: () => refresh() },
      { g: "actions", label: l.palette.actions[3], icon: "lang", run: () => setLang(S.lang === "vi" ? "en" : "vi") },
    ];
    const dates = [{ g: "dates", label: l.palette.dateHit, icon: "star", run: () => jump("overview") }];
    let list = [...apps, ...acts, ...dates].filter((it) => !qn || norm(it.label + " " + (it.sub || "")).includes(qn));
    if (qn) list.push({ g: "web", label: QD.t(l.palette.webHit, { q: query.trim() }), icon: "search", run: () => window.open("https://www.google.com/search?q=" + encodeURIComponent(query.trim()), "_blank", "noopener") });
    return { list, pg };
  }
  function renderPalList() {
    const qv = $("#pal-q").value, { list, pg } = palData(qv);
    palItems = list;
    palSel = Math.min(palSel, Math.max(0, list.length - 1));
    let html2 = "", last = "";
    list.forEach((it, i) => {
      if (it.g !== last) { html2 += `<p class="pal__g" role="presentation">${esc(pg[it.g])}</p>`; last = it.g; }
      const icon = it.g === "apps" ? `<span class="pal__ai">${appIcon(it.icon)}</span>` : `<span class="pal__ai pal__ai--g">${it.icon === "lang" ? `<span class="pal__lang">${esc(L().controls.langCode)}</span>` : ico(it.icon)}</span>`;
      html2 += `<div class="pal__it" role="option" id="po-${i}" aria-selected="${i === palSel}" data-i="${i}">${icon}<span class="pal__t">${esc(it.label)}${it.sub ? `<span class="pal__s">${esc(it.sub)}</span>` : ""}</span></div>`;
    });
    if (!list.length) html2 = `<p class="pal__none">${esc(X().noResults)}</p>`;
    $("#pal-list").innerHTML = html2;
    $("#pal-q").setAttribute("aria-activedescendant", list.length ? `po-${palSel}` : "");
    stillIcons();
  }
  function palMove(d) {
    if (!palItems.length) return;
    palSel = (palSel + d + palItems.length) % palItems.length;
    $$(".pal__it").forEach((el) => el.setAttribute("aria-selected", String(+el.dataset.i === palSel)));
    $("#pal-q").setAttribute("aria-activedescendant", `po-${palSel}`);
    $(`#po-${palSel}`).scrollIntoView({ block: "nearest" });
  }
  let palReturn = null;
  async function palette(open) {
    const dlg = $("#palette");
    if (open && !dlg.open) {
      palReturn = document.activeElement;
      $("#pal-q").value = ""; palSel = 0; renderPalList();
      dlg.showModal();
      $("#pal-q").focus();
    } else if (!open && dlg.open) {
      dlg.close();
    }
    await settle(dlg);
  }

  /* ---------- theme, language, effects ---------- */
  function setThemeMode(mode, animate) {
    S.themeMode = mode; store.set("theme", mode);
    const resolved = mode === "auto" ? autoTheme() : mode;
    const apply = () => { html.dataset.theme = resolved; $$('[data-act^="theme-"]').forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.act === "theme-" + mode))); };
    if (animate && motion() !== "off" && document.startViewTransition && html.dataset.theme !== resolved) {
      const vt = document.startViewTransition(apply);
      return vt.finished.catch(() => {});
    }
    apply();
    return Promise.resolve();
  }
  function setFx(on) {
    S.fx = on; store.set("fx", on ? "on" : "off"); applyMotion();
    $$('[data-act="fx"]').forEach((b) => b.setAttribute("aria-pressed", String(on)));
  }
  function setLang(lang) {
    const go = () => {
      S.lang = lang; store.set("lang", lang);
      const u = new URL(location.href); u.searchParams.set("lang", lang); history.replaceState(null, "", u);
      renderAll();
    };
    if (motion() !== "off" && document.startViewTransition) return document.startViewTransition(go).finished.catch(() => {});
    go(); return Promise.resolve();
  }

  /* ---------- live data: number roll, single pulse ---------- */
  function roll(el, to) {
    const from = el.textContent, m = motion();
    if (from === to) return Promise.resolve();
    if (m === "off") { el.textContent = to; return Promise.resolve(); }
    if (m === "reduced") {
      return el.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 120, easing: "ease-in" }).finished
        .then(() => { el.textContent = to; return el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 180, easing: "ease-out" }).finished; });
    }
    const up = Number(to.replace(/\D/g, "")) >= Number(from.replace(/\D/g, ""));
    el.setAttribute("aria-label", to);
    el.textContent = "";
    const anims = [];
    let k = 0;
    [...to].forEach((ch, i) => {
      const old = from[i];
      if (old === ch || !/\d/.test(ch)) { const s = document.createElement("span"); s.textContent = ch; el.append(s); return; }
      const col = document.createElement("span"); col.className = "roll";
      const strip = document.createElement("span"); strip.className = "roll__strip";
      strip.innerHTML = up ? `<span>${old ?? ""}</span><span>${ch}</span>` : `<span>${ch}</span><span>${old ?? ""}</span>`;
      col.append(strip); el.append(col);
      anims.push(strip.animate(up ? [{ transform: "translateY(0)" }, { transform: "translateY(-50%)" }] : [{ transform: "translateY(-50%)" }, { transform: "translateY(0)" }],
        { duration: 460, delay: k++ * 45, easing: "cubic-bezier(.2,.8,.2,1)", fill: "both" }));
    });
    return Promise.all(anims.map((a) => a.finished)).then(() => { el.textContent = to; el.removeAttribute("aria-label"); });
  }
  function pulseOnce(el) {
    if (!el || motion() === "off") return Promise.resolve();
    const kf = motion() === "full"
      ? [{ transform: "scale(1)", opacity: 0.7 }, { transform: "scale(3.2)", opacity: 0 }]
      : [{ opacity: 0.7 }, { opacity: 0 }];
    return el.animate(kf, { duration: 900, easing: "cubic-bezier(.2,.7,.2,1)" }).finished;
  }
  async function tick() {
    if (S.state !== "ok" && S.state !== "stale") await setState("ok");
    S.usd.sell += 30; S.usd.change += 30; S.updated = clock(false);
    const card = $("#prices"), v = $("#usd-sell");
    $(".kp__upd", card).textContent = QD.t(L().prices.updated, { t: S.updated });
    const chg = $(".kn [data-chg]", card);
    if (chg) chg.textContent = fmt(Math.abs(S.usd.change));
    $("#live").textContent = `${L().prices.usd}: ${fmt(S.usd.sell)}`;
    await Promise.all([roll(v, fmt(S.usd.sell)), pulseOnce($("#pulse"))]);
  }
  async function setState(name) {
    if (!STATES.includes(name)) return;
    S.state = name;
    const card = $("#prices");
    if (motion() !== "off") await card.animate([{ opacity: 1 }, { opacity: 0.55 }], { duration: 110, easing: "ease-in" }).finished;
    renderPriceCard();
    if (motion() !== "off") await card.animate([{ opacity: 0.55 }, { opacity: 1 }], { duration: 200, easing: "ease-out" }).finished;
    else await raf2();
  }
  async function refresh() {
    await setState("loading");
    await wait(700);
    await setState("ok");
    await Promise.all($$(".rail .app__dot, #pulse").map((d) => pulseOnce(d)));
  }

  /* ---------- press, entrance, idle ---------- */
  function press(el) {
    el = el || $('[data-demo="press"]');
    if (!el || motion() === "off") return Promise.resolve();
    const kf = motion() === "full"
      ? [{ transform: "scale(1)" }, { transform: "scale(.965)", offset: 0.35 }, { transform: "scale(1)" }]
      : [{ opacity: 1 }, { opacity: 0.7, offset: 0.35 }, { opacity: 1 }];
    el.classList.add("is-pressed");
    return el.animate(kf, { duration: 360, easing: "cubic-bezier(.3,.7,.3,1)" }).finished.then(() => el.classList.remove("is-pressed"));
  }
  function entrance() {
    const m = motion();
    html.removeAttribute("data-entering");
    store.set("entered", new Date(S.base + 7 * 36e5).toISOString().slice(0, 10));
    if (m === "off") return Promise.resolve();
    const anims = [];
    [1, 2, 3].forEach((g, gi) => $$(`[data-enter="${g}"]`).forEach((el, j) => {
      if (!el.getClientRects().length) return;
      const kf = m === "full" ? [{ opacity: 0, transform: "translateY(14px)" }, { opacity: 1, transform: "none" }] : [{ opacity: 0 }, { opacity: 1 }];
      anims.push(el.animate(kf, { duration: m === "full" ? 340 : 280, delay: [0, 100, 180][gi] + Math.min(j, 2) * 20, easing: "cubic-bezier(.2,.75,.25,1)", fill: "backwards" }));
    }));
    return Promise.all(anims.map((a) => a.finished)).then(() => {});
  }
  let idleTimer = 0;
  const IDLE_MS = 90000;
  async function idle(on) {
    if (on === S.idle) return;
    S.idle = on;
    const v = $("#idle");
    if (on) {
      document.getAnimations().forEach((a) => { try { a.finish(); } catch (e) { a.cancel(); } });
      v.innerHTML = `<p class="idle__pill">${esc(L().controls.idle)}</p>`;
      v.hidden = false; html.dataset.idle = "1";
      if (motion() !== "off") await v.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 600, easing: "ease-out" }).finished;
    } else {
      if (motion() !== "off") await v.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 200, easing: "ease-in" }).finished;
      v.hidden = true; delete html.dataset.idle;
      armIdle();
    }
  }
  function armIdle() { clearTimeout(idleTimer); idleTimer = setTimeout(() => idle(true), IDLE_MS); }

  /* ---------- navigation helpers ---------- */
  function jump(id) {
    const el = document.getElementById(id);
    if (!el) return;
    const sec = el.closest(".sec");
    const tgl = sec && $(".sec__toggle", sec);
    if (tgl && tgl.getAttribute("aria-expanded") === "false") toggleSec(tgl);
    el.scrollIntoView({ behavior: motion() === "full" ? "smooth" : "auto", block: "start" });
    const h = $("h2", el) || el;
    if (!h.hasAttribute("tabindex")) h.setAttribute("tabindex", "-1");
    h.focus({ preventScroll: true });
  }
  function toggleSec(btn) {
    const open = btn.getAttribute("aria-expanded") !== "true";
    btn.setAttribute("aria-expanded", String(open));
    const body = document.getElementById(btn.getAttribute("aria-controls"));
    body.hidden = !open;
    if (open && motion() !== "off") body.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 220, easing: "ease-out" });
  }

  /* ---------- render all ---------- */
  function renderAll() {
    const l = L();
    html.lang = S.lang;
    document.title = `${l.brand} · ${S.lang === "vi" ? "Bản tin buổi sáng" : "Morning paper"}`;
    pops = [];
    renderTop(); renderMast(); renderApps(); renderOverview(); renderMarkets(); renderNews(); renderAI(); renderFooter();
    renderSecbar(); renderDock(); donatePop(); renderMay(); renderPaletteShell();
    $("#pops").innerHTML = pops.join("");
    $("#sky").dataset.sky = skyNow();
    stillIcons();
    observeSections();
  }

  /* ---------- current section (aria-current on jump links) ---------- */
  let io;
  function observeSections() {
    if (io) io.disconnect();
    io = new IntersectionObserver((ents) => {
      ents.forEach((e) => {
        if (!e.isIntersecting) return;
        $$("[data-jump]").forEach((a) => a.toggleAttribute("aria-current", a.dataset.jump === e.target.id));
      });
    }, { rootMargin: "-35% 0px -60% 0px" });
    JUMPS.forEach(([id]) => { const el = document.getElementById(id); if (el) io.observe(el); });
  }

  /* ---------- events ---------- */
  document.addEventListener("click", (e) => {
    const a = e.target.closest("[data-act]");
    const j = e.target.closest("[data-jump]");
    if (j) { e.preventDefault(); jump(j.dataset.jump); return; }
    const opt = e.target.closest(".pal__it");
    if (opt) { const it = palItems[+opt.dataset.i]; palette(false).then(() => it && it.run()); return; }
    if (e.target === $("#palette")) { palette(false); return; }
    if (!a) return;
    const act = a.dataset.act;
    if (act === "palette") palette(true);
    else if (act === "apps") { e.preventDefault(); jump("apps"); }
    else if (act === "lang") setLang(S.lang === "vi" ? "en" : "vi");
    else if (act.startsWith("theme-")) setThemeMode(act.slice(6), true);
    else if (act === "fx") setFx(!S.fx);
    else if (act === "may") { S.may = !S.may; store.set("may", S.may ? "on" : "off"); a.setAttribute("aria-pressed", String(S.may)); renderMay(); }
    else if (act === "may-hint") { mayHint = !mayHint; renderMay(); }
    else if (act === "may-dismiss") { mayHint = false; store.set("mayHint", "done"); renderMay(); $(".may__btn").focus(); }
    else if (act === "refresh") refresh();
    else if (act === "top") { window.scrollTo({ top: 0, behavior: motion() === "full" ? "smooth" : "auto" }); $("#skip").focus({ preventScroll: true }); }
    else if (act === "dock") {
      dockOpen = !dockOpen; store.set("dock", dockOpen ? "open" : "closed"); renderDock();
      $('[data-act="dock"]').focus();
      if (dockOpen && motion() !== "off") $("#dock-items").animate([{ opacity: 0, transform: "translateX(8px)" }, { opacity: 1, transform: "none" }], { duration: 200, easing: "ease-out" });
    }
    else if (act === "retry") { setState("loading").then(() => wait(700)).then(() => setState("ok")); }
    else if (act === "cal-prev") { S.month = S.month === 1 ? 12 : 11; renderCal(); }
    else if (act === "cal-next") { S.month = S.month === 11 ? 12 : 1; renderCal(); }
    else if (act === "cal-today") { S.month = 12; renderCal(); }
  });
  document.addEventListener("click", (e) => {
    const t = e.target.closest(".sec__toggle");
    if (t) toggleSec(t);
  });
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && (e.key === "k" || e.key === "K")) { e.preventDefault(); palette(!$("#palette").open); return; }
    if (!$("#palette").open) return;
    if (e.key === "ArrowDown") { e.preventDefault(); palMove(1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); palMove(-1); }
    else if (e.key === "Enter" && !e.isComposing && e.keyCode !== 229) {
      e.preventDefault(); const it = palItems[palSel]; palette(false).then(() => it && it.run());
    }
  });
  document.addEventListener("input", (e) => { if (e.target.id === "pal-q") { palSel = 0; renderPalList(); } });
  $("#palette").addEventListener("close", () => { if (palReturn && palReturn.focus) palReturn.focus(); });

  // Pointer-following hover light (effects on, fine pointers only): CSS variables, no animation.
  const fine = matchMedia("(hover: hover) and (pointer: fine)");
  let litEl = null, lx = 0, ly = 0, pend = false;
  document.addEventListener("pointermove", (e) => {
    if (!fine.matches || motion() !== "full") return;
    litEl = e.target.closest && e.target.closest(".lit");
    if (!litEl) return;
    lx = e.clientX; ly = e.clientY;
    if (pend) return;
    pend = true;
    requestAnimationFrame(() => {
      pend = false;
      if (!litEl) return;
      const r = litEl.getBoundingClientRect();
      litEl.style.setProperty("--mx", `${lx - r.left}px`);
      litEl.style.setProperty("--my", `${ly - r.top}px`);
    });
  }, { passive: true });

  // Idle mode: any input wakes the page and re-arms the timer.
  ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"].forEach((ev) =>
    window.addEventListener(ev, () => { if (S.idle) idle(false); else armIdle(); }, { passive: true }));
  mqReduce.addEventListener("change", applyMotion);
  // Remote images (r2.qhome.cloud) may fail offline: keep the sized box, drop the broken image.
  document.addEventListener("error", (e) => {
    const img = e.target;
    if (img && img.matches && img.matches(".qr img, .pop__beer img")) img.hidden = true;
  }, true);

  // Clock with seconds (A1); stops ticking in idle mode.
  setInterval(() => {
    if (S.idle) return;
    const c = $("#clock");
    if (c) c.textContent = clock(true);
  }, 1000);

  /* ---------- boot ---------- */
  html.dataset.theme = S.themeMode === "auto" ? autoTheme() : S.themeMode;
  applyMotion();
  renderAll();
  const entering = html.hasAttribute("data-entering");
  let firstEntrance = entering ? entrance() : Promise.resolve();
  if (!entering) html.removeAttribute("data-entering");
  // bé Mây hint arrives after the entrance, once per browser until dismissed.
  firstEntrance.then(() => {
    const tip = $("#may-tip");
    if (tip && !tip.hidden && motion() !== "off") tip.animate(motion() === "full" ? [{ opacity: 0, transform: "translateY(6px) scale(.97)" }, { opacity: 1, transform: "none" }] : [{ opacity: 0 }, { opacity: 1 }], { duration: 260, delay: 120, easing: "ease-out", fill: "backwards" });
  });
  armIdle();

  /* ---------- demo API (../README.md) ---------- */
  window.demo = {
    entrance: () => { html.setAttribute("data-entering", ""); return raf2().then(entrance); },
    press: () => press(),
    setTheme: (t) => setThemeMode(t, true),
    tick: () => tick(),
    palette: (open) => palette(open !== false),
    effects: (on) => { setFx(on !== false); return raf2(); },
    setState: (name) => setState(name),
    idle: (on) => idle(on !== false),
  };
})();
