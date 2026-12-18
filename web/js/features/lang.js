// Language switch: the URL is the language (/ and /en/); the link works
// without script. With script, the choice is remembered in the one cookie
// qdash uses, so that / sends an English reader to /en/ next time.

export function init({ nodes }) {
  for (const link of nodes) {
    link.addEventListener("click", () => {
      const lang = link.dataset.lang === "en" ? "en" : "vi";
      const secure = window.location.protocol === "https:" ? "; Secure" : "";
      document.cookie = `qdash_lang=${lang}; Path=/; Max-Age=31536000; SameSite=Lax${secure}`;
    });
  }
}
