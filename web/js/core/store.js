// Browser storage behind one prefix (ARCHITECTURE-D0 § 7): every key is
// "qdash:<name>"; nothing ever clears storage wholesale. Storage may be
// missing or full (private mode): reads give null, writes are dropped.

const PREFIX = "qdash:";

function area() {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

export function get(name) {
  try {
    const s = area();
    return s ? s.getItem(PREFIX + name) : null;
  } catch {
    return null;
  }
}

export function set(name, value) {
  try {
    const s = area();
    if (s) s.setItem(PREFIX + name, String(value));
  } catch {
    // Quota or private mode: the choice lasts for this page only.
  }
}

export function remove(name) {
  try {
    const s = area();
    if (s) s.removeItem(PREFIX + name);
  } catch {
    // Same as set().
  }
}
