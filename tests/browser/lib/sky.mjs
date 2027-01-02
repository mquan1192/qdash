/**
 * What is drawn in the open sky, over the hills: no sun, no moon (owner,
 * 20/12/2026). Runs in the page (page.evaluate(openSky)): in the drawing on
 * show, samples the sky every 8 units between its left and right edge at four
 * heights and returns the shapes that cover two samples beside each other (a
 * star covers one at most).
 */
export function openSky() {
  const art = [...document.querySelectorAll(".scene > .scene__art")].find((el) => getComputedStyle(el).display !== "none");
  if (!art) return ["no drawing"];
  const shapes = [...art.querySelectorAll("path, circle, ellipse, rect, polygon")].filter((el) => !el.closest("defs, symbol, clipPath") && getComputedStyle(el).display !== "none" && getComputedStyle(el).fill !== "none");
  const top = art.getScreenCTM();
  const found = [];
  for (const el of shapes) {
    const into = el.getScreenCTM()?.inverse().multiply(top);
    if (!into) continue;
    for (const y of [20, 45, 70, 95]) {
      let run = 0;
      for (let x = -180; x <= 1560; x += 8) {
        run = el.isPointInFill(new DOMPoint(x, y).matrixTransform(into)) ? run + 1 : 0;
        if (run === 2) {
          found.push(`${el.tagName} ${el.getAttribute("d")?.slice(0, 24) ?? ""} at ${x}, ${y}`);
          break;
        }
      }
    }
  }
  return found;
}
