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
(function(){var d=document.documentElement,a=d.dataset,s=null;try{s=window.localStorage}catch(e){}try{a.firstFrame="";requestAnimationFrame(function(){setTimeout(function(){d.removeAttribute("data-first-frame")})})}catch(e){d.removeAttribute("data-first-frame")}try{a.landing="";var z=0;["wheel","touchmove","keydown"].forEach(function(t){addEventListener(t,function(e){if(!e.key||/^( |Arrow|Page|Home|End)/.test(e.key))z=1},{passive:true,capture:true})});addEventListener("hashchange",function(){try{sessionStorage.removeItem("qdash:at")}catch(e){}});var l=function(i){requestAnimationFrame(function(){setTimeout(function(){try{var n=performance.getEntriesByType("navigation")[0],k=n&&n.type==="reload"?(sessionStorage.getItem("qdash:at")||"").split(" "):[sessionStorage.removeItem("qdash:at")],e=document.getElementById(k[2]===location.pathname&&k[0]||location.hash.slice(1)),f=e&&e.closest(".pg"),y=innerHeight/2,b;if(f&&!z){if(k[2]===location.pathname)scrollBy({top:f.getBoundingClientRect().top-k[1],behavior:"instant"});b=f.getBoundingClientRect();if(b.top>y||b.bottom<=y)e.scrollIntoView({behavior:"instant"})}}catch(x){}if(f&&i&&!z)l(0);else d.removeAttribute("data-landing")})})};addEventListener("DOMContentLoaded",function(){l(1)})}catch(e){d.removeAttribute("data-landing")}function g(k){try{return s?s.getItem("qdash:"+k):null}catch(e){return null}}try{var n=+a.rendered;if(n&&Date.now()/1e3-n>120)a.shell="old";var c=window.qhomeUi&&window.qhomeUi.read(),p=c?c.theme:g("theme"),t=p==="light"||p==="dark"?p:"",r=+a.sunrise,u=+a.sunset;if(!t){if(r&&u&&u>r){var x=((Date.now()/1e3-r)%86400+86400)%86400;t=x<u-r?"light":"dark"}else{t=matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light"}}a.theme=t;a.themePref=t===p?p:"auto";if(t!==a.themeAuto&&window.MutationObserver){var j=function(f){var e=document.getElementById("qd-scene-alt");if(!e||!f&&!e.nextSibling&&!e.parentNode.nextSibling)return 0;e.parentNode.replaceChild(e.content,e);return 1},o=new MutationObserver(function(){if(j())o.disconnect()});o.observe(d,{childList:true,subtree:true});document.addEventListener("DOMContentLoaded",function(){o.disconnect();j(1)})}var m=matchMedia("(prefers-reduced-motion: reduce)").matches;a.motion=g("effects")==="off"?"off":m?"reduced":"full";if(g("mascot")==="off")a.mascot="off";if(g("me")&&"account"in a)a.me="";a.big=(c?c.big:g("big")==="on")?"on":"off";a.entrance=""}catch(e){}try{if(/Mac|iP(hone|ad|od)/.test(navigator.platform))a.keys="mac"}catch(e){}})();
