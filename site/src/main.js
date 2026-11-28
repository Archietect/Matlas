// The few things the site does in the browser: the theme, the menu, the
// download page for the visitor's system, and the
// guide's "On this page".
(() => {
  const root = document.documentElement;
  const base = (document.querySelector('link[rel=stylesheet]')?.getAttribute('href') || '/assets/style.css').replace(/\/assets\/style\.css$/, '');

  // Theme: the system's until the visitor picks one.
  const dark = () => (root.dataset.theme ? root.dataset.theme === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches);
  document.querySelector('.theme-btn')?.addEventListener('click', () => {
    const t = dark() ? 'light' : 'dark';
    root.dataset.theme = t;
    try { localStorage.setItem('massif-theme', t); } catch (e) {}
  });

  // On narrow screens, the menu and the guide's drawer: one open at a time,
  // the page under it still, closed by Escape, a link or the backdrop.
  const panels = [];
  const panel = (el, buttons, focus) => {
    if (!el) return;
    const set = (open) => {
      if (open) panels.forEach((p) => p !== self && p.set(false));
      el.hidden = !open;
      buttons.forEach((b) => b.setAttribute('aria-expanded', String(open)));
      root.classList.toggle('locked', panels.some((p) => !p.el.hidden));
    };
    const self = { el, set };
    panels.push(self);
    buttons.forEach((b) => b.addEventListener('click', () => { set(el.hidden); if (!el.hidden && focus) focus(b); }));
    el.addEventListener('click', (e) => { if (e.target === el || e.target.closest('a[href]')) set(false); });
    return self;
  };
  panel(document.getElementById('sheet'), [...document.querySelectorAll('.menu-btn')]);
  const drawer = document.getElementById('guide-drawer');
  panel(drawer, [...document.querySelectorAll('.guide-open, .guide-find')], (b) => {
    if (b.classList.contains('guide-find')) drawer.querySelector('[data-search]')?.focus();
    else drawer.querySelector('.side [aria-current]')?.scrollIntoView({ block: 'center' });
  });
  drawer?.querySelector('.drawer-close')?.addEventListener('click', () => panels.find((p) => p.el === drawer).set(false));
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') panels.forEach((p) => !p.el.hidden && p.set(false)); });
  // Back to a wide window: nothing stays open behind the layout.
  matchMedia('(min-width: 901px)').addEventListener?.('change', (m) => m.matches && panels.forEach((p) => p.set(false)));

  // The visitor's system, when it is one Massif runs on.
  const ua = navigator.userAgent;
  const platform = (navigator.userAgentData?.platform || navigator.platform || '').toLowerCase();
  const mobile = /android|iphone|ipad|ipod/i.test(ua) || (navigator.maxTouchPoints > 1 && /mac/.test(platform));
  const os = mobile ? '' : /win/.test(platform) || /windows/i.test(ua) ? 'windows' : /mac/.test(platform) || /mac os/i.test(ua) ? 'macos' : /linux|x11/.test(platform) || /linux/i.test(ua) ? 'linux' : '';

  const card = os && document.querySelector(`.os-card[data-os="${os}"]`);
  if (card) {
    card.classList.add('mine');
    card.parentElement.prepend(card);
    const label = document.createElement('span');
    label.className = 'platform-label';
    label.textContent = 'Your platform';
    card.querySelector('.os-head').append(label);
  }

  const showStartupHelp = () => {
    if (location.hash === '#if-massif-does-not-start') {
      const help = document.querySelector('.download-help');
      if (help) help.open = true;
    }
  };
  showStartupHelp();
  addEventListener('hashchange', showStartupHelp);

  // The guide's "On this page" follows the reading.
  const toc = document.querySelectorAll('.toc a');
  if (toc.length && 'IntersectionObserver' in window) {
    const heads = [...toc].map((a) => document.getElementById(decodeURIComponent(a.hash.slice(1)))).filter(Boolean);
    const seen = new Set();
    const io = new IntersectionObserver((es) => {
      es.forEach((e) => (e.isIntersecting ? seen.add(e.target) : seen.delete(e.target)));
      const first = heads.find((h) => seen.has(h));
      if (first) toc.forEach((a) => a.classList.toggle('on', a.hash === '#' + first.id));
    }, { rootMargin: '-70px 0px -60% 0px' });
    heads.forEach((h) => io.observe(h));
  }
  // The guide's search: titles first, then headings, then the text.
  const boxes = document.querySelectorAll('[data-search]');
  if (boxes.length) {
    let index = null;
    const load = () => index || (index = fetch(`${base}/assets/search.json`).then((r) => r.json()).catch(() => []));
    const escH = (s) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
    const mark = (s, q) => escH(s).replace(new RegExp(`(${q.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'ig'), '<mark>$1</mark>');
    const find = (pages, q) => {
      const lq = q.toLowerCase(), out = [];
      for (const p of pages) {
        if (p.t.toLowerCase().includes(lq)) out.push({ score: 100 - p.t.length / 10, u: p.u, g: p.g, t: p.t, s: p.s });
        for (const [h, id] of p.h) if (h.toLowerCase().includes(lq)) out.push({ score: 50, u: `${p.u}#${id}`, g: `${p.g} · ${p.t}`, t: h, s: '' });
        const i = p.x.toLowerCase().indexOf(lq);
        if (i >= 0 && !p.t.toLowerCase().includes(lq)) out.push({ score: 10, u: p.u, g: p.g, t: p.t, s: (i > 40 ? '…' : '') + p.x.slice(Math.max(0, i - 40), i + 80) + '…' });
      }
      const seen = new Set();
      return out.sort((a, b) => b.score - a.score).filter((r) => !seen.has(r.u) && seen.add(r.u)).slice(0, 8);
    };
    boxes.forEach((input) => {
      const list = input.parentElement.querySelector('.results');
      let on = -1;
      const show = async () => {
        const q = input.value.trim();
        if (q.length < 2) { list.hidden = true; return; }
        const hits = find(await load(), q);
        on = -1;
        list.innerHTML = hits.length ? hits.map((r) => `<a href="${r.u}"><small>${escH(r.g)}</small>${mark(r.t, q)}${r.s ? `<span>${mark(r.s, q)}</span>` : ''}</a>`).join('') : '<p>Nothing found.</p>';
        list.hidden = false;
      };
      input.addEventListener('input', show);
      input.addEventListener('focus', () => { load(); if (input.value.trim().length > 1) show(); });
      // In the phone's drawer the results stay while the keyboard goes away.
      if (!input.closest('.drawer')) input.addEventListener('blur', () => setTimeout(() => { list.hidden = true; }, 150));
      input.addEventListener('keydown', (e) => {
        const links = [...list.querySelectorAll('a')];
        if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
          e.preventDefault();
          on = (on + (e.key === 'ArrowDown' ? 1 : -1) + links.length) % links.length;
          links.forEach((a, k) => a.classList.toggle('on', k === on));
        } else if (e.key === 'Enter' && links.length) {
          location.href = (links[on] || links[0]).href;
        } else if (e.key === 'Escape') { input.value = ''; list.hidden = true; input.blur(); }
      });
    });
    document.addEventListener('keydown', (e) => {
      if (e.key !== '/' || /input|textarea/i.test(document.activeElement?.tagName)) return;
      const visible = [...boxes].find((b) => b.offsetParent);
      if (visible) { e.preventDefault(); visible.focus(); }
    });
  }
})();
