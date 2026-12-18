// Prices card and the first-screen price strip (B8, B8a; R1-12). The server
// renders every row complete (data-qd-src="markets.<row>", data-state, the
// age data); this module keeps them live through core/live.js: it reads
// /api/markets?lang= every few minutes, writes each row's `text`, sets its
// own state and continues its age. The same answer also feeds the Đu đỉnh
// nodes (features/dudinh.js adds the pulse). One poller per endpoint, so
// this module watches every node the answer feeds.

import { island } from "../core/dom.js";
import { watch } from "../core/live.js";

/** data-qd-src → the answer's envelope. */
export const PARTS = {
  "markets.usd": "usd",
  "markets.gold": "gold",
  "markets.fuel": "fuel",
  dudinh: "dudinh",
};

export function init() {
  const m = island().markets;
  if (!m || !m.url) return undefined;
  return watch(m.url, m.every_s || 300, PARTS, document);
}
