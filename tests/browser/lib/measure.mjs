// Measurements shared by the suite specs (R1-18): the glass surfaces in view
// and the animations still running, with names for the failure message.

/** Runs in the page: the glass surfaces (backdrop-filter) that intersect the viewport. */
export function glassInView() {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const found = [];
  const name = (el) =>
    `${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ""}${el.classList.length ? `.${Array.from(el.classList).join(".")}` : ""}`;
  for (const el of document.querySelectorAll("*")) {
    const own = getComputedStyle(el);
    if (own.display === "none") continue;
    for (const pseudo of [null, "::before", "::after", "::backdrop"]) {
      const cs = pseudo ? getComputedStyle(el, pseudo) : own;
      const filter = cs.backdropFilter || cs.webkitBackdropFilter || "none";
      if (filter === "none") continue;
      if (pseudo === "::backdrop") {
        if (!el.matches(":popover-open, dialog[open]")) continue;
        found.push(`${name(el)}::backdrop`);
        continue;
      }
      if (pseudo && (cs.content === "none" || cs.content === "normal" || cs.display === "none")) continue;
      if (cs.visibility === "hidden" || Number(cs.opacity) === 0) continue;
      if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
      const r = el.getBoundingClientRect();
      if (r.width < 1 || r.height < 1) continue;
      if (r.bottom <= 0 || r.top >= vh || r.right <= 0 || r.left >= vw) continue;
      found.push(`${name(el)}${pseudo || ""}`);
    }
  }
  return found;
}

/** Runs in the page: one line per animation or transition still in the document's list. */
export function animationsNow() {
  return document.getAnimations().map((a) => {
    const t = a.effect && a.effect.target;
    const name = a.animationName || a.transitionProperty || a.constructor.name;
    const where = t ? `${t.tagName.toLowerCase()}${t.id ? `#${t.id}` : ""}.${String(t.className).split(" ")[0]}` : "?";
    const timing = a.effect ? a.effect.getComputedTiming() : {};
    return `${name} on ${where}${a.effect?.pseudoElement || ""}: ${a.playState}, iterations ${timing.iterations}`;
  });
}

/** Scroll offsets that show every screen of the page, top to bottom, and the middle and bottom last. */
export async function scrollStops(page) {
  return page.evaluate(() => {
    const max = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
    const step = Math.max(1, Math.round(window.innerHeight * 0.9));
    const stops = [];
    for (let y = 0; y < max; y += step) stops.push(y);
    stops.push(max);
    return stops;
  });
}

/**
 * Scrolls through every screen so each feature that starts when its card comes
 * into view has started, waits for them, and returns to the top at rest.
 */
export async function visitAll(page) {
  for (const y of await scrollStops(page)) {
    await page.evaluate((y) => window.scrollTo(0, y), y);
    await page.evaluate(
      () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))),
    );
  }
  await page.waitForFunction(() => {
    const ready = (document.documentElement.dataset.qdReady || "").split(" ");
    // "controls" and "palette" start on the first interaction, not on view
    return [...document.querySelectorAll("[data-qd]")]
      .map((el) => el.dataset.qd)
      .every((id) => id === "controls" || id === "palette" || ready.includes(id));
  });
  await page.evaluate(() => window.scrollTo(0, 0));
}
