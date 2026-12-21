// Sandboxed embeds (B3 Windy, B4 ticker; R1-02): the server prints a
// placeholder of the frame's size with the "Mở …" link. Near the viewport
// this module adds the frame with the four sandbox tokens of
// ARCHITECTURE-D0 § 8 and a title. A frame that has not loaded after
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
        start(e.target);
      }
    },
    { rootMargin: MARGIN },
  );
  nodes.forEach((n) => io.observe(n));
  return () => {
    io.disconnect();
    mo.disconnect();
  };
}
