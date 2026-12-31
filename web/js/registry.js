// The single list of features (ARCHITECTURE-D0 § 7). One entry per line;
// `cargo xtask lint` checks that the ids equal the files in features/, that
// every data-qd="<id>" in the templates is registered, and that every
// registered id has markup, is marked headless, or is marked stub.
// stub: true — the feature's task has not landed; main.js never loads it and
// the lint refuses the flag once its markup exists. R1-01 lists every R1
// feature here; only the coordinator adds or removes lines.
// when: "boot" (at start), "idle" (requestIdleCallback), "visible" (its
// markup scrolls into view), "interaction" (first pointer or key), "late"
// (3 s after load, then idle: background work such as the worker) or
// "ahead" (late, or the first scroll, or its markup in view, whichever comes
// first).

export const features = [
  { id: "theme", when: "boot", load: () => import("./features/theme.js") },
  { id: "effects", when: "boot", load: () => import("./features/effects.js") },
  { id: "lang", when: "boot", load: () => import("./features/lang.js") },
  { id: "clock", when: "boot", load: () => import("./features/clock.js") },
  { id: "status", when: "boot", load: () => import("./features/status.js") },
  { id: "idle", when: "idle", headless: true, load: () => import("./features/idle.js") },
  { id: "today", when: "visible", load: () => import("./features/today.js") },
  { id: "prices", when: "visible", load: () => import("./features/prices.js") },
  { id: "dudinh", when: "idle", load: () => import("./features/dudinh.js") },
  { id: "calendar", when: "visible", load: () => import("./features/calendar.js") },
  { id: "rain", when: "visible", load: () => import("./features/rain.js") },
  { id: "news", when: "visible", load: () => import("./features/news.js") },
  { id: "tips", when: "idle", load: () => import("./features/tips.js") },
  { id: "embed", when: "ahead", load: () => import("./features/embed.js") },
  { id: "search", when: "idle", load: () => import("./features/search.js") },
  { id: "controls", when: "interaction", load: () => import("./features/controls.js") },
  { id: "jump", when: "idle", load: () => import("./features/jump.js") },
  { id: "mascot", when: "idle", load: () => import("./features/mascot.js") },
  { id: "account", when: "idle", load: () => import("./features/account.js") },
  { id: "groups", when: "idle", load: () => import("./features/groups.js") },
  { id: "offline", when: "idle", load: () => import("./features/offline.js") },
  { id: "cardfx", when: "idle", headless: true, load: () => import("./features/cardfx.js") },
  { id: "glass", when: "late", headless: true, load: () => import("./features/glass.js") },
  { id: "scene", when: "late", load: () => import("./features/scene.js") },
  { id: "occasion", when: "idle", load: () => import("./features/occasion.js") },
  { id: "palette", when: "interaction", load: () => import("./features/palette.js") },
  { id: "pwa", when: "late", headless: true, load: () => import("./features/pwa.js") },
];
