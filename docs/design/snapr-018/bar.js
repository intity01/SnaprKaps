// The bar: one piece of glass that changes shape with the job.
const hero = document.getElementById('hero'), hold = document.getElementById('hold'), big = hero.querySelector('.sel b');
const S = {step:'capture', mode:0, fmt:0, size:'Auto', fps:30, gif:15, spk:true, mic:false, paused:false, draw:false, arm:false, ms:0};
const STEPS = [['capture', 'Capture'], ['ready', 'Ready to record'], ['count', 'Countdown'], ['live', 'Recording'], ['saved', 'Saved']];
const b = (act, ic, name, key = '', cls = '', txt = '', extra = '') => `<button type="button" class="b ${cls} ${txt ? 't' : ''}" data-act="${act}" data-name="${name}" data-key="${key}" aria-label="${name}" ${extra}>${ic ? I(ic) : ''}${txt ? `<span>${txt}</span>` : ''}</button>`;
const seg = (id, items, on) => `<span class="seg" data-seg="${id}"><em></em>${items.map(([ic, name, key, txt], k) => b(`${id}:${k}`, ic, name, key, '', txt, `aria-pressed="${k === on}"`)).join('')}</span>`;
const sep = '<i class="sep"></i>', grip = '<span class="grip" data-name="Drag to move"><img src="logo-20.svg" alt="" width="20" height="20" draggable="false"></span>';
const screen = n => b('shot', 'monitor', `Capture screen ${n}`, '', 'num').replace('</button>', `<small>${n}</small></button>`);
const clock = () => { const s = Math.floor(S.ms / 1000); return `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`; };
const meter = `<span class="meter" aria-hidden="true">${'<i></i>'.repeat(7)}</span>`;
const inside = {
  capture: () => grip + seg('mode', [['region', 'Region', '1'], ['window', 'Window', '2'], ['full', 'Full screen', '3']], S.mode) + sep + screen(1) + screen(2) + b('shot', 'all', 'Capture all screens') + sep +
    `<span class="in pinned">${APPS.slice(0, 3).map((a, k) => `<button type="button" class="b" data-act="shot" data-name="${a[0]}" data-key="${k + 4}" aria-label="${a[0]}">${appIcon(a)}</button>`).join('')}${sep}</span>` +
    b('ready', 'video', 'Record MP4 / GIF') + b('shot', 'ocr', 'Copy text (OCR)') + sep + b('none', 'x', 'Cancel', 'Esc'),
  ready: () => grip + b('capture', 'region', 'Change target') + sep + seg('fmt', [['', 'MP4 video with audio', '', 'MP4'], ['', 'Animated GIF, up to 60 s', '', 'GIF']], S.fmt) +
    b('menu', '', 'Size and frame rate', '', '', `${S.size} · ${S.fmt ? S.gif : S.fps}`, 'aria-haspopup="true"').replace('</button>', I('chev', 14) + '</button>') + sep +
    (S.fmt ? '' : b('spk', S.spk ? 'spk' : 'spkoff', `System sound: ${S.spk ? 'on' : 'off'}`, '', S.spk ? 'on' : 'off') + b('mic', S.mic ? 'mic' : 'micoff', `Microphone: ${S.mic ? 'on' : 'off'}`, '', S.mic ? 'on' : 'off') + sep) +
    `<button type="button" class="b t pri" data-act="count"><i class="dot"></i><span>Record</span></button>` + b('capture', 'x', 'Cancel', 'Esc'),
  count: () => grip + '<span class="say">Get ready</span>' + b('ready', '', 'Cancel', 'Esc', '', 'Cancel') + `<button type="button" class="b t pri" data-act="live"><i class="dot"></i><span>Start now</span></button>`,
  live: () => grip + `<span class="time"><i class="dot"></i><span id="clock">${clock()}</span></span>${S.fmt ? '' : meter}${sep}` + b('pause', S.paused ? 'play' : 'pause', S.paused ? 'Resume' : 'Pause', '', S.paused ? 'on' : '') + b('draw', 'pen', 'Draw on screen', '', S.draw ? 'on' : '') +
    (S.fmt ? '' : b('mic', S.mic ? 'mic' : 'micoff', S.mic ? 'Mute mic' : 'Unmute mic', '', S.mic ? 'on' : 'off')) + sep +
    `<button type="button" class="b t pri" data-act="saved">${I('stop', 18)}<span>Stop</span></button>` + (S.arm ? b('discard', 'trash', 'Click again to discard', '', 'arm', 'Discard?') : b('arm', 'trash', "Discard (don't save)")),
  saved: () => `<i class="shot"></i><span class="say">Clip saved<small>${clock()} · ${S.fmt ? 'GIF' : 'MP4'}</small></span>${sep}` + b('none', 'folder', 'Open folder') + b('none', '', 'Open the clip', '', '', 'Open') + b('capture', 'x', 'Close')
};
let count = 0, timer = 0;
// full = the job changed: the glass changes width and the new controls fade in
function draw(full) {
  const old = hold.querySelector('.bar'), from = old ? old.offsetWidth : 0;
  if (!old) hold.innerHTML = '<div class="glass bar"><div class="in"></div></div><div class="tip" role="status"></div><div class="glass menu" hidden></div>';
  const bar = hold.querySelector('.bar'), into = bar.querySelector('.in');
  bar.getAnimations().forEach(x => x.cancel());
  into.innerHTML = inside[S.step]();
  bar.classList.toggle('paused', S.paused); hero.classList.toggle('live', S.step === 'live');
  for (const s of bar.querySelectorAll('.seg')) slide(s, false);
  fitBar();
  if (full && from && !calm.matches) {
    const to = bar.offsetWidth, ease = getComputedStyle(document.documentElement).getPropertyValue('--spring') || 'ease-out';
    bar.animate([{width:from + 'px'}, {width:to + 'px'}], {duration:520, easing:ease});
    into.animate([{opacity:0}, {opacity:0, offset:.2}, {opacity:1}], {duration:260});
  }
}
function slide(s, move) {
  const on = s.querySelector('[aria-pressed=true]'), em = s.querySelector('em'); if (!on) return;
  if (!move) em.style.transition = 'none';
  em.style.width = on.offsetWidth - 6 + 'px'; em.style.transform = `translateX(${on.offsetLeft + 3}px)`;
  if (!move) { em.offsetWidth; em.style.transition = ''; }
}
function fitBar() { hold.style.zoom = 1; hold.style.zoom = Math.min(1, (hero.clientWidth - 20) / hold.querySelector('.bar').offsetWidth); }
function go(step) {
  clearInterval(timer); S.step = step; S.arm = false; S.paused = false; big.textContent = ''; shut(); hold.querySelector('.tip')?.classList.remove('show');
  if (step === 'count') { count = 3; big.textContent = count; timer = setInterval(() => { if (--count) big.textContent = count; else go('live'); }, 1000); }
  if (step === 'live') { S.ms = 0; let t = performance.now(); timer = setInterval(() => { const n = performance.now(); if (!S.paused) { S.ms += n - t; tick(); } t = n; }, 150); }
  if (step === 'saved' && S.ms < 1000) S.ms = 12400;
  for (const x of hero.querySelectorAll('.step button')) x.setAttribute('aria-pressed', String(x.dataset.go === step));
  draw(true);
}
function tick() {
  const c = document.getElementById('clock'); if (c && c.textContent !== clock()) c.textContent = clock();
  if (!calm.matches && (S.spk || S.mic)) hold.querySelectorAll('.meter i').forEach((m, k) => { m.style.transform = `scaleY(${(.2 + .7 * Math.abs(Math.sin(S.ms / 190 + k * 1.3) * Math.cos(S.ms / 430 + k))).toFixed(2)})`; });
}
const menu = () => hold.querySelector('.menu');
function shut() { const m = hold.querySelector('.menu'); if (m) m.hidden = true; }
function openMenu(at) {
  const m = menu(); if (!m.hidden) return shut();
  const it = (k, v, t, note = '') => `<button type="button" data-set="${k}:${v}" class="${String(S[k]) === String(v) ? 'sel2' : ''}">${t}<small>${note}</small></button>`, f = S.fmt ? 'gif' : 'fps';
  m.innerHTML = it('size', 'Auto', 'Auto', S.fmt ? 'up to 720p' : '1080p, or 720p') + (S.fmt ? '' : it('size', '1080p', '1080p')) + it('size', '720p', '720p') + '<hr>' + (S.fmt ? [15, 20] : [30, 60]).map(v => it(f, v, v + ' fps')).join('');
  m.hidden = false; tipOff();
  m.style.left = Math.max(0, Math.min(hold.offsetWidth - 248, at.offsetLeft + at.offsetWidth / 2 - 124)) + 'px';
}
const tipOff = () => hold.querySelector('.tip').classList.remove('show');
function tipOn(t) {
  const tip = hold.querySelector('.tip'), name = t?.dataset.name; if (!name || !menu().hidden) return tipOff();
  tip.innerHTML = name + (t.dataset.key ? `<kbd>${t.dataset.key}</kbd>` : '');
  const z = Number(hold.style.zoom) || 1, r = t.getBoundingClientRect(), h = hold.getBoundingClientRect();
  tip.style.left = (r.left - h.left + r.width / 2) / z - tip.offsetWidth / 2 + 'px'; tip.classList.add('show');
}
hold.addEventListener('pointerover', e => tipOn(e.target.closest('[data-name]')));
hold.addEventListener('pointerleave', tipOff);
hold.addEventListener('focusin', e => { if (e.target.matches(':focus-visible')) tipOn(e.target.closest('[data-name]')); });
hold.addEventListener('focusout', tipOff);
hold.addEventListener('click', e => {
  const set = e.target.closest('[data-set]'), t = e.target.closest('[data-act]');
  if (set) { const [k, v] = set.dataset.set.split(':'); S[k] = k === 'size' ? v : Number(v); shut(); draw(true); hold.querySelector('[data-act=menu]').focus(); return; }
  if (!t) return;
  const [act, k] = t.dataset.act.split(':');
  if (act === 'menu') return openMenu(t);
  shut();
  if (act in inside) return go(act);
  if (act === 'mode') { S.mode = Number(k); const s = t.parentElement; s.querySelectorAll('.b').forEach(x => x.setAttribute('aria-pressed', String(x === t))); return slide(s, true); }
  if (act === 'fmt') { if (S.fmt === Number(k)) return; S.fmt = Number(k); if (S.fmt && S.size === '1080p') S.size = 'Auto'; const s = t.parentElement; s.querySelectorAll('.b').forEach(x => x.setAttribute('aria-pressed', String(x === t))); slide(s, true); return setTimeout(() => draw(true), calm.matches ? 0 : 240); }
  if (act === 'spk' || act === 'mic' || act === 'draw') S[act] = !S[act];
  else if (act === 'pause') S.paused = !S.paused;
  else if (act === 'arm') S.arm = true;
  else if (act === 'discard') return go('ready');
  else return;
  draw(act === 'arm'); tipOn(hold.querySelector(`[data-act=${act === 'arm' ? 'discard' : act}]`));
  hold.querySelector(`[data-act=${act === 'arm' ? 'discard' : act}]`)?.focus({preventScroll:true});
});
document.addEventListener('keydown', e => { if (e.key === 'Escape') shut(); });
document.addEventListener('click', e => { if (!hold.contains(e.target)) shut(); });
// the bear is the grip: drag it and the glass follows, staying on the screen
let drag = null, px = 0, py = 0;
hold.addEventListener('pointerdown', e => { if (e.target.closest('.grip')) { drag = [e.clientX - px, e.clientY - py, hold.getBoundingClientRect()]; hold.setPointerCapture(e.pointerId); tipOff(); shut(); } });
hold.addEventListener('pointermove', e => {
  if (!drag) return; const H = hero.getBoundingClientRect(), r = drag[2], x0 = e.clientX - drag[0], y0 = e.clientY - drag[1];
  const nx = Math.max(H.left + 8 - r.left + px0, Math.min(H.right - 8 - r.right + px0, x0)), ny = Math.max(H.top + 90 - r.top + py0, Math.min(H.bottom - 8 - r.bottom + py0, y0));
  px = nx; py = ny; hold.style.translate = `${nx}px ${ny}px`;
});
let px0 = 0, py0 = 0;
hold.addEventListener('pointerdown', () => { px0 = px; py0 = py; }, true);
for (const ev of ['pointerup', 'pointercancel']) hold.addEventListener(ev, () => { drag = null; });

