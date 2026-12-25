// What 1.4.1 repairs (audit of 23/12/2026): the search panel keeps its place
// while results come, a news card does not shrink when the reader reaches it,
// no text under 12 px and no cut date on a narrow phone, and the drawn marks
// that the browser's high contrast mode would wipe out.

import { expect, test } from "@playwright/test";

import { settle } from "../lib/page.mjs";
import { NOW } from "../lib/fixture.mjs";
import { startQdash } from "../lib/seed.mjs";

let q;
test.beforeAll(async () => {
  q = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await q?.stop();
});

/** A page of its own size, whatever the project's; other origins are cut. */
async function visit(browser, width, height, path = "/", options = {}) {
  const phone = width < 760;
  const cx = await browser.newContext({ viewport: { width, height }, isMobile: phone, hasTouch: phone, ...options });
  const page = await cx.newPage();
  await page.route((u) => u.origin !== new URL(q.base).origin, (r) => r.abort());
  await page.goto(`${q.base}${path}`, { waitUntil: "load" });
  await settle(page);
  return page;
}

test("the search panel stays where it opened while the results change", async ({ browser }) => {
  for (const [w, h] of [[1440, 900], [1280, 800], [390, 844]]) {
    const page = await visit(browser, w, h);
    const panel = page.locator("#qd-search");
    await page.evaluate(() => document.getElementById("qd-search").showPopover());
    const field = panel.locator("input").first();
    await field.focus();
    const at = async () => {
      await page.waitForTimeout(150);
      const box = await panel.boundingBox();
      return [Math.round(box.x), Math.round(box.y), Math.round(box.width)];
    };
    const opened = await at();
    for (const key of ["d", "u", " ", "Backspace", "Backspace", "Backspace", "n"]) {
      await page.keyboard.press(key === " " ? "Space" : key);
      expect(await at(), `${w} × ${h}, after "${key}"`).toEqual(opened);
    }
    await page.context().close();
  }
});

test("a news card has its final height before the reader reaches it", async ({ browser }) => {
  for (const [w, h] of [[390, 844], [360, 780], [768, 1024], [1440, 900]]) {
    const page = await visit(browser, w, h);
    await page.evaluate(() => {
      window.heights = new Set();
      const read = () => {
        const cards = [...document.querySelectorAll(".news")];
        if (cards.every((c) => c.checkVisibility({ contentVisibilityAuto: true }))) {
          window.heights.add(cards.map((c) => Math.round(c.getBoundingClientRect().height)).join(" "));
        }
        requestAnimationFrame(read);
      };
      read();
      document.getElementById("news").scrollIntoView({ block: "start" });
    });
    await expect(page.locator(".news__list[data-fit]")).toHaveCount(2);
    await page.waitForTimeout(300);
    expect(await page.evaluate(() => [...window.heights]), `${w} × ${h}`).toHaveLength(1);
    await page.context().close();
  }
});

test("a narrow phone: no text under 12 px, the dates whole, also with wider letters", async ({ browser }) => {
  const cut = () => {
    const bad = [];
    for (const el of document.querySelectorAll(".today__line > span:not(.dot), .jump span, .tile__name, .rain__p, .wxnow__s")) {
      if (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 3) bad.push(el.textContent.trim());
    }
    return bad;
  };
  for (const w of [320, 360, 390]) {
    for (const path of ["/", "/en/"]) {
      const page = await visit(browser, w, 800, path);
      const small = await page.evaluate(() =>
        [...document.querySelectorAll("body *")]
          .filter((e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim()) && e.checkVisibility() && parseFloat(getComputedStyle(e).fontSize) < 12)
          .map((e) => `${e.className} ${e.textContent.trim().slice(0, 20)}`),
      );
      expect(small, `${w} ${path}`).toEqual([]);
      await page.locator("#calendar").scrollIntoViewIfNeeded();
      expect(await page.evaluate(cut), `${w} ${path}`).toEqual([]);
      await page.context().close();
    }
  }
  // WCAG 1.4.12: the reader's own letter and word spacing
  const page = await visit(browser, 390, 844);
  await page.evaluate(() => {
    for (const el of document.querySelectorAll(".today__line, .today__line *")) {
      el.style.letterSpacing = "0.12em";
      el.style.wordSpacing = "0.16em";
    }
  });
  expect(await page.evaluate(() => [...document.querySelectorAll(".today__line > span:not(.dot)")].filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.textContent.trim()))).toEqual([]);
  await expect(page.locator(".today__line .wd > span")).toHaveText(/^(Thứ|Chủ)/);
  await page.context().close();
});

