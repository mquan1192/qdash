// The sun or the moon of the scene and what lies over it (R2-S3, R2-art M2;
// scene.spec.mjs, the contract and occasion.spec.mjs): the drawn disc, how
// many sample points on it are open sky and how many are under something
// that paints (a card, a bar, the header), and the words whose boxes touch
// it. Runs in the page.

export function discState() {
  const sun = document.querySelector('.scene__sky circle[r="30"]');
  const el = sun && sun.checkVisibility() ? sun : document.querySelector('.sn--sky circle[r="25"]');
  const b = el.getBoundingClientRect();
  const cx = b.left + b.width / 2;
  const cy = b.top + b.height / 2;
  const r = b.width / 2;
  const painted = (node) => {
    for (let e = node; e && e !== document.body && e.tagName !== "MAIN"; e = e.parentElement) {
      const cs = getComputedStyle(e);
      const a = (cs.backgroundColor.match(/[\d.]+/g) || []).map(Number);
      const alpha = a.length > 3 ? a[3] : a.length === 3 ? 1 : 0;
      if (alpha > 0 || cs.backgroundImage !== "none" || cs.backdropFilter !== "none") {
        // the Today block's scrim is a shade on the sky, not a surface
        if (e.classList.contains("today")) continue;
        return e.className || e.tagName;
      }
    }
    return "";
  };
  const points = [[0, 0]];
  for (let i = 0; i < 12; i++) {
    const t = (i / 12) * 2 * Math.PI;
    points.push([Math.cos(t) * r * 0.92, Math.sin(t) * r * 0.92], [Math.cos(t) * r * 0.5, Math.sin(t) * r * 0.5]);
  }
  let open = 0;
  let covered = 0;
  let outside = 0;
  const over = new Set();
  for (const [dx, dy] of points) {
    const x = cx + dx;
    const y = cy + dy;
    if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) {
      outside++;
      continue;
    }
    const by = painted(document.elementFromPoint(x, y));
    if (by) {
      covered++;
      over.add(by);
    } else open++;
  }
  // words whose glyph boxes touch the disc's box (with a 4 px margin)
  const words = [];
  if (open) {
    const walker = document.createTreeWalker(document.querySelector("main"), NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (!n.textContent.trim() || !n.parentElement.checkVisibility()) continue;
      range.selectNodeContents(n);
      for (const q of range.getClientRects()) {
        if (q.right > b.left - 4 && q.left < b.right + 4 && q.bottom > b.top - 4 && q.top < b.bottom + 4) {
          words.push(n.textContent.trim().slice(0, 30));
          break;
        }
      }
    }
  }
  return { box: [Math.round(b.left), Math.round(b.top), Math.round(b.width)], open, covered, outside, over: [...over], words };
}
