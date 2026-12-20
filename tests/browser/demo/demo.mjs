// The demo clips (R2-PLAN § 6, task R2-22): four WebM recordings of the real
// page, a player page and stills, repeatable run after run.
//
//   tests/browser/demo.sh            builds the test-hooks binary, then runs this
//   QDASH_DEMO_CLIPS=2,3 ...         only these clips
//   QDASH_DEMO_OUT=dir ...           where the files go (default target/demo)
//
// A script, not a spec: a clip is a story told in real time (Playwright
// recordVideo), not a list of assertions. Every clip starts its own qdash
// from the test-hooks build on a loopback port: the example config, the seed
// data moved to the clip's day, the health checks answered by the mock
// upstream, the server clock fixed at the clip's instant (QDASH_TEST_NOW)
// and, where a clip needs an actor of the scene at a known second,
// QDASH_TEST_LIFE. The browser keeps its own clock on a day with an
// occasion (an old page plays no effect), and the other clips fix it where
// time matters (clip 2). Nothing leaves the machine: a request to another
// origin is aborted.
//
// Output (target/demo/, ignored by git): clip-1.webm .. clip-4.webm,
// clips.json (the length and the captions of each clip), index.html (plays
// them in order, with captions) and stills/*.png.

import fs from "node:fs";
import path from "node:path";

import { chromium } from "@playwright/test";

import { ROOT } from "../lib/seed.mjs";
import { startUpstream } from "../lib/upstream.mjs";
import { clipServer, ready, record, sleep, warmWorker } from "./lib.mjs";
import { writePlayer } from "./player.mjs";

const OUT = path.resolve(ROOT, process.env.QDASH_DEMO_OUT || "target/demo");
const PHONE = { viewport: { width: 390, height: 844 }, scale: 2, mobile: true, size: { width: 780, height: 1688 } };
const DESKTOP = { viewport: { width: 1440, height: 900 }, scale: 1, mobile: false, size: { width: 1440, height: 900 } };

/** Blocks every request that does not go to the clip's own server. */
async function guard(page, base) {
  const origin = new URL(base).origin;
  await page.route(
    (url) => url.origin !== origin && url.protocol !== "data:" && url.protocol !== "blob:",
    (route) => route.abort("blockedbyclient"),
  );
}

