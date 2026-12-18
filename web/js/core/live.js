// Live cards (R1-PLAN § 1 convention 2; owner task R1-02): the server renders
// each card complete with data-qd-src="<source>", data-state and its facts;
// this module polls /api/*?lang= through core/api.js, writes text.<key>
// into [data-qd-text="<key>"], sets data-state, continues ages (A7) and
// wires "Thử lại". Stub: the final interface, nothing runs until R1-02.

/**
 * Keeps every `[data-qd-src]` card of `root` that one `/api/*` answer
 * feeds up to date: `url` is the endpoint with `?lang=`, `parts` maps
 * a `data-qd-src` value to the answer's envelope key. Returns a dispose
 * function.
 */
export function watch(url, everySeconds, parts, root = document) {
  void url;
  void everySeconds;
  void parts;
  void root;
  return () => {};
}

/** Applies one envelope (state, age, `text`) to the card `node`. */
export function apply(node, envelope) {
  void node;
  void envelope;
}
