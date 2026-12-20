// The player page of the demo (R2-PLAN § 6): the clips in order with their
// Vietnamese captions, no concatenation tool needed. One static file, no
// script from outside; the captions come from clips.json, written next to it.

import fs from "node:fs";
import path from "node:path";

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

/** Merges `done` into clips.json (a run of some clips keeps the others) and writes index.html. */
export function writePlayer(dir, done) {
  const file = path.join(dir, "clips.json");
  let all = [];
  try {
    all = JSON.parse(fs.readFileSync(file, "utf8"));
  } catch {
    // first run
  }
  for (const d of done) {
    const row = { id: d.id, title: d.title, file: path.basename(d.file), seconds: Math.round(d.seconds * 10) / 10, phone: Boolean(d.phone), cues: d.cues };
    const at = all.findIndex((x) => x.id === row.id);
    if (at >= 0) all[at] = row;
    else all.push(row);
  }
  all.sort((a, b) => a.id.localeCompare(b.id));
  fs.writeFileSync(file, `${JSON.stringify(all, null, 1)}\n`);
  fs.writeFileSync(path.join(dir, "index.html"), page(all));
}

function page(clips) {
  const data = JSON.stringify(clips).replace(/</g, "\\u003c");
  const list = clips.map((c, i) => `<li><button type="button" data-i="${i}">${i + 1}. ${esc(c.title)}</button></li>`).join("\n");
  return `<!doctype html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>qdash: video giới thiệu</title>
<style>
:root { color-scheme: dark; font: 16px/1.45 system-ui, sans-serif; }
body { margin: 0; background: #10141c; color: #e8edf5; display: grid; grid-template-rows: auto 1fr auto; min-height: 100dvh; }
header { padding: 14px 20px; display: flex; gap: 16px; align-items: center; flex-wrap: wrap; }
h1 { font-size: 1.05rem; margin: 0; font-weight: 600; }
ol { list-style: none; margin: 0; padding: 0; display: flex; gap: 8px; flex-wrap: wrap; }
button { font: inherit; color: inherit; background: #1d2433; border: 1px solid #34405a; border-radius: 8px; padding: 6px 12px; cursor: pointer; }
button[aria-current="true"] { background: #2e4a86; border-color: #6c92e6; }
main { display: grid; place-items: center; padding: 0 20px; min-height: 0; }
video { max-width: 100%; max-height: calc(100dvh - 150px); border-radius: 10px; background: #000; }
footer { padding: 14px 20px 22px; text-align: center; min-height: 3.2em; }
#cap { font-size: 1.1rem; margin: 0; }
#state { opacity: .7; font-size: .85rem; margin: 4px 0 0; }
</style>
</head>
<body>
<header><h1>qdash: video giới thiệu</h1><nav aria-label="Các đoạn"><ol>
${list}
</ol></nav></header>
<main><video id="v" controls playsinline muted preload="auto"></video></main>
<footer><p id="cap" role="status" aria-live="polite"></p><p id="state"></p></footer>
<script>
const clips = ${data};
const v = document.getElementById("v");
const cap = document.getElementById("cap");
const state = document.getElementById("state");
const buttons = Array.from(document.querySelectorAll("button[data-i]"));
let i = 0;
function load(n, play) {
  i = n;
  v.src = clips[i].file;
  buttons.forEach((b, k) => (b.getAttribute("aria-current") !== String(k === i) ? b.setAttribute("aria-current", String(k === i)) : 0));
  state.textContent = "Đoạn " + (i + 1) + " / " + clips.length + " · " + clips[i].title;
  cap.textContent = "";
  if (play) v.play().catch(() => {});
}
v.addEventListener("timeupdate", () => {
  let text = "";
  for (const c of clips[i].cues) if (c.t <= v.currentTime) text = c.text;
  if (cap.textContent !== text) cap.textContent = text;
});
v.addEventListener("ended", () => { if (i + 1 < clips.length) load(i + 1, true); });
buttons.forEach((b) => b.addEventListener("click", () => load(Number(b.dataset.i), true)));
load(0, false);
</script>
</body>
</html>
`;
}
