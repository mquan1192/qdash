// Sign-in (1.9.0; owner, 28/12/2026). The page is the same for every visitor;
// /auth/qid.js (the sign-in library, components/head of base.html) asks
// /api/me and leaves the answer in window.qid. A guest costs nothing more
// than this file; for a signed-in visitor the panel and the pet are loaded
// (account/panel.js). <html data-me> marks a signed-in visitor; the mark is
// kept as qdash:me = "1" so that boot.js can keep the places of the button and
// the pet free before the first frame of the next visit. It proves nothing
// and unlocks nothing: every /api/pet answer needs the session.

import { root } from "../core/dom.js";
import { remove, set } from "../core/store.js";

export async function init({ nodes }) {
  const me = await window.qid;
  if (!me?.signed_in) {
    if (me) remove("me"); // no answer (offline): this page only
    delete root.dataset.me;
    return;
  }
  set("me", "1");
  root.dataset.me = "";
  const { start } = await import("../account/panel.js");
  await start(nodes[0], me);
}
