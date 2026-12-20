// The wording of the page, read from the Fluent files (locales/<lang>/*.ftl)
// so that a spec never carries a copy of it: rewording a line in the
// locale files cannot break a check (R2-19; R2-18 rewords the hints,
// greetings, palette and PWA lines at the same time).
//
//   fluent("vi", "scenery")            -> "Ngắm cảnh"
//   fluent("en", "mascot-hi-ngo")      -> the English line
//
// Only single-line `key = value` messages and the `.attr = value` lines under
// them are read; a message with a select expression (`{ $n -> ...`) or a
// term reference other than `{ -brand }` is not text a spec can compare, and
// asking for it throws.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "../../..");
const cache = new Map();

/** Every message of a language: key -> text (attributes as "key.attr"). */
function load(lang) {
  if (cache.has(lang)) return cache.get(lang);
  const dir = path.join(ROOT, "locales", lang);
  const terms = {};
  const messages = {};
  const files = fs.readdirSync(dir).filter((f) => f.endsWith(".ftl")).sort();
  for (const file of files) {
    let key = null;
    for (const raw of fs.readFileSync(path.join(dir, file), "utf8").split("\n")) {
      const line = raw.trimEnd();
      let m = /^(-?[A-Za-z][\w-]*)\s*=\s*(.*)$/.exec(line);
      if (m) {
        key = m[1];
        (key.startsWith("-") ? terms : messages)[key] = m[2];
        continue;
      }
      m = /^\s+\.([\w-]+)\s*=\s*(.*)$/.exec(line);
      if (m && key) {
        messages[`${key}.${m[1]}`] = m[2];
        continue;
      }
      if (/^\s+\S/.test(line) && key && messages[key] !== undefined && !line.trim().startsWith(".")) {
        // a continuation line of a multi-line message
        messages[key] = `${messages[key]} ${line.trim()}`.trim();
      }
    }
  }
  for (const [k, v] of Object.entries(messages)) {
    messages[k] = v.replace(/\{\s*(-[\w-]+)\s*\}/g, (_, t) => terms[t] ?? `{ ${t} }`);
  }
  cache.set(lang, messages);
  return messages;
}

/** The text of message `key` in `lang`; throws when it is missing or has variants. */
export function fluent(lang, key) {
  const text = load(lang)[key];
  if (text === undefined) throw new Error(`locales/${lang}: no message "${key}"`);
  if (/\{\s*\$|->|\[\s*\w+\s*\]/.test(text)) throw new Error(`locales/${lang}: "${key}" has variables or variants; read it from the page`);
  return text.trim();
}

/** Whether the language has the message (for specs that skip an absent line). */
export function hasFluent(lang, key) {
  return load(lang)[key] !== undefined;
}
