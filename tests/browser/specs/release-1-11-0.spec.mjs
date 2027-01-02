// The overview of 1.11.0 (owner, 02/01/2027, batch 2 of the plan of the
// 1.10.0 audit): the whole page on one screen, the Today card's tiles whole
// at every desktop width, and "Tin mới" under Đu đỉnh. The Today card's own
// blocks are in card-today.spec.mjs, the short windows in desk.spec.mjs, the
// shorter control sheet in card-chrome.spec.mjs.

import { expect, test } from "@playwright/test";

import { describe as say, measureView } from "../lib/contrast.mjs";
import { NOW } from "../lib/fixture.mjs";
import { nextFrames, settle } from "../lib/page.mjs";
import { assetUrl, startQdash } from "../lib/seed.mjs";
import { startTrace } from "../lib/trace.mjs";

const desktop = (info) => info.project.name === "1440";
/** Ids that fail at once: the first attempt ends `empty`. */
/** 21:00 in Ho Chi Minh City: the sun's next sentence is the longest, "Mai mọc lúc 06:05". */
const EVENING = "2026-12-17T14:00:00Z";
const DOWN = "weather=never;almanac=never;markets=never;dudinh=never;news=http://127.0.0.1:9/x";

let q;
let down;
let evening;
test.beforeAll(async () => {
  [q, evening, down] = await Promise.all([
    startQdash({ seed: "fresh", now: NOW, configFile: "config/example/qdash.toml" }),
    startQdash({ seed: "fresh", now: EVENING, configFile: "config/example/qdash.toml" }),
    startQdash({ seed: null, sources: DOWN, configFile: "config/example/qdash.toml" }),
  ]);
  await expect.poll(async () => (await (await fetch(`${down.base}/api/news`)).json()).domestic?.state, { timeout: 15_000 }).toBe("empty");
});
test.afterAll(async () => {
  await Promise.all([q?.stop(), evening?.stop(), down?.stop()]);
});

async function open(browser, info, { size, big = false, path = "/", server = q, context = {} } = {}) {
  const use = info.project.use;
  const cx = await browser.newContext({
    viewport: size ? { width: size[0], height: size[1] } : use.viewport,
    isMobile: use.isMobile,
    hasTouch: use.hasTouch,
    reducedMotion: "reduce",
    ...context,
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
    [1024, 1000, false],
    [1200, 650, false],
    [1200, 800, false],
    [1200, 1000, true],
    [1280, 800, false],
    [1366, 768, false],
    [1366, 768, true],
    [1440, 900, false],
    [1440, 900, true],
    [1920, 800, true],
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
        rows: [".today__time", ".wxsub", ".stats", ".hours", ".tday", ".count", ".pstrip", ".sc--tools"].map((s) => `${s} ${Math.round(document.querySelector(`.hero ${s}`).getBoundingClientRect().height)}`).join(", "),
      }));
      expect(m.foot, `${path} ${w}×${h} big=${big}: the overview's foot (${m.rows})`).toBeLessThanOrEqual(h);
      expect(m.wide).toBeLessThanOrEqual(w);
      await cx.close();
    }
  }
});

test("the Today card cuts no value at any width", async ({ browser }, info) => {
  const sizes = desktop(info) ? [[760, 1024], [1000, 800], [1179, 800], [1180, 820], [1200, 800], [1280, 600], [1280, 800], [1440, 900], [1920, 950]] : [[340, 740], [360, 780], [390, 844], [430, 932]];
  const cut = [];
  for (const size of sizes) {
    for (const path of ["/", "/en/"]) {
      for (const [server, big] of [[q, false], [q, true], [evening, false], [evening, true]]) {
        const { cx, page } = await open(browser, info, { size, big, path, server });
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
          // at the widest hour the button and the weather stand clear of each other
          card.querySelector('[data-qd-part="hm"]').textContent = "20:08";
          const [about, glyph] = [".today__clock .about", ".wxnow__g"].map((s) => card.querySelector(s).getBoundingClientRect());
          if (about.right > glyph.left && about.bottom > glyph.top && about.left < glyph.right) out.push("the about button covers the weather");
          return out;
        });
        for (const b of bad) cut.push(`${size.join("×")} ${path}${big ? " A+" : ""}${server === evening ? " evening" : ""}: ${b}`);
        await cx.close();
      }
    }
  }
  expect(cut).toEqual([]);
});

test("the Today card's words keep their contrast, the countdown to Tết too", async ({ browser }, info) => {
  const low = [];
  for (const server of [q, evening]) {
    for (const colorScheme of ["light", "dark"]) {
      const { cx, page } = await open(browser, info, { server, context: { colorScheme, bypassCSP: true } });
      if (!desktop(info)) await page.locator("[data-qd-more]").click();
      await page.locator(".today .count__tet").scrollIntoViewIfNeeded();
      await nextFrames(page);
      const got = await measureView(page, ".today", new Set());
      expect(got.filter((r) => /Tết|06\/02/.test(r.text)).length, "the tile is measured").toBeGreaterThan(0);
      low.push(...got.filter((r) => r.ratio < r.need).map((r) => `${colorScheme}: ${say(r)}`));
      await cx.close();
    }
  }
  expect(low).toEqual([]);
});

