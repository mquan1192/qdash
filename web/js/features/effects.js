// The "Hiệu ứng" switch (A5): every decorative motion on or off, remembered
// as qdash:effects. The motion state itself lives in core/motion.js.

import { effectsOn, setEffects, subscribe } from "../core/motion.js";

export function init({ nodes }) {
  const show = () => {
    for (const b of nodes) b.setAttribute("aria-pressed", String(effectsOn()));
  };
  for (const b of nodes) {
    b.addEventListener("click", () => {
      setEffects(!effectsOn());
      show();
    });
  }
  window.addEventListener("storage", (event) => {
    if (event.key === "qdash:effects") {
      setEffects(effectsOn());
      show();
    }
  });
  subscribe(show);
  show();
}
