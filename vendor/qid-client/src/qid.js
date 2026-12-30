// Nạp trong mọi trang: <script src="/auth/qid.js" defer></script>
// Đặt <html data-qid="in|out"> khi biết người xem đã đăng nhập chưa; `await window.qid` cho email, tên.
(() => {
  let touched = false;
  for (const e of ['keydown', 'pointerdown']) {
    addEventListener(e, () => { touched = true; }, {capture: true, once: true, passive: true});
  }
  const guest = {signed_in: false};
  const me = () => fetch('/api/me', {cache: 'no-store'})
    .then((r) => (r.ok ? r.json() : guest))
    .catch(() => guest);
  const word = (m) => (m.signed_in ? 'in' : 'out');
  const root = document.documentElement;
  window.qid = me().then((m) => {
    if (m.try_sso && !touched && self === top) {
      const here = location.pathname + location.search + location.hash;
      location.replace('/auth/login?im=1&next=' + encodeURIComponent(here));
      return new Promise(() => {});
    }
    root.dataset.qid = word(m);
    return m;
  });
  // Nút quay lại có thể hiện bản chụp của lúc còn đăng nhập.
  addEventListener('pageshow', (e) => {
    if (e.persisted) me().then((m) => { if (word(m) !== root.dataset.qid) location.reload(); });
  });
})();
