// The account panel, the egg and the pet of a signed-in visitor
// (components/account.html, components/pet.html). Loaded by
// features/account.js for signed-in visitors only.
//
// The birth year stays here: it is turned into a con giáp with the table of
// Tết dates in the markup (qplat-astro, one base-36 digit per year: days
// after 20 January), and only the con giáp and the pet's name are sent. The
// year of the animal turns at Tết, so the panel asks "born before Tết?" with
// that year's date.
//
// The drawing comes as a document (XMLHttpRequest), never as an HTML string:
// Trusted Types stay enforced.

import { all, fill, one, root, text } from "../core/dom.js";
import { remove } from "../core/store.js";
import { behaviour } from "../features/mascot.js";
import { hoverMenu } from "./hover.js";
import { hatch, tricks } from "./tricks.js";

const SVG = "http://www.w3.org/2000/svg";

function drawing(url) {
  return new Promise((resolve, reject) => {
    const x = new XMLHttpRequest();
    x.open("GET", url);
    x.responseType = "document";
    x.timeout = 10000;
    x.onload = () => (x.status === 200 && x.responseXML ? resolve(document.importNode(x.responseXML.documentElement, true)) : reject(new Error(`${url}: ${x.status}`)));
    x.onerror = x.ontimeout = () => reject(new Error(`${url}: no answer`));
    x.send();
  });
}

/** The answer of `path`; a lost session is an error with `expired`. */
async function call(method = "GET", body, path = "/api/pet") {
  const r = await fetch(path, {
    method,
    cache: "no-store",
    headers: body ? { "content-type": "application/json" } : {},
    body: body && JSON.stringify(body),
    signal: AbortSignal.timeout(10000),
  });
  const answer = r.ok ? await r.json() : null;
  if (!answer || answer.signed_in === false) {
    throw Object.assign(new Error(`${path}: ${r.status}`), { expired: r.ok || r.status === 401 });
  }
  return answer;
}

/** Before a change: another tab may have ended or changed the sign-in. */
async function still(me) {
  const now = await call("GET", undefined, "/api/me");
  if (now.email === me.email) return;
  window.location.reload();
  throw new Error("another account");
}

/** Position of the con giáp of a birth year in data-signs (0: Tý). */
export function signOf(year, beforeTet) {
  return (((year - (beforeTet ? 1 : 0) - 4) % 12) + 12) % 12;
}

/** Tết of `year` as a UTC date, from the table that starts at `first`. */
export function tetOf(table, first, year) {
  const n = parseInt(table[year - first], 36);
  return Number.isNaN(n) ? null : new Date(Date.UTC(year, 0, 20 + n));
}