const CLIPS = [
  {
    // Tết 2027: the goat in the Tết outfit, the greeting and the mai effect
    ...PHONE,
    id: "clip-1",
    file: "clip-1.webm",
    title: "Điện thoại, giao diện sáng, Tết 06/02/2027",
    theme: "light",
    at: "2027-02-06T03:12:00Z",
    async run(c, q) {
      const { page } = c;
      await page.goto(`${q.base}/`, { waitUntil: "load" });
      await ready(page);
      c.cue("Mở trang ngày mùng Một Tết: trời nắng, dê 2027 mặc áo Tết, lời chúc và hoa mai rơi một lần");
      await c.still("entrance");
      await c.hold(5200);
      c.cue("Bấm giữ một ô ứng dụng: ô lún xuống, thả ra ngoài thì không mở");
      await c.press("#apps .tile__link", { hold: 900 });
      await c.hold(500);
      c.cue("Vuốt xuống: mỗi khối hiện ra khi tới gần");
      await c.swipe(520);
      await c.hold(900);
      await c.still("scrolled");
      await c.swipe(620);
      await c.hold(1100);
      c.cue("Bốn trang theo thanh dưới: Lịch và Thời tiết, Thị trường, Tin tức");
      for (const name of ["Lịch & Thời tiết", "Thị trường", "Tin tức"]) {
        await c.tap(page.locator(".jump a", { hasText: name }).filter({ visible: true }).first());
        await c.hold(1900);
        if (name === "Thị trường") await c.still("markets");
      }
      await c.tap(page.locator(".jump a", { hasText: "Tổng quan" }).filter({ visible: true }).first());
      await c.hold(1500);
      c.cue("Bảng lệnh: gõ \"tet\" tìm ra Tết, không cần gõ dấu");
      await c.tap(".jump__search");
      await c.hold(500);
      await c.type("tet", 260);
      await c.hold(1500);
      await c.still("palette");
      await page.keyboard.press("Escape");
      await c.hold(500);
      c.cue("Đổi sang giao diện tối từ bảng điều khiển");
      await c.tap('[popovertarget="qd-controls"]');
      await c.hold(700);
      await c.tap('#qd-controls [data-theme-set="dark"]');
      await c.hold(1000);
      await c.tap("#qd-controls .sheet__x");
      await c.hold(1400);
      await c.still("dark");
      await c.hold(1500);
    },
  },
  {
    // an ordinary night: the village, the moon, the stars and the small events of the scene
    ...PHONE,
    id: "clip-2",
    file: "clip-2.webm",
    title: "Điện thoại, giao diện tối, đêm thường 21:30",
    theme: "dark",
    at: "2026-12-17T14:30:00Z",
    life: "star@21,fish@26",
    older: { weather: 75 },
    async run(c, q) {
      const { page } = c;
      // the browser clock is the server's, so the page is not "old" and the idle timer can be moved
      await page.clock.install({ time: new Date("2026-12-17T14:30:00Z") });
      await page.goto(`${q.base}/`, { waitUntil: "load" });
      await ready(page, "theme", "effects", "lang", "clock", "status", "scene", "idle", "scenery");
      c.cue("Đêm 21:30: khối Hôm nay nằm trên bầu trời, không có khung; trăng và sao ở cạnh đồng hồ");
      await c.still("night");
      await c.hold(3400);
      c.cue("Mở rộng khối Hôm nay: thời tiết đã quá giờ nên có nhãn \"cũ\" kèm tuổi dữ liệu");
      await c.tap(".today__more");
      await c.hold(2400);
      await c.still("stale");
      await c.tap(".today__more");
      await c.hold(700);
      c.cue("Các thẻ nổi lên trên nền tối");
      await c.swipe(520);
      await c.hold(1200);
      await c.still("cards");
      await c.swipe(-520, { y: 200 });
      await c.hold(500);
      c.cue("Nút Ngắm cảnh: thẻ mờ đi, hiện cả làng quê, sao băng rồi cá nhảy");
      await c.tap(".chip--scenery");
      await c.hold(1500);
      await c.still("scenery");
      await page.waitForFunction(() => window.__life.some((l) => l.actor === "fish"), null, { timeout: 20_000 }).catch(() => {});
      await c.hold(2400);
      c.cue("Nghỉ 5 phút không chạm: chuyển động dừng và màn hình mờ đi; chạm một cái là thức dậy");
      await page.clock.fastForward(5 * 60 * 1000 + 2000);
      await c.hold(2600);
      await c.still("idle");
      await c.tapAt(300, 330);
      await c.hold(1500);
      c.cue("Tắt hiệu ứng trong bảng điều khiển: mọi chuyển động dừng, trang vẫn đủ đẹp");
      await c.tap('[popovertarget="qd-controls"]');
      await c.hold(700);
      await c.tap('#qd-controls [data-qd="effects"]');
      await c.hold(1000);
      await c.tap("#qd-controls .sheet__x");
      await c.hold(1800);
      await c.still("effects-off");
    },
  },
  {
    // an ordinary day on a wide screen: scene, one wheel notch per page, markets, palette, English
    ...DESKTOP,
    id: "clip-3",
    file: "clip-3.webm",
    title: "Máy tính, giao diện sáng, ngày thường 10:12",
    theme: "light",
    at: "2026-12-17T03:12:00Z",
    life: "plane@6",
    async run(c, q) {
      const { page } = c;
      await page.goto(`${q.base}/`, { waitUntil: "load" });
      await ready(page, "theme", "effects", "lang", "clock", "status", "scene", "prices");
      c.cue("Ngày thường 10:12: khối Hôm nay trên nền trời có mặt trời, thành phố ở chân trang, máy bay bay ngang");
      await c.still("entrance");
      await page.waitForFunction(() => window.__life.some((l) => l.actor === "plane"), null, { timeout: 15_000 }).catch(() => {});
      await c.hold(3600);
      c.cue("Rê chuột: ánh sáng chạy theo con trỏ trên thẻ");
      for (const sel of ["#apps .tile__link", "#apps .lz--selfhost .tile__link, #apps .lz:nth-of-type(2) .tile__link", "#apps"]) {
        await c.moveTo(page.locator(sel).first(), 650);
        await c.hold(350);
      }
      await c.still("hover");
      c.cue("Một cú lăn chuột là một trang: Lịch và Thời tiết");
      await c.notch();
      await c.hold(2600);
      await c.still("calendar");
      c.cue("Thị trường: bên trái kênh Đu đỉnh và ba giá trong nước, bên phải khung bảng giá (ngoại tuyến chỉ hiện chỗ trống)");
      await c.notch();
      await c.hold(2200);
      await c.still("markets");
      c.cue("Một giá mới về: các chữ số trượt sang giá trị mới");
      await page.waitForFunction(() => performance.now() > 4000);
      const real = await page.evaluate(async () => (await fetch("/api/markets?lang=vi")).json());
      const next = structuredClone(real);
      for (const key of Object.keys(next.usd.text || {})) {
        next.usd.text[key] = String(next.usd.text[key]).replace(/(\d)(\d)(\D*)$/, (m, a, b, rest) => `${(Number(a) + 3) % 10}${(Number(b) + 7) % 10}${rest}`);
      }
      await page.route("**/api/markets*", (route) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(next) }));
      await page.evaluate(() => window.dispatchEvent(new Event("online")));
      await c.hold(3000);
      await c.still("roll");
      c.cue("Trang cuối: Tin tức");
      await c.notch();
      await c.hold(2200);
      c.cue("Ctrl K: gõ một ngày, rồi gõ một lệnh");
      await page.keyboard.press("Control+k");
      await c.hold(700);
      await c.type("24/12", 170);
      await c.hold(1500);
      await c.still("palette-date");
      await page.keyboard.press("Control+a");
      await c.type("toi", 200);
      await c.hold(1200);
      await c.still("palette-command");
      await page.keyboard.press("Enter");
      await c.hold(1600);
      await page.keyboard.press("Escape");
      c.cue("Đổi sang tiếng Anh bằng nút EN: cả trang có đủ bản tiếng Anh");
      await c.keepLife();
      await c.tap(".chip--lang");
      await page.waitForURL(/\/en\/$/);
      await ready(page, "theme", "effects", "lang", "clock", "status");
      await c.hold(3200);
      await c.still("english");
    },
  },
  {
    // Christmas Eve: decoration, snow, glass, a reload from the worker with the server gone, reduced motion
    ...DESKTOP,
    id: "clip-4",
    file: "clip-4.webm",
    title: "Máy tính, giao diện tối, Giáng sinh 24/12 20:00",
    theme: "dark",
    worker: true,
    at: "2026-12-24T13:00:00Z",
    async run(c, q) {
      const { page } = c;
      await page.goto(`${q.base}/`, { waitUntil: "load" });
      await ready(page, "theme", "effects", "lang", "clock", "status", "scene", "occasion", "offline", "pwa");
      c.cue("Đêm 24/12: hai cây thông ở chân trang, tuyết rơi một lần, linh vật đội mũ ông già Noel");
      await c.still("entrance");
      await c.hold(3000);
      await c.still("snow");
      await c.hold(2200);
      c.cue("Kính mờ ở thanh đầu trang, khối Hôm nay và hộp tìm kiếm");
      await c.moveTo(page.locator(".hdr"), 600);
      await c.hold(900);
      await page.keyboard.press("Control+k");
      await c.hold(700);
      await c.type("gi", 220);
      await c.hold(1800);
      await c.still("glass");
      await page.keyboard.press("Escape");
      await c.hold(700);
      c.cue("Chế độ giảm chuyển động: chỉ còn chuyển cảnh mờ dần, không trượt, không rơi");
      await page.emulateMedia({ reducedMotion: "reduce" });
      await c.hold(800);
      await c.notch();
      await c.hold(1500);
      await c.notch();
      await c.hold(1500);
      await c.still("reduced");
      await c.notch();
      await c.hold(1500);
      await c.hold(500);
      c.cue("Mất mạng và máy chủ dừng: tải lại vẫn mở từ bộ nhớ của ứng dụng, có thanh ngoại tuyến và tuổi của từng số liệu");
      await q.stop();
      await c.context.setOffline(true);
      await page.goto(`${q.base}/`, { waitUntil: "load" });
      await ready(page, "theme", "clock", "status", "offline");
      await page.locator('[data-qd="offline"]').waitFor({ state: "visible", timeout: 10_000 });
      await c.hold(1500);
      await c.still("offline");
      await c.moveTo(".today", 700);
      await c.hold(1800);
      await c.notch();
      await c.hold(2000);
      await c.notch();
      await c.hold(2200);
      await c.still("offline-markets");
      await c.context.setOffline(false);
    },
  },
];

