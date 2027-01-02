// What 1.8.2 changes for the reader (owner, 30/12/2026, the audit of 1.8.1):
// the reading of any day in the calendar, no collapse on a desktop, "Chữ to"
// on a phone, more words that find a page, the scene above the footer.

import { expect, test } from "@playwright/test";

import { describe as say, measureView } from "../lib/contrast.mjs";
import { guard, open, openPopover, settle } from "../lib/page.mjs";

const desktop = (info) => info.project.name === "1440";

test("another day than today shows its own reading; today's comes back", async ({ page }) => {
  await guard(page);
  await open(page, "/");
  await settle(page);
  const day = page.locator(".cal__day");
  await page.locator("#calendar").scrollIntoViewIfNeeded();
  await expect(page.locator("html")).toHaveAttribute("data-qd-ready", /\bcalendar\b/);
  await page.locator('.cal td[data-date="2026-12-22"]').click();
  // the computed lines stand for every day (1.11.0: in the one card, no
  // second block), what QMystic says of today alone steps aside
  await expect(day.locator("[data-cal-sel]")).toHaveText("Thứ Ba, 22 tháng 12");
  await expect(day.locator(".cal__sub")).toHaveText("Ngày 14 tháng 11 âm lịch, năm Bính Ngọ");
  await expect(day.locator(".cal__tone")).toHaveText("Ngày hoàng đạo (Tư Mệnh)");
  await expect(day).toContainText(/Canh Ngọ.*Trực\s*Phá/s);
  await expect(day.locator(".cal__ex")).toHaveText(/Đông chí/);
  await expect(day.locator(".cal__qm")).toBeHidden();
  // a month from /api/calendar has the readings too
  await page.locator('.cal td[data-date="2026-12-22"]').press("PageDown");
  await expect(day.locator("[data-cal-sel]")).toHaveText(/^Thứ Sáu, 22 tháng 1/);
  await expect(day.locator(".cal__tone")).toHaveText(/^Ngày (hoàng|hắc) đạo \(/);
  await page.locator('[data-cal-go="0"]').click();
  await expect(day.locator(".cal__qm")).toBeVisible();
  await expect(day).not.toHaveAttribute("data-other");
});

test("a page collapses under 1000 px only", async ({ page }, info) => {
  await guard(page);
  await page.addInitScript(() => localStorage.setItem("qdash:groups", '["markets"]'));
  await open(page, "/");
  await settle(page);
  const card = page.locator("#markets .card").first();
  await expect(page.locator("#markets h2")).toHaveText("Thị trường");
  await expect(page.locator("#markets .group__toggle")).toHaveCount(desktop(info) ? 0 : 1);
  if (desktop(info)) await expect(card).toBeVisible();
  else await expect(card).toBeHidden();
});

test("Chữ to is a switch of the control sheet on a phone", async ({ page }, info) => {
  test.skip(desktop(info), "the header has it from 820 px");
  await guard(page);
  await open(page, "/");
  await settle(page);
  const size = () => page.locator(".news__t").first().evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
  const before = await size();
  await page.locator('.hdr [popovertarget="qd-controls"]').click();
  const row = page.getByRole("switch", { name: "Chữ to" });
  await row.click();
  await expect(row).toHaveAttribute("aria-checked", "true");
  expect(await size()).toBeGreaterThan(before);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), "no sideways scroll").toBeLessThanOrEqual(0);
  await page.reload();
  await settle(page);
  expect(await size(), "kept on this device").toBeGreaterThan(before);
});

test("other words find a page, a theme and Chữ to", async ({ page }, info) => {
  test.skip(!desktop(info), "Ctrl K");
  await guard(page);
  await open(page, "/");
  await settle(page);
  await page.keyboard.press("Control+k");
  const first = page.locator(".pal__o b").first();
  for (const [q, name] of [["xăng", "Thị trường"], ["vang", "Thị trường"], ["âm lịch", "Lịch & Thời tiết"], ["dark", "Tối"], ["chu to", "Chữ to"]]) {
    await page.locator(".srch__q").fill(q);
    await expect(first).toHaveText(name);
  }
});

test("the city stands on the footer, not behind it", async ({ page }, info) => {
  test.skip(!desktop(info), "from 760 px");
  await guard(page);
  await open(page, "/");
  await settle(page);
  await page.evaluate(() => document.getElementById("news").scrollIntoView({ behavior: "instant" }));
  await expect(page.locator("html")).toHaveAttribute("data-page", "news");
  const gap = () => page.evaluate(() => Math.round(document.querySelector(".foot").getBoundingClientRect().top - document.querySelector(".scene__city, .scene").getBoundingClientRect().bottom));
  await expect.poll(gap).toBe(0);
});

