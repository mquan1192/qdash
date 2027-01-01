// Sign-in (1.9.0; owner, 28/12/2026). The page is the same for every visitor;
// /auth/qid.js (the sign-in library) asks /api/me and leaves the answer in
// window.qid. A visitor signed in on another QHome site is asked about in a
// hidden frame first (`try_sso`), so the page stands still and window.qid
// resolves with the final answer; until then the button's place is held
// (css/account.css). It is fetched here and not by the page's head, where a
// server that does not answer would hold back every other script. A guest costs
// nothing more than these two files; for a signed-in visitor the panel and the
// pet are loaded (account/panel.js). <html data-me> marks a signed-in visitor; the mark is
// kept as qdash:me = "1" so that boot.js can keep the places of the button and
// the pet free before the first frame of the next visit. It proves nothing
// and unlocks nothing: every /api/pet answer needs the session.

import { root } from "../core/dom.js";
import { remove, set } from "../core/store.js";

export async function init({ nodes }) {
  await import("/auth/qid.js").catch(() => {});
  const me = await window.qid;
  if (!me?.signed_in) {
    delete root.dataset.me;
    // only an answer of the server has try_sso; without one (offline) the
    // library says "guest" too: the mark stays, no button is offered
    if (me && "try_sso" in me) remove("me");
    else delete root.dataset.qid;
    return;
  }
  set("me", "1");
  root.dataset.me = "";
  const { start } = await import("../account/panel.js");
  await start(nodes[0], me);
}
