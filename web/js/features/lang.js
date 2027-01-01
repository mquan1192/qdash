// Language menu of the header (and the row of the control sheet): the URL is the language (/ and /en/); the link
// works without script. With script, the choice is remembered in the cookie
// qdash_lang, so that / sends an English reader to /en/ next time.

// The header shows the menu from this width (css/header.css); a narrower window
// has the plain links of the control sheet.
const ROOMY = "(min-width: 820px)";

export function init({ nodes }) {
  // The header's drop-down menu (hover opens it; tap and keyboard too),
  // copied from the shared header of the QHome sites. Without it CSS still
  // opens the menu on hover and focus (css/header.css). Fetched only where the
  // menu is on the screen, so a phone makes no request for it.
  const roomy = window.matchMedia(ROOMY);
  const menu = () => {
    if (roomy.matches) import("../vendor/menu.js").catch(() => {});
  };
  menu();
  roomy.addEventListener("change", menu);
  for (const link of nodes) {
    link.addEventListener("click", () => {
      const lang = link.dataset.lang === "en" ? "en" : "vi";
      const secure = window.location.protocol === "https:" ? "; Secure" : "";
      document.cookie = `qdash_lang=${lang}; Path=/; Max-Age=31536000; SameSite=Lax${secure}`;
    });
  }
  return () => roomy.removeEventListener("change", menu);
}
