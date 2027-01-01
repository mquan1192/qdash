// Menu sổ xuống của header: rê chuột là mở; chạm và bàn phím vẫn mở được.
// Bản 2 (01/01/2027): chạm lại nút hoặc chạm ra ngoài thì đóng, cả trên Safari.
// Khuôn: <div class="qh-m"><button aria-expanded="false" aria-controls="x">…</button><div class="qh-bang" id="x">…</div></div>
// Chép nguyên file. Nạp bằng defer. Không có JavaScript thì CSS :focus-within vẫn mở được.
(() => {
  const OPEN_MS = 80;
  const CLOSE_MS = 250;
  const root = document.documentElement;
  const timers = new WeakMap();
  const pinned = new WeakSet();
  // Lần nhấn gần nhất. Không dùng pointerType của click: WebKit ghi "mouse" cả khi chạm.
  let press = null;
  const all = () => document.querySelectorAll('.qh-m.qh-mo');
  const isOpen = (m) => m.classList.contains('qh-mo');
  const button = (m) => m.querySelector(':scope > button');
  const set = (m, open) => {
    clearTimeout(timers.get(m));
    if (open) for (const other of all()) if (other !== m && !other.contains(m)) set(other, false);
    if (!open) pinned.delete(m);
    m.classList.toggle('qh-mo', open);
    button(m).setAttribute('aria-expanded', String(open));
  };
  const later = (m, open, ms) => {
    clearTimeout(timers.get(m));
    timers.set(m, setTimeout(() => set(m, open), ms));
  };
  const crossed = (e) => {
    const m = e.pointerType === 'mouse' && e.target.closest('.qh-m');
    return m && !m.contains(e.relatedTarget) ? m : null;
  };
  root.classList.add('qh-js');
  document.addEventListener('pointerover', (e) => {
    const m = crossed(e);
    if (!m) return;
    clearTimeout(timers.get(m));
    if (!isOpen(m)) later(m, true, OPEN_MS);
  });
  document.addEventListener('pointerout', (e) => {
    const m = crossed(e);
    if (!m) return;
    clearTimeout(timers.get(m));
    if (isOpen(m) && !pinned.has(m)) later(m, false, CLOSE_MS);
  });
  const closeOutside = (target, from) => {
    for (const m of all()) if (!m.contains(target) && !m.contains(from)) set(m, false);
  };
  document.addEventListener('pointerdown', (e) => {
    press = { type: e.pointerType, target: e.target };
  });
  // Chạm vào chỗ trống trên WebKit không sinh click. Vuốt để cuộn thì ra pointercancel, không đóng.
  document.addEventListener('pointerup', (e) => closeOutside(e.target, press && press.target));
  // Kéo một liên kết trên WebKit: lần bấm kế không có pointerdown, nên xóa lần nhấn cũ ngay lúc kéo.
  for (const type of ['pointercancel', 'dragstart']) document.addEventListener(type, () => { press = null; });
  document.addEventListener('click', (e) => {
    const type = press && press.type;
    const from = press && press.target;
    press = null;
    const m = e.target.closest('.qh-m');
    closeOutside(e.target, from);
    if (!m || !button(m).contains(e.target)) return;
    // Chuột: rê đã mở rồi, bấm thêm chỉ ghim lại. detail = 0 là bấm bằng bàn phím.
    if (type === 'mouse' && e.detail > 0) {
      set(m, true);
      pinned.add(m);
    } else {
      set(m, !isOpen(m));
    }
  });
  document.addEventListener('focusout', (e) => {
    const m = e.target.closest('.qh-m');
    if (m && isOpen(m) && e.relatedTarget && !m.contains(e.relatedTarget)) set(m, false);
  });
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    for (const m of all()) {
      const inside = m.contains(document.activeElement);
      set(m, false);
      if (inside) button(m).focus();
    }
  });
})();
