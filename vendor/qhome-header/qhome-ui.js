// Lựa chọn sáng tối và chữ to dùng chung cho mọi trang *.qhome.cloud (contracts/site.md, điều 13).
// Nạp trong <head>, không defer, trước CSS phụ thuộc chủ đề để lần vẽ đầu đã đúng màu.
(() => {
  const THEMES = {a: 'auto', l: 'light', d: 'dark'};
  const read = () => {
    const m = /(?:^|; )qhome_ui=([ald])([01])(?:;|$)/.exec(document.cookie);
    return m && {theme: THEMES[m[1]], big: m[2] === '1'};
  };
  const write = ({theme, big}) => {
    const key = Object.keys(THEMES).find((k) => THEMES[k] === theme) || 'a';
    const shared = /(^|\.)qhome\.cloud$/.test(location.hostname) ? '; Domain=qhome.cloud' : '';
    const secure = location.protocol === 'https:' ? '; Secure' : '';
    document.cookie = `qhome_ui=${key}${big ? 1 : 0}; Path=/; Max-Age=31536000; SameSite=Lax${shared}${secure}`;
  };
  window.qhomeUi = {read, write};
})();
