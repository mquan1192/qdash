// Sandboxed embeds (B3 Windy, B4 ticker; R1-02): the server prints a
// placeholder of the frame's size with the "Mở …" link; this module adds the
// frame with the four sandbox tokens of ARCHITECTURE-D0 § 8 and a title. The
// frames take seconds to arrive, so they load ahead (owner, 23/12/2026): on a
// computer once the page rests, one after the other; on a phone, where data
// may be paid for, at the first scroll; with the browser's data saver on,
// and for a page passed by a jump, only near the viewport. The browser does
// not draw a frame that is off the screen, so an early one costs its
// download, no frames. A frame that has not loaded after
// data-timeout ms (8 s by default, R2-25f) shows the failure text, the "Mở …"
// link and "Thử lại" (a new frame). A cross-origin page offers no signal but
// its `load` event (a refused or unreachable address fires it too, with the
// browser's own error page), so only a frame that never loads is reported;
// offline, the placeholder and its link stay until the browser is back.
// data-state: pending → ready | error. data-src lists the frames, top to
// bottom (the TradingView chart over its ticker row): ready once each has
// loaded. data-src-dark lists them in the dark theme (TradingView takes
// the theme in its address); the frames are loaded again when the page's
// theme really changes.
// The clear layer over a loaded frame (the wheel turns the page) goes with a
// press and is back once the pointer, or the next tap, is outside, or the
// frame has left the screen.

const MARGIN = "300px 0px";

const dark = () => document.documentElement.dataset.theme === "dark";

function load(node) {
  for (const old of node.querySelectorAll(":scope > .embed__frame")) old.remove();
  clearTimeout(node._qdTimer);
  node.dataset.state = "pending";
  if (!navigator.onLine) return;
  node._qdDark = dark();
  const list = ((node._qdDark && node.dataset.srcDark) || node.dataset.src || "").split(" ");
  let left = list.length;
  const frames = list.map((src) => {
    const frame = document.createElement("iframe");
    frame.className = "embed__frame";
    frame.setAttribute("sandbox", node.dataset.sandbox || "");
    frame.title = node.dataset.title || "";
    frame.referrerPolicy = "strict-origin-when-cross-origin";
    frame.addEventListener(
      "load",
      () => {
        if (node.dataset.state === "error" || --left > 0) return;
        clearTimeout(node._qdTimer);
        node.dataset.state = "ready";
        node._qdNext?.();
      },
      { once: true },
    );
    frame.src = src;
    return frame;
  });
  const timeout = Number(node.dataset.timeout) || 8_000;
  node._qdTimer = setTimeout(() => {
    if (node.dataset.state !== "ready") {
      node.dataset.state = "error";
      for (const frame of frames) frame.remove();
      node._qdNext?.();
    }
  }, timeout);
  node.append(...frames);
}

export function init({ nodes }) {
  const started = new WeakSet();
  const start = (node) => {
    if (started.has(node)) return;
    started.add(node);
    load(node);
  };
  for (const node of nodes) {
    node.querySelector("[data-qd-embed-retry]")?.addEventListener("click", () => load(node));
    const veil = node.querySelector(".embed__veil");
    veil.addEventListener("click", () => (veil.hidden = true));
    node.addEventListener("mouseleave", () => (veil.hidden = false));
  }
  window.addEventListener("online", () => {
    for (const node of nodes) if (started.has(node) && node.dataset.state !== "ready") load(node);
  });
  const mo = new MutationObserver(() => {
    for (const node of nodes) {
      if (started.has(node) && "srcDark" in node.dataset && node._qdDark !== dark()) load(node);
    }
  });
  mo.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  if (!("IntersectionObserver" in window)) {
    nodes.forEach(start);
    return;
  }
  const io = new IntersectionObserver(
    (seen) => {
      for (const e of seen) {
        if (!e.isIntersecting) continue;
        io.unobserve(e.target);
        // failed before anyone saw it: a new try for the reader
        if (started.has(e.target) && e.target.dataset.state === "error") load(e.target);
        else start(e.target);
      }
    },
    { rootMargin: MARGIN },
  );
  nodes.forEach((n) => io.observe(n));
  const away = new IntersectionObserver((seen) => {
    for (const e of seen) if (!e.isIntersecting) e.target.querySelector(".embed__veil").hidden = false;
  });
  nodes.forEach((n) => away.observe(n));

  /** Loads `node` before it is near; false when it has to wait for that. */
  const ahead = (node) => {
    const page = node.closest(".pg");
    // a page above the screen would move what is being read once laid out;
    // a collapsed one shows no frame
    if (started.has(node) || !page || page.getBoundingClientRect().bottom < 0 || node.checkVisibility?.() === false) return false;
    page.dataset.drawn = "";
    start(node);
    return true;
  };
  const inTurn = (rest) => {
    const [node, ...others] = rest;
    if (!node) return;
    node._qdNext = () => {
      node._qdNext = null;
      inTurn(others);
    };
    if (!ahead(node)) node._qdNext();
  };
  const all = () => nodes.forEach(ahead);
  if (!navigator.connection?.saveData) {
    if (window.scrollY > 0) all();
    else {
      window.addEventListener("scroll", all, { once: true, passive: true });
      if (window.matchMedia("(min-width: 760px)").matches) inTurn(nodes);
    }
  }
  return () => {
    window.removeEventListener("scroll", all);
    io.disconnect();
    away.disconnect();
    mo.disconnect();
  };
}
