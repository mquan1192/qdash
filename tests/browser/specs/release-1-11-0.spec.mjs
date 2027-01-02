// The overview of 1.11.0 (owner, 02/01/2027, batch 2 of the plan of the
// 1.10.0 audit): the whole page on one screen, the Today card's tiles whole
// at every desktop width, and "Tin mới" under Đu đỉnh. The Today card's own
// blocks are in card-today.spec.mjs, the short windows in desk.spec.mjs, the
// shorter control sheet in card-chrome.spec.mjs.

import { expect, test } from "@playwright/test";

import { NOW } from "../lib/fixture.mjs";
import { nextFrames, settle } from "../lib/page.mjs";
import { assetUrl, startQdash } from "../lib/seed.mjs";

const desktop = (info) => info.project.name === "1440";
/** Ids that fail at once: the first attempt ends `empty`. */
const DOWN = "weather=never;almanac=never;markets=never;dudinh=never;news=http://127.0.0.1:9/x";

let q;
let down;
test.beforeAll(async () => {
  [q, down] = await Promise.all([
    startQdash({ seed: "fresh", now: NOW, configFile: "config/example/qdash.toml" }),
    startQdash({ seed: null, sources: DOWN, configFile: "config/example/qdash.toml" }),
  ]);
  await expect.poll(async () => (await (await fetch(`${down.base}/api/news`)).json()).domestic?.state, { timeout: 15_000 }).toBe("empty");
});
test.afterAll(async () => {
  await Promise.all([q?.stop(), down?.stop()]);
});

async function open(browser, info, { size, big = false, path = "/", server = q } = {}) {
  const use = info.project.use;
  const cx = await browser.newContext({
    viewport: size ? { width: size[0], height: size[1] } : use.viewport,
    isMobile: use.isMobile,
    hasTouch: use.hasTouch,
    reducedMotion: "reduce",
  });
  if (big) await cx.addInitScript(() => localStorage.setItem("qdash:big", "on"));
  const page = await cx.newPage();
  await page.route((u) => u.origin !== new URL(server.base).origin, (r) => r.abort());
  await page.goto(server.base + path, { waitUntil: "load" });
  await settle(page);
  return { cx, page };
}

test("the overview is one screen on the usual desktops", async ({ browser }, info) => {
  test.skip(!desktop(info), "sets its own desktop sizes");
  for (const [w, h, big] of [
    [1280, 800, false],
    [1366, 768, false],
    [1440, 900, false],
    [1440, 900, true],
    [1920, 950, false],
    [1920, 950, true],
    [1920, 1080, false],
    [2560, 1300, false],
  ]) {
    for (const path of ["/", "/en/"]) {
      const { cx, page } = await open(browser, info, { size: [w, h], big, path });
      const m = await page.evaluate(() => ({
        foot: document.querySelector(".hero__body").getBoundingClientRect().bottom + scrollY,
        wide: document.documentElement.scrollWidth,
      }));
      expect(m.foot, `${path} ${w}×${h} big=${big}: the overview's foot`).toBeLessThanOrEqual(h);
      expect(m.wide).toBeLessThanOrEqual(w);
      await cx.close();
    }
  }
});

test("the Today card cuts no value at any width", async ({ browser }, info) => {
  const sizes = desktop(info) ? [[760, 1024], [1000, 800], [1024, 768], [1200, 800], [1280, 600], [1280, 800], [1440, 900], [1920, 950]] : [[340, 740], [360, 780], [390, 844], [430, 932]];
  const cut = [];
  for (const size of sizes) {
    for (const path of ["/", "/en/"]) {
      for (const big of [false, true]) {
        const { cx, page } = await open(browser, info, { size, big, path });
        if (size[0] < 760) await page.locator("[data-qd-more]").click();
        await nextFrames(page);
        const bad = await page.evaluate(() => {
          const card = document.querySelector('[data-qd="today"]');
          const edge = card.getBoundingClientRect();
          const out = [];
          for (const el of card.querySelectorAll(".stat__k, .stat .tb__v, .wxsub .tb__v, .wxsub .live__age, .wxsub .cred__a, .lunar__d > span, .lunar__c, .hours__say .tb__v, .sky__t, .count__d, .count__left")) {
            if (!el.checkVisibility({ visibilityProperty: true })) continue;
            const r = el.getBoundingClientRect();
            // (the credit holds its tooltip, out of sight)
            if (el.scrollWidth > el.clientWidth + 1 && el.clientWidth && !el.matches(".cred__a")) out.push(`${el.className} "${el.textContent.trim()}" cut`);
            if (r.right > edge.right || r.left < edge.left || r.bottom > edge.bottom) out.push(`${el.className} "${el.textContent.trim()}" leaves the card`);
          }
          return out;
        });
        for (const b of bad) cut.push(`${size.join("×")} ${path}${big ? " A+" : ""}: ${b}`);
        await cx.close();
      }
    }
  }
  expect(cut).toEqual([]);
});

test("Tin mới: the three latest domestic headlines, only where there is room", async ({ browser }, info) => {
  const sizes = desktop(info) ? [[1440, 900, true], [1200, 700, true], [1199, 800, false], [1280, 699, false], [768, 1024, false]] : [[390, 844, false]];
  for (const [w, h, shown] of sizes) {
    const { cx, page } = await open(browser, info, { size: [w, h] });
    await expect(page.locator(".tnews"), `${w}×${h}`).toBeVisible({ visible: shown });
    await cx.close();
  }
  test.skip(!desktop(info), "a phone has the news page one tap away");

  const { cx, page } = await open(browser, info);
  const card = page.locator(".tnews");
  const rows = (root) => root.locator(".news__list > li").evaluateAll((lis) => lis.slice(0, 3).map((li) => [li.querySelector(".news__t").textContent, li.querySelector(".news__a").href, li.querySelector(".news__m").textContent]));
  const first = page.locator('#news [data-qd-src="news.domestic"]');
  expect(await rows(card), "the same three as on the news page").toEqual(await rows(first));
  await expect(card.locator(".news__list > li")).toHaveCount(3);
  await expect(card.locator(".news__list")).toHaveAttribute("lang", "vi");
  // new headlines reach both cards
  const url = assetUrl("js/core/live.js");
  await page.evaluate(
    async ({ url }) => {
      const live = await import(url);
      const env = (await (await fetch("/api/news?lang=vi")).json()).domestic;
      const key = document.querySelector(".tnews .news__t").dataset.qdText;
      for (const node of document.querySelectorAll('[data-qd-src="news.domestic"]')) live.apply(node, { ...env, text: { ...env.text, [key]: "Tin thử vừa tới" } });
    },
    { url },
  );
  await expect(card.locator(".news__t").first()).toHaveText("Tin thử vừa tới");
  await expect(first.locator(".news__t").first()).toHaveText("Tin thử vừa tới");
  // the link opens the news page
  await card.locator(".live__head .lnk").click();
  await expect(page).toHaveURL(/#news$/);
  await expect.poll(() => page.evaluate(() => Math.abs(document.getElementById("news").getBoundingClientRect().top))).toBeLessThan(120);
  const fresh = await card.boundingBox();
  await cx.close();

  // no news: the message and its button in the same box
  const none = await open(browser, info, { server: down });
  const empty = none.page.locator(".tnews");
  await expect(empty).toHaveAttribute("data-state", "empty");
  await expect(empty.locator(".live__msg").getByRole("button")).toBeVisible();
  const box = await empty.boundingBox();
  expect([Math.round(box.width), Math.round(box.height)], "the same box without news").toEqual([Math.round(fresh.width), Math.round(fresh.height)]);
  await none.cx.close();
});
