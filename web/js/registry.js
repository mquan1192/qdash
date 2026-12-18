// The single list of features (ARCHITECTURE-D0 § 7). One entry per line;
// `cargo xtask lint` checks that the ids equal the files in features/, that
// every data-qd="<id>" in the templates is registered, and that every
// registered id has markup, is marked headless, or is marked stub.
// stub: true — the feature's task has not landed; main.js never loads it and
// the lint refuses the flag once its markup exists. R1-01 lists every R1
// feature here; only the coordinator adds or removes lines.
// when: "boot" (at start), "idle" (requestIdleCallback), "visible" (its
// markup scrolls into view) or "interaction" (first pointer or key).

export const features = [
  { id: "theme", when: "boot", load: () => import("./features/theme.js") },
  { id: "effects", when: "boot", load: () => import("./features/effects.js") },
  { id: "lang", when: "boot", load: () => import("./features/lang.js") },
  { id: "clock", when: "boot", load: () => import("./features/clock.js") },
  { id: "status", when: "boot", load: () => import("./features/status.js") },
  { id: "idle", when: "idle", headless: true, load: () => import("./features/idle.js") },
  { id: "today", when: "visible", stub: true, load: () => import("./features/today.js") },
  { id: "prices", when: "visible", stub: true, load: () => import("./features/prices.js") },
  { id: "dudinh", when: "visible", stub: true, load: () => import("./features/dudinh.js") },
  { id: "calendar", when: "visible", stub: true, load: () => import("./features/calendar.js") },
  { id: "rain", when: "visible", stub: true, load: () => import("./features/rain.js") },
  { id: "news", when: "visible", stub: true, load: () => import("./features/news.js") },
  { id: "bookmarks", when: "visible", stub: true, load: () => import("./features/bookmarks.js") },
  { id: "embed", when: "visible", stub: true, load: () => import("./features/embed.js") },
  { id: "search", when: "interaction", stub: true, load: () => import("./features/search.js") },
  { id: "controls", when: "interaction", stub: true, load: () => import("./features/controls.js") },
  { id: "jump", when: "idle", stub: true, load: () => import("./features/jump.js") },
  { id: "mascot", when: "idle", stub: true, load: () => import("./features/mascot.js") },
  { id: "groups", when: "idle", stub: true, load: () => import("./features/groups.js") },
  { id: "offline", when: "idle", stub: true, load: () => import("./features/offline.js") },
];