test("the longest dates and names fit every phone (from 340 px, in English 359)", async ({ browser }) => {
  for (const [path, words, name, from] of [
    ["/", ["Chủ Nhật, 28/12", "20/11 âm", "Hoàng đạo"], "vi", 340],
    ["/en/", ["Wed, 20 Nov", "lunar 20/12", "Inauspicious"], "en", 359],
  ]) {
    const page = await visit(browser, 390, 800, path);
    await page.evaluate(([date, lunar, quality]) => {
      const line = document.querySelector(".today__line");
      const [first, second] = [...line.children].filter((e) => e.matches("span:not([class])"));
      const wd = first.querySelector(".wd");
      if (wd) {
        wd.dataset.s = "CN";
        wd.firstElementChild.textContent = "Chủ Nhật";
        wd.nextSibling.textContent = date.slice(date.indexOf(","));
      } else first.textContent = date;
      second.textContent = lunar;
      line.querySelector(".tbq .tb__v").textContent = quality;
    }, words);
    for (const w of [340, 359, 360, 375, 380, 384, 390, 393, 400, 405, 411, 412, 430, 440].filter((w) => w >= from)) {
      await page.setViewportSize({ width: w, height: 800 });
      await page.waitForTimeout(50);
      const r = await page.evaluate(() => ({
        line: document.querySelector(".today__line").getClientRects()[0].height,
        cut: [...document.querySelectorAll(".tile__name")].filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.textContent),
      }));
      expect(r.line, `${name} ${w}: one line`).toBeLessThan(26);
      expect(r.cut, `${name} ${w}`).toEqual([]);
    }
    await page.context().close();
  }
});

test("on paper both news cards print their first five rows", async ({ browser }) => {
  const page = await visit(browser, 794, 1100);
  await page.emulateMedia({ media: "print" });
  const rows = await page.evaluate(() =>
    [...document.querySelectorAll(".news__list")].map((l) => {
      const end = l.getBoundingClientRect().bottom + 1;
      return [...l.children].filter((li) => li.checkVisibility() && li.getBoundingClientRect().bottom <= end).length;
    }),
  );
  expect(rows).toEqual([5, 5]);
  await page.context().close();
});

test("high contrast mode keeps the price arrows and the rain columns", async ({ browser }) => {
  const page = await visit(browser, 1440, 900, "/", { forcedColors: "active" });
  const seen = await page.evaluate(() => {
    const canvas = getComputedStyle(document.querySelector(".pstrip")).backgroundColor;
    const marks = [...document.querySelectorAll(".pstrip__d, .hours__bar")].filter((e) => e.checkVisibility());
    return { n: marks.length, lost: marks.filter((e) => getComputedStyle(e).backgroundColor === canvas).length };
  });
  expect(seen.n).toBeGreaterThan(6);
  expect(seen.lost).toBe(0);
  await page.context().close();
});

test("a browser that forces dark gets the page's own dark theme, never an inverted page", async ({ playwright }) => {
  const forced = await playwright.chromium.launch({ args: ["--blink-settings=forceDarkModeEnabled=true"] });
  const plain = await playwright.chromium.launch();
  const blank = await plain.newPage();
  /** Pixels that differ between two pictures of the page. */
  const differ = (a, b) =>
    blank.evaluate(async (pictures) => {
      const [x, y] = await Promise.all(
        pictures.map(async (data) => {
          const image = new Image();
          image.src = `data:image/png;base64,${data}`;
          await image.decode();
          const cx = new OffscreenCanvas(image.width, image.height).getContext("2d");
          cx.drawImage(image, 0, 0);
          return cx.getImageData(0, 0, image.width, image.height).data;
        }),
      );
      let n = Math.abs(x.length - y.length) / 4;
      for (let i = 0; i < Math.min(x.length, y.length); i += 4) {
        if ([0, 1, 2].some((c) => Math.abs(x[i + c] - y[i + c]) > 8)) n += 1;
      }
      return n;
    }, [a, b].map((s) => s.toString("base64")));
  const look = async (browser, theme, colorScheme) => {
    const cx = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce", colorScheme });
    await cx.addInitScript((t) => t && localStorage.setItem("qdash:theme", t), theme);
    const page = await cx.newPage();
    await page.route((u) => u.origin !== new URL(q.base).origin, (r) => r.abort());
    // by day, whenever the suite runs: Auto follows the sun
    await page.clock.setFixedTime(new Date(NOW));
    await page.goto(q.base, { waitUntil: "load" });
    await settle(page);
    const seen = {
      theme: await page.evaluate(() => document.documentElement.dataset.theme),
      style: await page.evaluate(() => document.documentElement.hasAttribute("style")),
      // the first screen only: below it the embeds may load at any moment
      shot: await page.screenshot({ animations: "disabled" }),
    };
    await cx.close();
    return seen;
  };
  try {
    for (const scheme of ["light", "dark"]) {
      const auto = await look(forced, null, scheme);
      expect(auto.theme, `Auto by day, the browser forces dark (${scheme})`).toBe("dark");
      expect(auto.style).toBe(false);
      // Chrome 153 heeds "only" when the reader's preference is dark, as it is
      // when a system's dark mode forces it; with a light preference it
      // darkens every page, whatever the page says (159 heeds it there too).
      if (scheme === "light") continue;
      for (const theme of ["light", "dark"]) {
        const [a, b] = [await look(forced, theme, scheme), await look(plain, theme, scheme)];
        expect(a.theme).toBe(theme);
        const n = await differ(a.shot, b.shot);
        // the clock moves on (under 300 pixels); an inverted page is over a million
        expect(n, `${theme}, ${scheme}: the picture is the one without the force`).toBeLessThan(2000);
      }
    }
    expect((await look(plain, null, "dark")).theme, "Auto by day follows the sun").toBe("light");
  } finally {
    await forced.close();
    await plain.close();
  }
});

