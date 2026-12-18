// SNAPR-016 probe: canvas structure, liquid-glass rules, worst-case contrast, reduced-transparency fallback,
// settings structure and wording. Returns {ok, reasons}. Run by tc.py probe (expression, awaited).
(async () => {
  const R = [];
  const add = m => { if (!R.includes(m) && R.length < 40) R.push(m); };
  const cs = e => getComputedStyle(e);
  const C = window.__canvas;
  await __tc.scrollTo(0);
  const rgba = s => { const m = /rgba?\(([^)]+)\)/.exec(s || ''); if (!m) return null; const p = m[1].split(/[\s,/]+/).filter(Boolean).map(Number); return {r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1}; };
  const lin = c => (c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  const enc = v => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055) * 255;
  const L = c => 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
  const over = (t, b) => ({r: t.r * t.a + b.r * (1 - t.a), g: t.g * t.a + b.g * (1 - t.a), b: t.b * t.a + b.b * (1 - t.a), a: 1});
  const ratio = (a, b) => { const x = L(a), y = L(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const fn = (s, name) => { const m = new RegExp(name + '\\(([\\d.]+)').exec(s || ''); return m ? parseFloat(m[1]) : null; };
  const vis = e => e.getClientRects().length > 0;
  const dirOf = e => (e.closest('[data-direction]') || {dataset: {}}).dataset.direction || 'page';
  const surfaces = () => [...document.querySelectorAll('.glass,.mica')].filter(vis);
  let minRatio = 99, minAt = '';

  function contrast(tag) {
    for (const S of surfaces()) {
      const sc = cs(S);
      const bri = Math.min(1, fn(sc.backdropFilter, 'brightness') ?? 1);
      const fill = rgba(sc.backgroundColor) || {r: 0, g: 0, b: 0, a: 0};
      const sheen = S.classList.contains('glass') ? parseFloat(sc.getPropertyValue('--sheen')) || 0 : 0;
      const els = [S, ...S.querySelectorAll('*')].filter(e => vis(e) && e.closest('.glass,.mica') === S);
      for (const el of els) {
        const isIcon = el.tagName.toLowerCase() === 'svg';
        const hasText = [...el.childNodes].some(n => n.nodeType === 3 && n.textContent.trim());
        if (!isIcon && !hasText) continue;
        const chain = [];
        for (let e = el; e && e !== S; e = e.parentElement) chain.unshift(e);
        let worst = 99;
        for (const x of [enc(bri), 0]) {
          let c = over(fill, {r: x, g: x, b: x, a: 1});
          if (sheen) c = over({r: 255, g: 255, b: 255, a: sheen}, c);
          for (const e of chain) { const bg = rgba(cs(e).backgroundColor); if (bg && bg.a > 0) c = over(bg, c); }
          let fg = rgba(cs(el).color);
          if (fg.a < 1) fg = over(fg, c);
          worst = Math.min(worst, ratio(fg, c));
        }
        const big = parseFloat(cs(el).fontSize) >= 24;
        const need = isIcon || big ? 3 : 4.5;
        if (worst < minRatio) { minRatio = worst; minAt = `${isIcon ? 'icon' : big ? 'large text' : 'text'} need ${need}, dir ${dirOf(S)}: ${(el.getAttribute('title') || el.textContent || el.tagName).trim().slice(0, 24)}`; }
        if (worst < need) add(`contrast ${worst.toFixed(2)} < ${need} (${tag}, dir ${dirOf(S)}): "${(el.textContent || el.tagName).trim().slice(0, 24)}"`);
      }
    }
  }

  // R1: three rows, same boards, header facts
  const rows = [...document.querySelectorAll('[data-direction]')];
  if (rows.length !== 3) add(`rows: expected 3 directions, found ${rows.length}`);
  for (const r of rows) {
    const order = [...r.querySelectorAll('[data-board]')].map(b => b.dataset.board).join(',');
    if (order !== 'record,capture,settings,editor,contrast') add(`boards: dir ${r.dataset.direction} has ${order}`);
    if (!r.querySelector('h2') || (r.querySelector('.thesis')?.textContent || '').length < 40) add(`header: dir ${r.dataset.direction} lacks name or thesis`);
    if (r.querySelectorAll('.chip').length < 6) add(`header: dir ${r.dataset.direction} has fewer than 6 palette chips`);
    if (r.querySelectorAll('.glass').length < 8) add(`glass: dir ${r.dataset.direction} has under 8 glass pieces`);
  }

  // R2: glass only on controls, never glass on glass, one light, bigger is thicker
  for (const g of document.querySelectorAll('.glass')) {
    if (g.parentElement.closest('.glass')) add(`glass-on-glass: dir ${dirOf(g)}`);
    const up = g.parentElement.closest('.content,.mica');
    if (up && up.classList.contains('mica')) add(`glass-on-mica: dir ${dirOf(g)} sits straight on a window backdrop`);
    for (const e of g.querySelectorAll('*')) if (cs(e).backdropFilter !== 'none') add(`glass-on-glass: nested lens in dir ${dirOf(g)}`);
    for (const part of cs(g).boxShadow.split(/,(?![^(]*\))/)) {
      if (!/inset/.test(part)) continue;
      const col = rgba(part); if (!col || L(col) < 0.5) continue;
      const nums = part.replace(/rgba?\([^)]*\)/, '').match(/-?[\d.]+px/g) || [];
      if (parseFloat(nums[0]) < 0 || parseFloat(nums[1]) < 0) add(`light: dir ${dirOf(g)} has a rim lit from another side`);
    }
  }
  for (const c of document.querySelectorAll('.content')) {
    const bg = rgba(cs(c).backgroundColor);
    if (!bg || bg.a < 1) add(`content not solid: ${c.className} in dir ${dirOf(c)}`);
    if (cs(c).backdropFilter !== 'none' || c.closest('.glass')) add(`content under glass material: ${c.className}`);
  }
  for (const r of rows) {
    const gs = [...r.querySelectorAll('.glass')].filter(vis).map(g => { const b = g.getBoundingClientRect(); return {a: b.width * b.height, blur: fn(cs(g).backdropFilter, 'blur') || 0}; });
    for (const x of gs) for (const y of gs) if (x.a > 2 * y.a && x.blur < y.blur) add(`thickness: dir ${r.dataset.direction} big glass blur ${x.blur} < small glass blur ${y.blur}`);
  }

  // R3: contrast with transparency on
  contrast('glass on');

  // R4: reduced transparency keeps shapes and boxes
  if (!C || typeof C.setTransparency !== 'function') add('fallback: window.__canvas.setTransparency missing');
  else {
    const before = surfaces().map(e => e.getBoundingClientRect());
    C.setTransparency(false); await __tc.frames(2);
    const after = surfaces().map(e => e.getBoundingClientRect());
    if (before.length !== after.length) add('fallback: glass pieces appear or vanish');
    before.forEach((b, i) => { const a = after[i]; if (a && ['x', 'y', 'width', 'height'].some(k => Math.abs(a[k] - b[k]) > 0.5)) add('fallback: a glass piece moved or resized'); });
    for (const s of surfaces()) {
      if (cs(s).backdropFilter !== 'none') add(`fallback: blur still on in dir ${dirOf(s)}`);
      if ((rgba(cs(s).backgroundColor) || {a: 0}).a < 1) add(`fallback: fill not solid in dir ${dirOf(s)}`);
    }
    contrast('transparency off');
    C.setTransparency(true); await __tc.frames(2);
  }

  // R5: settings structure
  const need = ['mp4-size', 'mp4-fps', 'gif-size', 'gif-fps', 'clips-folder', 'audio-system', 'audio-mic', 'countdown', 'toast-click'];
  const scopes = [...document.querySelectorAll('[data-scope]')];
  if (scopes.length !== 4) add(`settings: expected map + 3 settings windows, found ${scopes.length}`);
  for (const s of scopes) {
    const ids = [...s.querySelectorAll('[data-setting]')].map(e => e.dataset.setting);
    const dup = ids.filter((x, i) => ids.indexOf(x) !== i);
    if (dup.length) add(`settings: ${s.dataset.scope} lists ${[...new Set(dup)].join(', ')} more than once`);
    for (const n of need) if (!ids.includes(n)) add(`settings: ${s.dataset.scope} missing ${n}`);
    for (const b of s.querySelectorAll('button')) if (/^(บันทึก|ยกเลิก|Save|Cancel|OK|ตกลง)$/.test(b.textContent.trim())) add(`settings: ${s.dataset.scope} still has a ${b.textContent.trim()} button`);
  }
  const map = document.querySelector('[data-scope=map]');
  const secs = map ? [...map.querySelectorAll('[data-section]')].map(e => e.dataset.section).join(',') : '';
  if (secs !== 'capture,record,files,keys,general,about') add(`settings: map sections are "${secs}"`);
  // owner's round-2 reference: icon tabs on top in every option, Windows caption buttons on the right
  for (const s of document.querySelectorAll('[data-scope^=settings]')) {
    const nav = s.querySelector('[data-nav]');
    if (!nav || nav.dataset.nav !== 'toolbar') add(`settings: ${s.dataset.scope} has no top toolbar of tabs`);
    else if (nav.querySelectorAll('svg').length < 6 || nav.getBoundingClientRect().top > s.querySelector('.sbody, .content').getBoundingClientRect().top) add(`settings: ${s.dataset.scope} tabs lack icons or sit below the content`);
    const wb = s.querySelector('.wb'); if (!wb || wb.getBoundingClientRect().right < s.getBoundingClientRect().right - 2) add(`settings: ${s.dataset.scope} caption buttons are not on the right`);
  }

  // R6: wording
  const txt = document.body.innerText;
  for (const w of ['Global Hotkeys', 'Borderless Window Capture Permission', 'shortcut pill', 'lorem', 'ipsum']) if (txt.toLowerCase().includes(w.toLowerCase())) add(`wording: "${w}" on the page`);
  // English only (owner, round 2): no Thai script in text, titles or labels
  const thai = /[\u0E00-\u0E7F]/;
  if (thai.test(txt)) add(`wording: Thai text on the page ("${(txt.match(/[^\n]*[\u0E00-\u0E7F][^\n]*/) || [''])[0].trim().slice(0, 30)}")`);
  for (const e of document.querySelectorAll('[title],[aria-label]')) if (thai.test((e.getAttribute('title') || '') + (e.getAttribute('aria-label') || ''))) { add('wording: Thai in a tooltip or label'); break; }
  if (document.documentElement.lang !== 'en') add(`wording: page language is "${document.documentElement.lang}"`);
  // icon-first floating bars: words only on the main action, times and short codes
  for (const g of document.querySelectorAll('[data-board=record] .glass, [data-board=capture] .glass')) {
    const words = [...g.querySelectorAll('.btn:not(.pri) > span:not(.tip)')].map(x => x.textContent.trim()).filter(t => /[a-z]{4,}/i.test(t));
    if (words.length) add(`wording: bar buttons carry words (${words.slice(0, 3).join(', ')}) where an icon would do`);
  }
  for (const b of document.querySelectorAll('.btn.icon')) if (!b.title) add('wording: an icon button has no tooltip');

  // backdrop switch works
  if (C && C.setBackdrop) {
    C.setBackdrop('white'); await __tc.frames(1);
    const n = document.querySelectorAll('.stage[data-bd-host=true] > .bd-white').length;
    if (n !== 12) add(`backdrop switch: ${n} of 12 boards changed`);
    C.setBackdrop('photo'); await __tc.frames(2);
  }

  // R7: no sideways scroll
  if (document.documentElement.scrollWidth > innerWidth + 1) add(`overflow: page is ${document.documentElement.scrollWidth}px wide at ${innerWidth}px`);

  // exact category tags first, so a negative control can name one (the probe matches a whole reason)
  const tags = [...new Set(R.map(r => r.split(/[ :]/)[0]))];
  const out = tags.concat(R);
  return {ok: R.length === 0, reasons: out, minRatio: Math.round(minRatio * 100) / 100, minAt, glass: document.querySelectorAll('.glass').length};
})()
