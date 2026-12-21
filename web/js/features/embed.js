// Sandboxed embeds (B3 Windy, B4 ticker; R1-02): the server prints a
// placeholder of the frame's size with the "Mở …" link. Near the viewport
// this module adds the frame with the four sandbox tokens of
// ARCHITECTURE-D0 § 8 and a title. A frame that has not loaded after
// data-timeout ms (8 s by default, R2-25f) shows the failure text, the "Mở …"
// link and "Thử lại" (a new frame). A cross-origin page offers no signal but
// its `load` event (a refused or unreachable address fires it too, with the
// browser's own error page), so only a frame that never loads is reported;
// offline, the placeholder and its link stay until the browser is back.
// data-state: pending → ready | error. A frame page qdash serves itself
// (data-themed: the TradingView chart) gets `&theme=` with the page's theme
// and is loaded again when the theme really changes.

const MARGIN = "300px 0px";

function load(node) {
  node.querySelector(":scope > .embed__frame")?.remove();
  clearTimeout(node._qdTimer);
  if (!navigator.onLine) {
    node.dataset.state = "pending";
    return;
  }
  node.dataset.state = "pending";
  const frame = document.createElement("iframe");
  frame.className = "embed__frame";
  frame.setAttribute("sandbox", node.dataset.sandbox || "");
  frame.title = node.dataset.title || "";
  frame.referrerPolicy = "strict-origin-when-cross-origin";
  frame.addEventListener("load", () => {
    if (node.dataset.state === "error") return;
    clearTimeout(node._qdTimer);
    node.dataset.state = "ready";
  });
  const timeout = Number(node.dataset.timeout) || 8_000;
  node._qdTimer = setTimeout(() => {
    if (node.dataset.state !== "ready") {
      node.dataset.state = "error";
      frame.remove();
    }
  }, timeout);
  const theme = (node._qdTheme = document.documentElement.dataset.theme);
  frame.src = node.dataset.src + ("themed" in node.dataset ? `&theme=${theme}` : "");
  node.append(frame);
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
      if (started.has(node) && "themed" in node.dataset && node._qdTheme !== document.documentElement.dataset.theme) load(node);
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
