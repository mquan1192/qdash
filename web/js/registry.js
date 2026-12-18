// The single list of features (ARCHITECTURE-D0 § 7). One entry per line;
// `cargo xtask lint` checks that the ids equal the files in features/, that
// every data-qd="<id>" in the templates is registered, and that every
// registered id has markup or is marked headless.
// when: "boot" (at start), "idle" (requestIdleCallback), "visible" (its
// markup scrolls into view) or "interaction" (first pointer or key).

export const features = [
  { id: "theme", when: "boot", load: () => import("./features/theme.js") },
  { id: "effects", when: "boot", load: () => import("./features/effects.js") },
  { id: "lang", when: "boot", load: () => import("./features/lang.js") },
  { id: "clock", when: "boot", load: () => import("./features/clock.js") },
  { id: "status", when: "boot", load: () => import("./features/status.js") },
  { id: "idle", when: "idle", headless: true, load: () => import("./features/idle.js") },
];