export async function start(panel, me) {
  const button = one(".chip--me");
  if (button) hoverMenu(button, panel);
  const words = panel.dataset;
  const part = (name) => one(`[data-me="${name}"]`, panel);
  const signs = words.signs.split("|").map((s) => s.split(":"));
  const form = part("form");
  const [year, before] = [part("year"), part("before")];
  const box = one(".pet");
  let pet = null;
  let alive = false;
  let busy = false;

  text(part("who"), me.name || me.email);
  text(part("email"), me.name ? me.email : "");
  for (const el of all('[data-me="initial"]')) text(el, Array.from(me.name || me.email || "?")[0].toUpperCase());

  const petName = () => {
    if (pet.name) return pet.name;
    const [, long] = signs.find(([key]) => key === pet.sign);
    return fill(words.noname, { sign: long.split(" (")[0] });
  };

  const askYear = (on) => {
    year.hidden = year.disabled = !on;
    part("change").hidden = on;
  };

  const show = async (answer) => {
    const fresh = Boolean(answer.pet && root.dataset.pet === "egg");
    pet = answer.pet;
    form.hidden = false;
    if (!pet) {
      form.reset();
      askYear(true);
      guess();
      root.dataset.pet = "egg";
      return;
    }
    form.elements.name.value = pet.name;
    text(part("save"), words.save);
    askYear(false);
    if (fresh) {
      // an animal switched off before (the old mascot) does not hide the pet
      remove("mascot");
      delete root.dataset.mascot;
      one(".row--pet")?.setAttribute("aria-pressed", "true");
    }
    if (!box) return; // the 404 page has the panel, not the card
    const name = petName();
    box.setAttribute("aria-label", fill(words.open, { name }));
    text(one('[data-me="hello"]'), fill(words.hello, { name }));
    const missing = (error) => console.warn("qdash: account", error);
    const [animal, wears] = await Promise.all([drawing(answer.art).catch(missing), answer.wears && drawing(answer.wears).catch(missing)]);
    if (!animal) {
      // stored, only not drawn: no egg, which would ask for the year again
      delete root.dataset.pet;
      return;
    }
    const acc = document.createElementNS(SVG, "g");
    acc.id = "acc";
    if (wears) acc.append(wears);
    one("svg", box).replaceChildren(animal, acc);
    const reveal = () => {
      root.dataset.pet = "on";
    };
    if (fresh) {
      // the egg just hatched: let its owner see it
      if (panel.matches(":popover-open")) panel.hidePopover();
      await hatch(one(".pet-egg"), box, reveal);
      box.focus();
    } else reveal();
    if (!alive) behaviour(box, tricks(box));
    alive = true;
  };

  // the birth year, its Tết and the animal it gives
  const hatchWord = part("save").textContent;
  const first = Number(words.first);
  const last = Number(root.dataset.today.slice(0, 4));
  const bad = fill(words.badYear, { from: first, to: last });
  function guess() {
    if (!pet) text(part("save"), hatchWord);
    const typed = form.elements.year.value;
    const y = Number(typed);
    const ok = /^\d{4}$/.test(typed) && y >= first && y <= last;
    form.elements.year.setCustomValidity(ok || typed.length < 4 ? "" : bad);
    before.hidden = before.disabled = !ok;
    const date = ok && tetOf(words.tet, first, y);
    if (date) {
      const day = date.toLocaleDateString(root.lang === "vi" ? "vi" : "en-GB", { timeZone: "UTC", day: "numeric", month: root.lang === "vi" ? "numeric" : "long", year: "numeric" });
      text(part("tet"), fill(words.tetLine, { year: y, date: day }));
    }
    const side = form.elements.before.value;
    const sign = ok && side ? signs[signOf(y, side === "1")] : null;
    text(part("is"), sign ? fill(words.is, { sign: sign[1] }) : "");
    return sign?.[0];
  }
  form.addEventListener("input", (e) => {
    if (e.target.name !== "name") guess();
  });

  const run = async (work, done, failed = words.failed) => {
    if (busy) return;
    busy = true;
    part("again").hidden = true;
    try {
      await show(await work());
      text(part("status"), done);
      return true;
    } catch (error) {
      console.warn("qdash: account", error);
      text(part("status"), error.expired ? words.expired : failed);
      part("again").hidden = !error.expired;
      return false;
    } finally {
      busy = false;
    }
  };

  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    const chosen = year.hidden ? null : guess();
    if (!chosen && !year.hidden) return;
    const name = form.elements.name.value;
    await run(async () => {
      await still(me);
      // a new name only: the animal is the stored one, not this tab's
      const sign = chosen || (await call()).pet?.sign || pet.sign;
      return call("PUT", { sign, name });
    }, words.saved);
  });
  part("change").addEventListener("click", () => {
    askYear(true);
    form.elements.year.focus();
  });
  const sure = one("#qd-me-sure", panel);
  const ask = (on) => {
    sure.hidden = !on;
    part("delete").setAttribute("aria-expanded", String(on));
    (on ? part("keep") : part("delete")).focus();
  };
  part("delete").addEventListener("click", () => ask(sure.hidden));
  part("keep").addEventListener("click", () => ask(false));
  part("yes").addEventListener("click", async () => {
    const gone = await run(async () => {
      await still(me);
      return call("DELETE");
    }, words.deleted);
    if (gone) ask(false);
  });
  panel.addEventListener("toggle", (e) => {
    if (!form.hidden) {
      text(part("status"), "");
      part("again").hidden = true;
    }
    if (e.newState !== "closed") return;
    if (pet) askYear(false);
    sure.hidden = true;
    part("delete").setAttribute("aria-expanded", "false");
  });

  // without the first answer the form stays hidden: it could replace a pet
  await run(() => call(), "", words.offline);
}