async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  const only = (process.env.QDASH_DEMO_CLIPS || "").split(",").filter(Boolean);
  const upstream = await startUpstream();
  const browser = await chromium.launch();
  const done = [];
  try {
    for (const [i, spec] of CLIPS.entries()) {
      if (only.length && !only.includes(String(i + 1))) continue;
      const q = await clipServer({ at: spec.at, life: spec.life, older: spec.older, upstream });
      try {
        const r = await record(browser, spec, OUT, async (c) => {
          await guard(c.page, q.base);
          await spec.run(c, q);
        }, spec.worker ? (context) => warmWorker(context, q.base, guard) : null);
        done.push({ id: spec.id, title: spec.title, phone: spec.mobile, ...r });
        console.log(`${spec.id}: ${r.seconds.toFixed(1)} s, ${(fs.statSync(r.file).size / 1e6).toFixed(2)} MB, ${r.stills.length} stills, ${r.errors.length} page errors${r.life.length ? `, life ${r.life.map((l) => `${l.actor}:${l.played ? "played" : l.why}`).join(" ")}` : ""}`);
        for (const e of r.errors) console.log(`  page error: ${e}`);
      } finally {
        await q.stop();
      }
    }
  } finally {
    await browser.close();
    await upstream.close();
  }
  if (done.length) writePlayer(OUT, done);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