test("a new minute moves nothing beside the clock", async ({ browser }, info) => {
  for (const big of [false, true]) {
    const { cx, page } = await open(browser, info, { big });
    const at = (hm) =>
      page.locator(".today .clock").evaluate((el, hm) => {
        const part = el.querySelector('[data-qd-part="hm"]');
        part.textContent = hm;
        return [part, el.querySelector(".clock__s"), el.parentElement.querySelector(".about")].map((e) => Math.round(e.getBoundingClientRect().right * 100) / 100);
      }, hm);
    const narrow = await at("11:11");
    for (const hm of ["17:42", "20:08", "09:59"]) expect(await at(hm), hm).toEqual(narrow);
    await cx.close();
  }
});

test("Du dinh's age stays inside its card on the narrowest phones", async ({ browser }, info) => {
  test.skip(desktop(info), "sets its own phone sizes");
  const bad = [];
  for (const w of [320, 340, 360, 390]) {
    for (const path of ["/", "/en/"]) {
      for (const [server, big] of [[q, true], [evening, false], [evening, true]]) {
        const { cx, page } = await open(browser, info, { size: [w, 740], big, path, server });
        const r = await page.locator(".hero .ddz__when").evaluate((el) => {
          const card = el.closest(".card");
          const edge = card.getBoundingClientRect().right - Number.parseFloat(getComputedStyle(card).paddingRight);
          const ago = el.querySelector(".ddz__ago");
          return { over: Math.max(...[el, ...el.children].filter((e) => e.checkVisibility()).map((e) => e.getBoundingClientRect().right - edge)), ends: getComputedStyle(ago).textOverflow, shown: ago.clientWidth };
        });
        if (r.over > 0.5 || r.ends !== "ellipsis" || r.shown < (w < 340 ? 20 : 40)) bad.push(`${w} ${path}${big ? " A+" : ""}${server === evening ? " evening" : ""}: ${JSON.stringify(r)}`);
        await cx.close();
      }
    }
  }
  expect(bad).toEqual([]);
});

test("Du dinh's note is whole beside its age", async ({ browser }, info) => {
  test.skip(!desktop(info), "the note is on its own line under 1000 px");
  for (const [w, h, big] of [[1000, 800, false], [1000, 800, true], [1200, 800, false], [1200, 800, true], [1280, 800, true], [1440, 900, false]]) {
    for (const path of ["/", "/en/"]) {
      const { cx, page } = await open(browser, info, { size: [w, h], big, path });
      const note = page.locator(".hero .ddz__ref");
      await expect(note).toBeVisible();
      const r = await note.evaluate((el) => {
        const box = el.getBoundingClientRect();
        return [el.scrollWidth - el.clientWidth, box.right - el.closest(".card").getBoundingClientRect().right];
      });
      expect(r[0], `${path} ${w} big=${big}: cut`).toBeLessThanOrEqual(0);
      expect(r[1], `${path} ${w} big=${big}: inside the card`).toBeLessThanOrEqual(0);
      await cx.close();
    }
  }
});

test("Tin mới: the three latest domestic headlines, only where there is room", async ({ browser }, info) => {
  const sizes = desktop(info) ? [[1440, 900, true], [1200, 700, true], [1199, 800, false], [1280, 699, false], [768, 1024, false], [1440, 899, false, true], [1440, 900, true, true]] : [[390, 844, false]];
  for (const [w, h, shown, big] of sizes) {
    const { cx, page } = await open(browser, info, { size: [w, h], big });
    await expect(page.locator(".tnews"), `${w}×${h} big=${!!big}`).toBeVisible({ visible: shown });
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

test("a tap on a phone restyles what it changes, not the whole page", async ({ browser }, info) => {
  test.skip(desktop(info), "the slow processor is the phone's");
  test.skip(["firefox", "webkit"].includes(info.project.use.browserName), "a Chromium trace");
  const { cx, page } = await open(browser, info);
  const cdp = await cx.newCDPSession(page);
  /** Elements in the largest style recalculation of one tap. The number is the same on a slow machine. */
  const tap = async (locator) => {
    await locator.scrollIntoViewIfNeeded();
    await nextFrames(page, 2);
    const trace = await startTrace(cdp, ["devtools.timeline"]);
    await locator.tap();
    await page.waitForTimeout(300);
    const counts = (await trace.stop()).filter((e) => e.name === "UpdateLayoutTree").map((e) => e.args?.elementCount ?? 0);
    expect(counts.length, "the trace saw the tap").toBeGreaterThan(0);
    await page.keyboard.press("Escape");
    await page.waitForTimeout(300);
    return Math.max(...counts);
  };
  const all = await page.evaluate(() => document.querySelectorAll("*").length);
  const seen = {};
  // the first round loads the features behind the taps; the second counts
  for (let round = 0; round < 2; round++) {
    seen.controls = await tap(page.locator('.hdr__end [popovertarget="qd-controls"]'));
    seen.about = await tap(page.locator("button.about:visible").first());
    seen.search = await tap(page.locator(".jump__search"));
    seen.jump = await tap(page.locator(".jump a").nth(round + 1));
  }
  // A selector such as :not(.x:has(…) ~ *) makes every tap restyle the page
  // (markets.css, 02/01/2027: 1,200 to 1,600 elements, and INP on a phone doubled).
  for (const [name, n] of Object.entries(seen)) expect.soft(n, `${name}: restyled at once, of ${all} elements`).toBeLessThan(400);
  await cx.close();
});
