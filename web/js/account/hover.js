// The header's account button opens its panel under a mouse, like the other
// header menus of the QHome sites (contracts/header.md of qhome-network):
// after 80 ms, gone 250 ms after the mouse has left the button and the panel.
// A click, or anything done inside, keeps it open until a click outside, Esc
// or its close button, so it never shuts while somebody types. Touch and
// keyboard stay with the browser's own popover button. Narrower than 760 px the
// panel is a sheet over the page, which opens on a press only.

import { one } from "../core/dom.js";

const OPEN_MS = 80;
const CLOSE_MS = 250;
const ROOMY = "(min-width: 760px)";

export function hoverMenu(button, panel) {
  const roomy = window.matchMedia(ROOMY);
  let opening = 0;
  let closing = 0;
  let pinned = false;
  let pointer = "";

  const open = () => panel.matches(":popover-open");
  const stay = () => {
    clearTimeout(closing);
    closing = 0;
  };
  const leave = () => {
    if (pinned || closing) return;
    closing = setTimeout(() => panel.hidePopover(), CLOSE_MS);
  };
  const over = (el, e) => {
    const r = el.getBoundingClientRect();
    return e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
  };
  // by place and not by target: on the way down the pointer crosses the page
  const watch = (e) => {
    if (e.pointerType !== "mouse") return;
    if (over(button, e) || over(panel, e)) stay();
    else leave();
  };
  const show = () => {
    clearTimeout(opening);
    stay();
    if (open()) return;
    // one menu at a time: menu.js closes an open one on a click of its button
    one(".qh-m.qh-mo > button")?.click();
    // no scrim, and the header stays under the mouse (css/account.css)
    panel.dataset.hover = "";
    panel.showPopover();
    document.addEventListener("pointermove", watch);
    document.documentElement.addEventListener("pointerleave", leave);
  };

  button.addEventListener("pointerenter", (e) => {
    if (e.pointerType !== "mouse" || !roomy.matches || open()) return;
    opening = setTimeout(show, OPEN_MS);
  });
  button.addEventListener("pointerleave", () => clearTimeout(opening));
  button.addEventListener("pointerdown", (e) => {
    pointer = e.pointerType;
  });
  button.addEventListener("click", (e) => {
    // detail 0: the keyboard, which opens and closes as it always did
    const mouse = pointer === "mouse" && e.detail > 0;
    pointer = "";
    if (!mouse || !roomy.matches || (open() && !("hover" in panel.dataset))) return;
    e.preventDefault();
    show();
    pinned = true;
    stay();
  });
  const keep = () => {
    if (!("hover" in panel.dataset)) return;
    pinned = true;
    stay();
  };
  panel.addEventListener("pointerdown", keep);
  panel.addEventListener("focusin", keep);
  panel.addEventListener("beforetoggle", (e) => {
    if (e.newState !== "closed") return;
    clearTimeout(opening);
    stay();
    pinned = false;
    delete panel.dataset.hover;
    document.removeEventListener("pointermove", watch);
    document.documentElement.removeEventListener("pointerleave", leave);
  });
  const lang = one(".qh-m");
  if (lang) {
    new MutationObserver(() => {
      if (lang.classList.contains("qh-mo") && open()) panel.hidePopover();
    }).observe(lang, { attributes: true, attributeFilter: ["class"] });
  }
}
