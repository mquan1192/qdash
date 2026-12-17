// RQ-04 sky bench helper, loaded with `defer` by every prototype.
// Exposes window.__sky.setTheme(theme) and window.__sky.fireStar() for bench.cjs.
(() => {
  const root = document.documentElement;
  const query = new URLSearchParams(location.search);
  const api = (window.__sky = window.__sky || {});

  // A canvas sky has to be redrawn by script; CSS and SVG skies restyle themselves.
  api.setTheme = (theme) => {
    root.dataset.theme = theme;
    if (api.draw) api.draw();
  };

  api.fireStar = () => Promise.resolve();
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (query.get('star') === '1' && root.dataset.sky === 'night' && !still) {
    const star = document.createElement('i');
    star.className = 'shoot';
    document.querySelector('.hero').append(star);
    // One flight: no fill, so nothing stays animated or promoted afterwards.
    api.fireStar = () => star.animate(
      [
        { transform: 'translate3d(0,0,0) rotate(-24deg)', opacity: 0 },
        { opacity: 1, offset: 0.15 },
        { transform: 'translate3d(-46vmin,20vmin,0) rotate(-24deg)', opacity: 0 },
      ],
      { duration: 900, easing: 'cubic-bezier(.2,.6,.3,1)' },
    ).finished;
    // "Occasional": every 30 to 60 s. bench.cjs fires one flight itself inside its trace window.
    const schedule = () => setTimeout(() => { api.fireStar(); schedule(); }, 30000 + Math.random() * 30000);
    schedule();
  }
})();