// the QKit button was dark on dark in the light theme at night (G1)
test.describe("light theme, night sky", () => {
  test.use({ bypassCSP: true });
  test("the overview's words keep their contrast", async ({ page }) => {
    await guard(page);
    await open(page, "/", { theme: "light", at: "2026-12-17T14:00:00Z" });
    await settle(page);
    await expect(page.locator("html")).toHaveAttribute("data-sky", "night");
    await page.locator("#tools").scrollIntoViewIfNeeded();
    const results = await measureView(page, "#tools", new Set());
    expect(results.filter((r) => r.kind === "text").length).toBeGreaterThan(0);
    expect(results.filter((r) => r.ratio < r.need).map(say)).toEqual([]);
  });
});

// Firefox turned the pages under an open sheet with nothing to scroll: the
// pager keeps the wheel there (features/jump.js). Chromium stays by itself,
// so what counts here is that the event is taken.
test("the wheel over an open sheet does not reach the page", async ({ page }, info) => {
  test.skip(!desktop(info), "the pager is a desktop's");
  await guard(page);
  await open(page, "/");
  await settle(page);
  await openPopover(page, "qd-controls");
  await page.evaluate(() => {
    window.__qdWheel = [];
    window.addEventListener("wheel", (e) => window.__qdWheel.push(e.defaultPrevented), { passive: true });
  });
  await page.locator("#qd-controls").hover();
  await page.mouse.wheel(0, 120);
  await expect.poll(() => page.evaluate(() => window.__qdWheel)).toEqual([true]);
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
});

test("today without QMystic keeps its computed reading, with the message under it", async ({ page }) => {
  await guard(page);
  await open(page, "/");
  await settle(page);
  await page.locator("#calendar").scrollIntoViewIfNeeded();
  await expect(page.locator("html")).toHaveAttribute("data-qd-ready", /\bcalendar\b/);
  const day = page.locator(".cal__day");
  await day.locator(".live").evaluate((el) => (el.dataset.state = "expired"));
  await expect(day.locator(".cal__tone")).toHaveText("Ngày hoàng đạo (Bảo Quang)");
  await expect(day).toContainText(/Ất Sửu.*Trực\s*Trừ/s);
  await expect(day.locator(".cal__tone")).toBeVisible();
  await expect(day.locator('[data-m="expired"]')).toBeVisible();
  const [a, b] = await Promise.all([day.locator(".cal__tone").boundingBox(), day.locator(".live__msg").boundingBox()]);
  expect(a.y + a.height, "the message starts under the reading").toBeLessThanOrEqual(b.y + 1);
});

// The tiles of the air and the UV and the age of the weather (1.11.0): the
// longest words of both languages stand whole
for (const [path, aqi, word, uv, age] of [
  ["/", "207", "Rất xấu", "cao nhất 11", "Cập nhật 24 phút trước"],
  ["/", "100", "Trung bình", "cao nhất 11", "Cập nhật 24 phút trước"],
  ["/en/", "207", "Very unhealthy", "max 11", "Updated 24 minutes ago"],
]) {
  for (const big of [false, true]) {
    test(`the weather tiles have room for "${word}" ${path}${big ? " with big text" : ""}`, async ({ page }, info) => {
      await guard(page);
      if (big) await page.addInitScript(() => localStorage.setItem("qdash:big", "on"));
      await open(page, path);
      await settle(page);
      if (!desktop(info)) await page.locator("[data-qd-more]").click();
      for (const size of desktop(info) ? [[1000, 800], [1280, 600], [1280, 800], [1440, 900]] : [[360, 780], [390, 844]]) {
        await page.setViewportSize({ width: size[0], height: size[1] });
        const cut = await page.evaluate(
          ([aqi, word, uv, age]) => {
            const put = (sel, words) => {
              document.querySelector(sel).textContent = words;
            };
            put('.aqi [data-qd-text="aqi"]', aqi);
            put('.aqi [data-qd-text="aqi_word"]', word);
            put('.aqi [data-qd-text="uv"]', "10");
            put('.aqi [data-qd-text="uv_max"]', uv);
            put(".wxsub .live__age", age);
            const edge = document.querySelector(".today").getBoundingClientRect();
            return [...document.querySelectorAll(".stat .tb__v, .wxsub__src > span")]
              .filter((el) => el.scrollWidth > el.clientWidth + 1 && el.matches(".tb__v") || el.getBoundingClientRect().right > edge.right)
              .map((el) => el.textContent);
          },
          [aqi, word, uv, age],
        );
        expect(cut, `${size.join("×")}: words cut`).toEqual([]);
      }
    });
  }
}
