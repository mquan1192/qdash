// Nạp trong mọi trang: <script src="/auth/qid.js" defer></script>
// Đặt <html data-qid="in|out"> khi biết người xem đã đăng nhập chưa; `await window.qid` cho email, tên.
// Mỗi lần đặt thì phát `qid:change` ở document, `event.detail` giống kết quả của window.qid.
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
  const show = (m) => {
    root.dataset.qid = word(m);
    document.dispatchEvent(new CustomEvent('qid:change', {detail: m}));
    return m;
  };
  // Hỏi nơi đăng nhập trong khung ẩn. false: khung bị CSP của trang chặn, hoặc quá 6 giây.
  const ask = () => new Promise((done) => {
    const f = document.createElement('iframe');
    const end = (ok) => {
      clearTimeout(late);
      document.removeEventListener('securitypolicyviolation', blocked);
      f.remove();
      done(ok);
    };
    const blocked = (e) => { if (/^(frame|child|default)-src/.test(e.effectiveDirective)) end(false); };
    const late = setTimeout(end, 6000, false);
    document.addEventListener('securitypolicyviolation', blocked);
    f.style.setProperty('display', 'none', 'important');
    f.src = '/auth/login?im=frame';
    // Chờ thêm một nhịp: có trình duyệt báo khung đã tải xong trước khi báo CSP chặn.
    f.onload = () => setTimeout(end, 50, true);
    root.append(f);
  });
  window.qid = me().then(async (m) => {
    if (!m.try_sso || touched || self !== top) return show(m);
    if (m.frame) {
      const ok = await ask();
      m = await me();
      // Vẫn nên hỏi tức là trạm trục trặc: đi cả trang như trước khi có trạm. Lượt đó chỉ có một.
      if (!ok || !m.try_sso || touched) return show(m);
    }
    const here = location.pathname + location.search + location.hash;
    location.replace('/auth/login?im=1&next=' + encodeURIComponent(here));
    return new Promise(() => {});
  });
  // Nút quay lại có thể hiện bản chụp của lúc còn đăng nhập.
  addEventListener('pageshow', (e) => {
    if (e.persisted) me().then((m) => { if (word(m) !== root.dataset.qid) location.reload(); });
  });
})();
