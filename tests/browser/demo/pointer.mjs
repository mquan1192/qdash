// The pointer dot and the tap ripple of the demo clips (R2-22). They exist
// in the recording only: the script adds them to the browser context, the
// product's own files never know about them.
//
// A real mouse or touch event moves the dot and a press draws a ripple, so
// whatever the script does with page.mouse, the touch screen or a gesture is
// what the viewer sees. The dot is a plain element that takes no input
// (pointer-events: none). The page is under a strict CSP: the script builds
// elements with createElement and sets styles through the CSSOM (never a
// style attribute or markup), so nothing needs a relaxed policy.
//
// An open popover is in the top layer, above any z-index; the dot cannot be
// a popover itself (the page reads ":popover-open" to know a layer is open),
// so while one is open the dot moves inside the topmost one and corrects
// its position by what it measures.

export const POINTER_SCRIPT = () => {
  if (window !== window.top || window.__demoPointer) return;
  window.__demoPointer = true;
  const SIZE = 22;
  let x = -100;
  let y = -100;
  let dot = null;
  let host = null;

  const css = (el, rules) => {
    for (const [k, v] of Object.entries(rules)) el.style.setProperty(k, v);
  };
  const build = () => {
    dot = document.createElement("div");
    dot.setAttribute("aria-hidden", "true");
    dot.dataset.demo = "dot";
    css(dot, {
      position: "fixed",
      left: "0px",
      top: "0px",
      width: `${SIZE}px`,
      height: `${SIZE}px`,
      "margin-left": `${-SIZE / 2}px`,
      "margin-top": `${-SIZE / 2}px`,
      "border-radius": "50%",
      background: "rgba(255,255,255,.55)",
      border: "2px solid rgba(20,30,50,.75)",
      "box-shadow": "0 0 0 1px rgba(255,255,255,.7), 0 2px 8px rgba(0,0,0,.35)",
      "pointer-events": "none",
      "z-index": "2147483647",
      transition: "transform .08s linear, opacity .2s",
      opacity: "0",
    });
  };
  const topPopover = () => {
    const open = document.querySelectorAll(":popover-open");
    return open.length ? open[open.length - 1] : null;
  };
  const attach = () => {
    const want = topPopover() || document.documentElement;
    if (!dot) build();
    if (host !== want || !dot.isConnected) {
      want.append(dot);
      host = want;
    }
  };
  const place = () => {
    attach();
    css(dot, { left: `${x}px`, top: `${y}px`, opacity: "1" });
    // a glass surface is a containing block for fixed boxes: correct by what it measures
    const r = dot.getBoundingClientRect();
    const cx = r.left + SIZE / 2;
    const cy = r.top + SIZE / 2;
    if (Math.abs(cx - x) > 0.5 || Math.abs(cy - y) > 0.5) {
      css(dot, { left: `${x - (cx - x)}px`, top: `${y - (cy - y)}px` });
    }
  };
  const ripple = () => {
    attach();
    const r = document.createElement("div");
    r.setAttribute("aria-hidden", "true");
    css(r, {
      position: "fixed",
      left: `${x}px`,
      top: `${y}px`,
      width: "56px",
      height: "56px",
      "margin-left": "-28px",
      "margin-top": "-28px",
      "border-radius": "50%",
      border: "3px solid rgba(255,255,255,.9)",
      background: "rgba(80,140,255,.28)",
      "box-shadow": "0 0 0 1px rgba(20,30,50,.5)",
      "pointer-events": "none",
      "z-index": "2147483647",
    });
    host.append(r);
    const rect = r.getBoundingClientRect();
    const dx = x - (rect.left + 28);
    const dy = y - (rect.top + 28);
    if (Math.abs(dx) > 0.5 || Math.abs(dy) > 0.5) css(r, { left: `${x + dx}px`, top: `${y + dy}px` });
    const a = r.animate(
      [
        { transform: "scale(.25)", opacity: 0.95 },
        { transform: "scale(1)", opacity: 0 },
      ],
      { duration: 520, easing: "cubic-bezier(.2,.7,.3,1)" },
    );
    a.onfinish = () => r.remove();
    css(dot, { transform: "scale(.78)" });
    setTimeout(() => dot && css(dot, { transform: "scale(1)" }), 160);
  };
  const at = (e) => {
    const p = e.touches?.[0] ?? e.changedTouches?.[0] ?? e;
    if (typeof p.clientX === "number") {
      x = p.clientX;
      y = p.clientY;
    }
  };
  const move = (e) => {
    at(e);
    place();
  };
  const press = (e) => {
    at(e);
    place();
    ripple();
  };
  const opts = { capture: true, passive: true };
  window.addEventListener("mousemove", move, opts);
  window.addEventListener("pointermove", move, opts);
  window.addEventListener("touchmove", move, opts);
  window.addEventListener("pointerdown", press, opts);
  // a popover opening or closing moves the dot to the new top layer
  document.addEventListener("toggle", () => x >= 0 && place(), true);
};
