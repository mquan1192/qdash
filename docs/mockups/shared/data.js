// Shared mockup content for H1, H2, H3 (vi is the reference, en follows 08-GLOSSARY).
// Snapshot of the live page on 2026-12-17 23:49 ICT, plus illustrative values marked `sample`.
// Load with <script src="../shared/data.js"></script>; read window.QD.
(function () {
  "use strict";

  // December 2026 month grid (week starts Sunday, as on the live page).
  // Lunar day: Dec 9 2026 = 1/11; Jan 8 2027 = 1/12 (observed on the live calendar).
  function lunarOf(y, m, d) {
    const t = Date.UTC(y, m - 1, d);
    const m11 = Date.UTC(2026, 11, 9); // 1/11 lunar
    const m12 = Date.UTC(2027, 0, 8); // 1/12 lunar
    const m10 = Date.UTC(2026, 10, 9); // 1/10 lunar (month 10 has 30 days)
    const day = 86400000;
    if (t >= m12) return { d: (t - m12) / day + 1, m: 12 };
    if (t >= m11) return { d: (t - m11) / day + 1, m: 11 };
    return { d: (t - m10) / day + 1, m: 10 };
  }
  const grid = [];
  const start = Date.UTC(2026, 10, 29); // Sun 29 Nov 2026
  for (let i = 0; i < 42; i++) {
    const dt = new Date(start + i * 86400000);
    const y = dt.getUTCFullYear(), m = dt.getUTCMonth() + 1, d = dt.getUTCDate();
    const l = lunarOf(y, m, d);
    grid.push({
      y, m, d,
      lunar: l.d === 1 ? `1/${l.m}` : String(l.d),
      inMonth: m === 12,
      today: m === 12 && d === 17,
      holiday: (m === 1 && d === 1) ? "tet-duong-lich" : null,
      goodDay: [1, 3, 4, 7, 9, 12, 15, 16, 17, 19, 21, 24, 27, 28, 31].includes(d) && m === 12, // sample pattern
    });
  }

  const common = {
    now: "2026-12-17T17:12:00+07:00", // default mockup time: golden hour (override with ?now=)
    city: { lat: 10.7769, lon: 106.7009 },
    sun: { rise: "06:03", set: "17:34", riseTomorrow: "06:04" },
    moon: { phase: 0.27, illum: 0.52 }, // waxing, first quarter on 17/12/2026
    weather: {
      tempC: 28, feelsC: 31, humidity: 63, windKmh: 7, aqi: 74,
      days: [
        { hi: 35, lo: 26, rain: 16 },
        { hi: 35, lo: 26, rain: 21 },
        { hi: 35, lo: 26, rain: 22 },
      ],
      // rain chance per 3 h for the next 12 h (sample)
      hourly: [{ h: "18h", p: 12 }, { h: "21h", p: 8 }, { h: "00h", p: 5 }, { h: "03h", p: 6 }, { h: "06h", p: 9 }],
    },
    prices: {
      updated: "17:00",
      usd: { buy: 25880, sell: 26290, change: +30 },
      sjc: { buy: 131.5, sell: 135.5, change: 0 }, // million VND per lượng
      petrol: { sell: 20340, change: -690, since: "17/12" }, // VND per litre
    },
    ticker: [ // sample values, illustrative only (the real ticker is TradingView)
      { sym: "XAUUSD", v: 4312.4, ch: +0.62 },
      { sym: "USOIL", v: 61.85, ch: -1.18 },
      { sym: "DXY", v: 98.12, ch: +0.09 },
      { sym: "BTCUSD", v: 92480, ch: +2.31 },
    ],
    duDinh: { daysAgo: 8, url: "https://www.youtube.com/@autuchungkhoan-uinhbanay9798/videos" },
    services: [ // sample latencies; all up in the normal state
      { id: "pass", icon: "bitwarden.svg", url: "https://luupass.qhome.cloud", ms: 84, color: "#175DDC" },
      { id: "files", icon: "sftpgo.png", url: "https://luutru.qhome.cloud", ms: 112, color: "#3B6EA8" },
      { id: "photos", icon: "immich.svg", url: "https://photo.qhome.cloud", ms: 146, color: "#FA2921" },
      { id: "music", icon: "navidrome.svg", url: "https://nhac.qhome.cloud/", ms: 97, color: "#0084FF" },
      { id: "films", icon: "jellyfin.svg", url: "https://media.qhome.cloud/", ms: 131, color: "#AA5CC3" },
      { id: "plans", icon: "../brand/qn-mark-flat.svg", url: "https://wd.qhome.cloud/", ms: 58, color: "#D4952A" },
      { id: "astro", icon: "qmystic-standin.svg", url: "https://qhome.cloud/khk/", ms: 41, color: "#C9A227" },
      { id: "stocks", icon: "chung-khoan.svg", url: "https://qhome.cloud/chung-khoan/", ms: 63, color: "#B8323F" },
      { id: "law", icon: "qlaw-standin.svg", url: "https://qhome.cloud/luat/", ms: 77, color: "#C8361F" },
    ],
    ai: [
      { name: "ChatGPT", icon: "openai.svg", url: "https://chatgpt.com/" },
      { name: "Gemini", icon: "google-gemini.svg", url: "https://gemini.google.com/" },
      { name: "Copilot", icon: "microsoft-copilot.svg", url: "https://copilot.microsoft.com/" },
      { name: "Claude", icon: "claude-ai.svg", url: "https://claude.ai/" },
      { name: "Grok", icon: "grok.svg", url: "https://grok.com/" },
    ],
    brokers: [
      { name: "VPBS", icon: "vpbs-standin.svg", url: "https://neoinvest.vpbanks.com.vn/" },
      { name: "VCBS", icon: "vcbs-standin.svg", url: "https://invest.vcbs.com.vn/" },
      { name: "VPS", icon: "vps-standin.svg", url: "https://smartone.vps.com.vn/" },
    ],
    links: {
      windy: "https://www.windy.com/10.7769/106.7009",
      tradingview: "https://www.tradingview.com/",
      vnexpress: "https://vnexpress.net/",
      gnews: "https://news.google.com/",
      github: "https://github.com/mquan1192",
      donateQR: "https://r2.qhome.cloud/qhome-imgs-QRdonate.jpeg",
      beer: "https://r2.qhome.cloud/qhome-imgs-beer.png",
      usdSrc: "https://www.vietcombank.com.vn/vi-VN/KHCN/Cong-cu-Tien-ich/KHCN---Ty-gia",
      sjcSrc: "https://www.pnj.com.vn/site/gia-vang",
      petrolSrc: "https://giaxanghomnay.com/",
    },
    calendar: { grid },
    version: { app: "qdash 0.0.0-mockup", build: "D0" },
  };

  const vi = {
    lang: "vi",
    brand: "QHome",
    skip: "Bỏ qua tới nội dung",
    greeting: { dawn: "Chào buổi sáng sớm", morning: "Chào buổi sáng", noon: "Chào buổi trưa", afternoon: "Chào buổi chiều", evening: "Chào buổi tối", night: "Khuya rồi, nghỉ ngơi nhé" },
    dateLong: "Thứ Năm, 17 tháng 12, 2026",
    weekdaysShort: ["CN", "T2", "T3", "T4", "T5", "T6", "T7"],
    monthTitle: "Tháng 12, 2026",
    groups: { overview: "Tổng quan", ai: "AI", markets: "Thị trường", apps: "Ứng dụng", news: "Tin tức" },
    jumpNews: "Tin",
    today: {
      title: "Hôm nay",
      lunar: "Mùng 9 tháng 11 âm lịch",
      lunarShort: "9/11 âm",
      year: "Năm Bính Ngọ",
      canchi: "Ngày Ất Sửu · tháng Canh Tý · năm Bính Ngọ",
      dayKind: "Hoàng đạo",
      dayKindBad: "Hắc đạo",
      truc: "Trực Trừ · Bảo Quang: trừ cũ, đón mới",
      good: ["Cúng tế", "Cầu phúc", "Xuất hành"],
      goodMore: "+18",
      bad: "Không có việc thường ngày nào phải kỵ",
      directions: "Hỷ thần Tây Bắc · Tài thần Đông Bắc · Phúc thần Đông Nam",
      element: "Ngũ hành Kim · nạp âm Hải Trung Kim",
      tomorrow: "Ngày mai 18/12 · Hắc đạo",
      source: "Tổng hợp từ QMystic theo Hiệp Kỷ Biện Phương Thư và Ngọc Hạp Ký; chỉ để tham khảo văn hóa.",
      events: [
        { name: "Giáng sinh", date: "25/12", days: 8 },
        { name: "Tết Dương lịch", date: "1/1/2027", days: 15 },
        { name: "Tết Nguyên Đán Đinh Mùi", date: "6/2/2027", days: 51 },
      ],
      countdown: "Còn {n} ngày",
      openCalendar: "Mở lịch",
      todayBtn: "Hôm nay",
      prevMonth: "Tháng trước",
      nextMonth: "Tháng sau",
    },
    weather: {
      city: "TP.HCM",
      sky: "Nhiều mây",
      moon: "Trăng thượng huyền",
      feels: "Cảm giác như {t}°",
      humidity: "Độ ẩm {h}%",
      wind: "Gió {w} km/h",
      aqi: "AQI {a} · Trung bình",
      sunset: "Mặt trời lặn {t}",
      sunrise: "Mặt trời mọc {t}",
      sunriseTomorrow: "Mặt trời mọc ngày mai {t}",
      season: "Mùa khô",
      rainTitle: "Dự báo mưa TP.HCM",
      rainSummary: "Ít khả năng mưa trong 6 giờ tới",
      days: ["Hôm nay", "Ngày mai", "Thứ Bảy"],
      rainPct: "Mưa {p}%",
      openWindy: "Mở Windy",
      srForecast: "Dự báo. Hôm nay: mưa phùn, 26 đến 35 độ, khả năng mưa 16%. Ngày mai: 26 đến 35 độ, khả năng mưa 21%. Thứ Bảy: 26 đến 35 độ, khả năng mưa 22%.",
    },
    prices: {
      title: "Giá trong nước",
      buy: "Mua", sell: "Bán",
      usd: "USD", sjc: "Vàng miếng SJC", petrol: "Xăng E10 RON 95-V",
      usdNote: "Vietcombank, tiền mặt · đồng / USD",
      sjcNote: "PNJ niêm yết · triệu đồng / lượng",
      petrolNote: "Petrolimex Vùng 1 · đồng / lít · kỳ điều chỉnh {d}",
      unchanged: "Không đổi",
      vsStart: "so với đầu ngày",
      updated: "Cập nhật {t}",
    },
    ticker: { title: "Thế giới", note: "Vàng, Dầu thô, USD, Bitcoin", open: "Mở TradingView", names: { XAUUSD: "Vàng", USOIL: "Dầu thô", DXY: "USD Index", BTCUSD: "Bitcoin" } },
    duDinh: { title: "Đu đỉnh", latest: "Video mới nhất · {n} ngày trước" },
    ai: { title: "AI" },
    brokers: { title: "Môi giới" },
    services: {
      summary: "Dịch vụ: {up}/{all} đang chạy",
      up: "Đang hoạt động", slow: "Chậm", down: "Ngừng",
      items: {
        pass: ["Mật khẩu", "Vaultwarden: két mật khẩu"],
        files: ["Lưu trữ", "SFTPGo: tệp & chia sẻ"],
        photos: ["Ảnh", "Immich: album gia đình"],
        music: ["Nhạc", "Navidrome: thư viện nhạc"],
        films: ["Phim", "Jellyfin: phim tại nhà"],
        plans: ["Kế hoạch", "QTask: sự kiện & công việc"],
        astro: ["Tử Vi", "QMystic: lá số, chọn ngày"],
        stocks: ["Chứng khoán", "Báo cáo hằng ngày"],
        law: ["Luật Việt", "QLaw: tra cứu luật Việt Nam"],
      },
    },
    news: {
      domestic: "Tin trong nước", world: "Tin thế giới",
      updated: "Cập nhật lúc {t}", openVne: "Mở VnExpress", openGn: "Mở Google News",
      // sample headlines written for the mockup (not real news)
      domesticItems: [
        "TP.HCM mở thêm ba tuyến xe buýt điện nối sân bay Tân Sơn Nhất",
        "Giá rau xanh tại chợ đầu mối giảm nhẹ trước mùa Tết",
        "Đường Vành đai 3 thông xe đoạn qua Thủ Đức trong tháng tới",
        "Nhiều trường đại học công bố phương án tuyển sinh năm 2027",
        "Khách quốc tế đến Việt Nam năm nay vượt kỷ lục trước đại dịch",
        "Nông dân miền Tây vào vụ hoa Tết sớm hơn mọi năm",
      ],
      worldItems: [
        "Hội nghị khí hậu thống nhất lộ trình giảm phát thải mới",
        "Ngân hàng trung ương châu Âu giữ nguyên lãi suất",
        "Nhật Bản thử nghiệm tàu cao tốc thế hệ mới",
        "Giá chip nhớ tăng do nhu cầu máy chủ AI",
        "Mùa đông đến sớm ở Bắc Âu, nhiều chuyến bay bị hoãn",
        "Thế vận hội mùa đông 2026 công bố báo cáo tổng kết",
      ],
    },
    states: {
      loading: "Đang tải…",
      stale: "Cũ",
      staleAge: "Cũ · {n} phút trước",
      error: "Không tải được dữ liệu",
      retry: "Thử lại",
      empty: "Chưa có dữ liệu",
      offline: "Đang ngoại tuyến · hiện số liệu đã lưu",
    },
    controls: {
      theme: "Giao diện", light: "Sáng", dark: "Tối", auto: "Tự động",
      autoHint: "Tự động · theo mặt trời",
      effects: "Hiệu ứng", may: "bé Mây", on: "Bật", off: "Tắt",
      search: "Tìm kiếm", searchHint: "Tìm kiếm · Ctrl K",
      searchPlaceholder: "Tìm ứng dụng, ngày âm, cài đặt… hoặc gõ để tìm Google",
      refresh: "Làm mới dữ liệu", top: "Lên đầu trang",
      collapse: "Thu gọn điều khiển", expand: "Mở điều khiển nhanh",
      donate: "Nuôi admin bằng một ly bia",
      lang: "English", langCode: "EN",
      about: "Giới thiệu {x}",
      idle: "Chế độ nghỉ · chạm để tiếp tục",
    },
    palette: {
      groups: { apps: "Ứng dụng", actions: "Thao tác", dates: "Ngày", web: "Web" },
      actions: ["Chuyển giao diện tối", "Tắt hiệu ứng", "Làm mới dữ liệu", "Chuyển sang English"],
      dateHit: "Tết Nguyên Đán · 6/2/2027 · còn 51 ngày",
      webHit: "Tìm “{q}” trên Google",
    },
    may: { hint: "Chào anh! Bấm Ctrl K để tìm nhanh mọi thứ nhé." },
    footer: { line: "QHome Dashboard · Duy trì bởi mquan1192", build: "Bản dựng {b}" },
    notFound: { title: "Lạc đường rồi", body: "Trang này không có trong nhà. Quay về trang chủ nhé." },
  };

  const en = {
    lang: "en",
    brand: "QHome",
    skip: "Skip to content",
    greeting: { dawn: "Good early morning", morning: "Good morning", noon: "Good afternoon", afternoon: "Good afternoon", evening: "Good evening", night: "It's late, time to rest" },
    dateLong: "Thursday, 17 December 2026",
    weekdaysShort: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
    monthTitle: "December 2026",
    groups: { overview: "Overview", ai: "AI", markets: "Markets", apps: "Apps", news: "News" },
    jumpNews: "News",
    today: {
      title: "Today",
      lunar: "9th day of the 11th lunar month",
      lunarShort: "Lunar 9/11",
      year: "Year of Bính Ngọ (Fire Horse)",
      canchi: "Sexagenary (can chi): day Ất Sửu · month Canh Tý · year Bính Ngọ",
      dayKind: "Auspicious day",
      dayKindBad: "Inauspicious day",
      truc: "Day officer Trừ · Bảo Quang: clear the old, welcome the new",
      good: ["Offerings", "Prayers for blessing", "Setting out"],
      goodMore: "+18",
      bad: "No everyday activity to avoid",
      directions: "Joy: north-west · Wealth: north-east · Fortune: south-east",
      element: "Element Metal · nạp âm Hải Trung Kim (Sea Metal)",
      tomorrow: "Tomorrow 18 Dec · Inauspicious day",
      source: "Compiled by QMystic from classical almanacs; for cultural reference only.",
      events: [
        { name: "Christmas", date: "25 Dec", days: 8 },
        { name: "New Year's Day", date: "1 Jan 2027", days: 15 },
        { name: "Tết (Lunar New Year)", date: "6 Feb 2027", days: 51 },
      ],
      countdown: "{n} days to go",
      openCalendar: "Open calendar",
      todayBtn: "Today",
      prevMonth: "Previous month",
      nextMonth: "Next month",
    },
    weather: {
      city: "Ho Chi Minh City",
      sky: "Mostly cloudy",
      moon: "First quarter moon",
      feels: "Feels like {t}°",
      humidity: "Humidity {h}%",
      wind: "Wind {w} km/h",
      aqi: "AQI {a} · Moderate",
      sunset: "Sunset {t}",
      sunrise: "Sunrise {t}",
      sunriseTomorrow: "Sunrise tomorrow {t}",
      season: "Dry season",
      rainTitle: "Rain forecast, Ho Chi Minh City",
      rainSummary: "Rain unlikely in the next 6 hours",
      days: ["Today", "Tomorrow", "Saturday"],
      rainPct: "Rain {p}%",
      openWindy: "Open Windy",
      srForecast: "Forecast. Today: drizzle, 26 to 35 degrees, 16% chance of rain. Tomorrow: 26 to 35 degrees, 21%. Saturday: 26 to 35 degrees, 22%.",
    },
    prices: {
      title: "Domestic prices",
      buy: "Buy", sell: "Sell",
      usd: "USD (sell)", sjc: "SJC gold bar", petrol: "E10 RON 95-V petrol",
      usdNote: "Vietcombank cash rate · VND per USD",
      sjcNote: "Listed by PNJ · million VND per tael",
      petrolNote: "Petrolimex Region 1 · VND per litre · adjusted {d}",
      unchanged: "Unchanged",
      vsStart: "since this morning",
      updated: "Updated {t}",
    },
    ticker: { title: "World", note: "Gold, crude oil, USD, Bitcoin", open: "Open TradingView", names: { XAUUSD: "Gold", USOIL: "Crude oil", DXY: "USD Index", BTCUSD: "Bitcoin" } },
    duDinh: { title: "Đu đỉnh", latest: "Latest video · {n} days ago" },
    ai: { title: "AI" },
    brokers: { title: "Brokers" },
    services: {
      summary: "Services: {up}/{all} up",
      up: "Up", slow: "Slow", down: "Down",
      items: {
        pass: ["Passwords", "Vaultwarden: password vault"],
        files: ["Files", "SFTPGo: files & sharing"],
        photos: ["Photos", "Immich: family albums"],
        music: ["Music", "Navidrome: music library"],
        films: ["Films", "Jellyfin: home cinema"],
        plans: ["Plans", "QTask: events & tasks"],
        astro: ["Astrology", "QMystic: charts, choosing days"],
        stocks: ["Stocks", "Daily report"],
        law: ["Vietnamese law", "QLaw: Vietnamese law search"],
      },
    },
    news: {
      domestic: "Vietnam news", world: "World news",
      updated: "Updated {t}", openVne: "Open VnExpress", openGn: "Open Google News",
      domesticItems: [
        "Ho Chi Minh City opens three electric bus routes to Tân Sơn Nhất airport",
        "Vegetable prices at wholesale markets ease ahead of Tết",
        "Ring Road 3 to open its Thủ Đức section next month",
        "Universities publish their 2027 admission plans",
        "International arrivals to Vietnam beat the pre-pandemic record",
        "Mekong Delta farmers start the Tết flower season early",
      ],
      worldItems: [
        "Climate summit agrees a new emissions roadmap",
        "European Central Bank holds interest rates",
        "Japan tests a new generation of high-speed trains",
        "Memory chip prices rise on AI server demand",
        "Early winter in Northern Europe delays many flights",
        "Winter Olympics 2026 publish their final report",
      ],
    },
    states: {
      loading: "Loading…",
      stale: "Stale",
      staleAge: "Stale · {n} min ago",
      error: "Couldn't load the data",
      retry: "Retry",
      empty: "No data yet",
      offline: "Offline · showing saved figures",
    },
    controls: {
      theme: "Theme", light: "Light", dark: "Dark", auto: "Auto",
      autoHint: "Auto · follows the sun",
      effects: "Effects", may: "Mây", on: "On", off: "Off",
      search: "Search", searchHint: "Search · Ctrl K",
      searchPlaceholder: "Find apps, lunar dates, settings… or type to search Google",
      refresh: "Refresh data", top: "Back to top",
      collapse: "Collapse controls", expand: "Open quick controls",
      donate: "Buy the admin a beer",
      lang: "Tiếng Việt", langCode: "VI",
      about: "About {x}",
      idle: "Idle mode · touch to continue",
    },
    palette: {
      groups: { apps: "Apps", actions: "Actions", dates: "Dates", web: "Web" },
      actions: ["Switch to dark theme", "Turn effects off", "Refresh data", "Chuyển sang tiếng Việt"],
      dateHit: "Tết (Lunar New Year) · 6 Feb 2027 · 51 days to go",
      webHit: "Search Google for “{q}”",
    },
    may: { hint: "Hi! Press Ctrl K to find anything fast." },
    footer: { line: "QHome Dashboard · Maintained by mquan1192", build: "Build {b}" },
    notFound: { title: "Lost your way", body: "This page isn't in the house. Let's go back home." },
  };

  // Number formatting per language (vi 1.234,5 / en 1,234.5).
  function fmt(lang, n, digits) {
    return new Intl.NumberFormat(lang === "vi" ? "vi-VN" : "en-US", {
      minimumFractionDigits: digits || 0, maximumFractionDigits: digits || 0,
    }).format(n);
  }
  function t(str, vars) {
    return String(str).replace(/\{(\w+)\}/g, (_, k) => (vars && k in vars ? vars[k] : `{${k}}`));
  }

  window.QD = { common, vi, en, fmt, t, iconBase: "../shared/icons/", brandBase: "../shared/brand/" };
})();
