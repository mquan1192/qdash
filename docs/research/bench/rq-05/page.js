// RQ-05 bench page helper: turns the query string into mode attributes on <html>
// and exposes the two state changes the bench triggers. No inline script or style.
//   mode=solid|frosted|refract|prerender   refract=today,hdr,pal   map=asset|turb|svgchain
//   blur=6   palette=open   theme=light|dark
'use strict';
(() => {
  const q = new URLSearchParams(location.search);
  const root = document.documentElement;
  root.dataset.mode = q.get('mode') || 'frosted';
  root.dataset.theme = q.get('theme') || 'light';
  if (q.get('refract')) root.dataset.refract = q.get('refract').replace(/,/g, ' ');
  if (q.get('map')) root.dataset.map = q.get('map');
  if (q.get('blur')) root.dataset.blur = q.get('blur');
  if (q.get('palette')) root.dataset.palette = q.get('palette');
  const setTheme = (value) => { root.dataset.theme = value; };
  const setPalette = (open) => { if (open) root.dataset.palette = 'open'; else delete root.dataset.palette; };
  window.__lg = { setTheme, setPalette };
  addEventListener('DOMContentLoaded', () => {
    document.getElementById('b-theme').addEventListener('click', () => setTheme(root.dataset.theme === 'dark' ? 'light' : 'dark'));
    document.getElementById('b-pal').addEventListener('click', () => setPalette(root.dataset.palette !== 'open'));
  });
})();
