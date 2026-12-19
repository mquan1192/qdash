// One moving thing over the sky at a time (R2-PLAN § 2.3, § 2.4; task
// R2-11): a scene actor (features/scene.js, .scene__life) or the occasion
// effect (features/occasion.js, .scene__fx). Each asks free() before it
// starts; the boxes it clones are its claim and leave with it, so there is
// nothing to release and no second timer. A scene probe (measured, not yet
// flying) does not count.

export function free() {
  return !document.querySelector(".scene__life > :not(.is-probe), .scene__fx > *");
}
