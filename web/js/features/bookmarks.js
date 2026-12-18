// Bookmarks (R1-16): the category chips and the tooltip's edge.
// The server prints every category, and the chips as a hidden toolbar
// (without script every category simply shows). Here the toolbar appears:
// one tab stop (roving tabindex), arrow keys, Home and End move between
// chips, a press shows one category ("Tất cả" shows all) and sets
// aria-pressed. The choice is not stored. The tooltip (the link's name,
// shown by CSS on hover and keyboard focus) is moved sideways so it stays
// inside the card.

const EDGE = 4;

function chipsOf(bar) {
  return Array.from(bar.querySelectorAll("button[data-cat]"));
}

function select(root, chips, chip) {
  const cat = chip.dataset.cat;
  for (const c of chips) {
    const on = c === chip;
    c.setAttribute("aria-pressed", String(on));
    c.tabIndex = on ? 0 : -1;
  }
  for (const box of root.querySelectorAll(".bm__cat")) box.hidden = Boolean(cat) && box.dataset.cat !== cat;
}

function move(chips, from, key) {
  const i = chips.indexOf(from);
  if (i < 0) return null;
  if (key === "ArrowRight" || key === "ArrowDown") return chips[(i + 1) % chips.length];
  if (key === "ArrowLeft" || key === "ArrowUp") return chips[(i - 1 + chips.length) % chips.length];
  if (key === "Home") return chips[0];
  if (key === "End") return chips[chips.length - 1];
  return null;
}

function keepInside(root, link) {
  const tip = link.querySelector(".bm__tip");
  if (!tip) return;
  tip.style.setProperty("--bm-shift", "0px");
  const box = root.getBoundingClientRect();
  const r = tip.getBoundingClientRect();
  if (!r.width) return;
  let shift = 0;
  if (r.left < box.left + EDGE) shift = box.left + EDGE - r.left;
  else if (r.right > box.right - EDGE) shift = box.right - EDGE - r.right;
  if (shift) tip.style.setProperty("--bm-shift", `${Math.round(shift)}px`);
}

function wire(root) {
  const bar = root.querySelector('[role="toolbar"]');
  const off = [];
  const on = (node, type, fn) => {
    node.addEventListener(type, fn);
    off.push(() => node.removeEventListener(type, fn));
  };
  if (bar) {
    const chips = chipsOf(bar);
    on(bar, "click", (e) => {
      const chip = e.target.closest("button[data-cat]");
      if (chip) select(root, chips, chip);
    });
    on(bar, "keydown", (e) => {
      const to = move(chips, e.target.closest("button[data-cat]"), e.key);
      if (!to) return;
      e.preventDefault();
      for (const c of chips) c.tabIndex = c === to ? 0 : -1;
      to.focus();
    });
    bar.hidden = false;
  }
  const tip = (e) => {
    const link = e.target.closest?.(".bm__a");
    if (link) requestAnimationFrame(() => keepInside(root, link));
  };
  on(root, "pointerover", tip);
  on(root, "focusin", tip);
  return () => off.forEach((f) => f());
}

export function init({ nodes }) {
  const done = nodes.map(wire);
  return () => done.forEach((f) => f());
}