test("an extension's dark placeholder at the start of the page is not a forced dark mode", async ({ playwright }) => {
  // Dark Reader, on a dark system, paints a dark placeholder before it knows
  // whether the site is its business, and takes it away a moment later. It did
  // so in every new tab but not on a reload, so by day a page on Auto opened
  // dark and turned light on F5 (owner, 25/12/2026). An adopted sheet stands in
  // for its <style>: the same cascade, there before the bootstrap runs.
  const browser = await playwright.chromium.launch();
  const PLACEHOLDER = "html, body, body :not(iframe) { background-color: #181a1b !important; color: #e8e6e3 !important }";
  try {
    for (const css of [PLACEHOLDER, `${PLACEHOLDER} html { color-scheme: dark !important }`]) {
      const cx = await browser.newContext({ colorScheme: "dark", reducedMotion: "reduce" });
      await cx.addInitScript((text) => {
        const sheet = new CSSStyleSheet();
        sheet.replaceSync(text);
        document.adoptedStyleSheets = [sheet];
        window.addEventListener("DOMContentLoaded", () => {
          window.placeholder = getComputedStyle(document.documentElement).backgroundColor;
          document.adoptedStyleSheets = [];
        });
      }, css);
      const page = await cx.newPage();
      await page.route((u) => u.origin !== new URL(q.base).origin, (r) => r.abort());
      await page.clock.setFixedTime(new Date(NOW));
      await page.goto(q.base, { waitUntil: "load" });
      await settle(page);
      const seen = await page.evaluate(() => {
        const root = document.documentElement;
        return { placeholder: window.placeholder, theme: root.dataset.theme, forced: "forceDark" in root.dataset, style: root.hasAttribute("style") };
      });
      expect(seen).toEqual({ placeholder: "rgb(24, 26, 27)", theme: "light", forced: false, style: false });
      await cx.close();
    }
  } finally {
    await browser.close();
  }
});

test("the map and the world prices load ahead of the reader", async ({ browser }) => {
  // the frame's page tells its own size: 0 × 0 would mean it loaded in a page the browser skips
  const body = "<script>parent.postMessage(`${location.host} ${innerWidth} ${innerHeight}`, '*')</script>";
  const HOSTS = ["embed.windy.com", "www.tradingview-widget.com"];
  const watch = async (width, height, { saveData = false, fail = false } = {}) => {
    const phone = width < 760;
    const cx = await browser.newContext({ viewport: { width, height }, isMobile: phone, hasTouch: phone });
    const page = await cx.newPage();
    await page.addInitScript((on) => {
      window.sizes = [];
      window.addEventListener("message", (e) => window.sizes.push(e.data));
      if (on) Object.defineProperty(Navigator.prototype, "connection", { get: () => ({ saveData: true }) });
    }, saveData);
    const asked = [];
    page.on("request", (r) => HOSTS.includes(new URL(r.url()).host) && asked.push(new URL(r.url()).host));
    await page.route(
      (u) => u.origin !== new URL(q.base).origin,
      (r) => (!HOSTS.includes(new URL(r.request().url()).host) ? r.abort() : fail ? undefined : r.fulfill({ contentType: "text/html", body })),
    );
    await page.goto(q.base, { waitUntil: "load" });
    await settle(page);
    return { page, asked, close: () => cx.close() };
  };
  const state = (page) => page.locator('[data-qd="embed"]').evaluateAll((all) => all.map((e) => e.dataset.state));

  // a computer: by itself, not during the first load, the reader still at the top
  let w = await watch(1440, 900);
  expect(w.asked, "nothing during the first load").toEqual([]);
  await expect.poll(() => state(w.page), { timeout: 15_000 }).toEqual(["ready", "ready"]);
  expect(await w.page.evaluate(() => scrollY)).toBe(0);
  expect(w.asked).toEqual(HOSTS);
  for (const s of await w.page.evaluate(() => window.sizes)) {
    const [host, x, y] = s.split(" ");
    expect(Number(x), `${host} width`).toBeGreaterThan(300);
    expect(Number(y), `${host} height`).toBeGreaterThan(150);
  }
  await w.close();

  // a phone: nothing while it stays at the top, both at the first scroll
  w = await watch(390, 844);
  await w.page.waitForTimeout(6500);
  expect(w.asked, "a phone at rest").toEqual([]);
  await w.page.evaluate(() => window.scrollBy(0, 60));
  await expect.poll(() => state(w.page), { timeout: 5000 }).toEqual(["ready", "ready"]);
  await w.close();

  // data saver: a scroll alone asks for nothing
  w = await watch(390, 844, { saveData: true });
  await w.page.evaluate(() => window.scrollBy(0, 60));
  await w.page.waitForTimeout(1500);
  expect(w.asked, "data saver").toEqual([]);
  await w.close();
});