hero.querySelector('.step').innerHTML = STEPS.map(([k, t]) => `<button type="button" data-go="${k}" aria-pressed="false">${t}</button>`).join('');
hero.querySelector('.step').addEventListener('click', e => { const t = e.target.closest('[data-go]'); if (t) go(t.dataset.go); });
hero.querySelector('.opts').addEventListener('click', e => {
  const t = e.target.closest('[data-bd]'); if (!t) return;
  hero.dataset.bd = t.dataset.bd; setBackdrop(hero.querySelector('.bd'), t.dataset.bd);
  hero.querySelectorAll('.opts [data-bd]').forEach(x => x.setAttribute('aria-pressed', String(x === t)));
});
document.getElementById('solid').addEventListener('click', e => e.currentTarget.setAttribute('aria-pressed', String(document.documentElement.classList.toggle('solid'))));
document.querySelector('#stack button').addEventListener('click', e => { const s = e.currentTarget.parentElement.classList.toggle('shut'); e.currentTarget.textContent = s ? 'Pull apart' : 'Press together'; });
const still = `<div class="glass bar"><div class="in">${grip}<span class="time"><i class="dot"></i>01:24</span>${b('none', 'pause', 'Pause')}<span class="b t pri">${I('stop', 18)}<span>Stop</span></span></div></div>`;
const trio = document.getElementById('trio');
trio.innerHTML = ['white', 'code', 'photo'].map((k, i) => `<div class="${i === 2 ? 'solid' : ''}"><div class="bd"></div>${still.replace(/<button type="button"/g, '<span').replace(/<\/button>/g, '</span>')}</div>`).join('');
trio.querySelectorAll('.bd').forEach((el, i) => setBackdrop(el, ['white', 'code', 'photo'][i]));
setBackdrop(hero.querySelector('.bd'), 'photo'); setBackdrop(document.querySelector('#set .bd'), 'photo');
go('capture');
document.fonts.ready.then(() => draw(false));
addEventListener('resize', fitBar);
