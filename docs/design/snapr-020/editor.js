// Three editors with the same controls; only the places of the bars differ.
{
const TOOLS = [['select', 'Select', 'V'], ['arrow', 'Arrow', 'A'], ['rect', 'Box', 'R'], ['pen', 'Pen', 'P'], ['marker', 'Marker', 'H'], ['text', 'Text', 'T'], ['step', 'Step', 'N'], ['blur', 'Blur', 'B'], ['mosaic', 'Mosaic', 'M'], ['crop', 'Crop', 'C']];
const LATER = [['eraser', 'Eraser, later'], ['sticker', 'Stickers, later']];
const COLORS = ['#FF3B30', '#FF9F0A', '#FFD60A', '#30D158', '#0A84FF', '#BF5AF2', '#000', '#fff'], WIDTHS = [2, 4, 8];
const NAMED = { undo: ['Undo', 'Ctrl+Z'], redo: ['Redo', 'Ctrl+Y'], eye: ['Preview the result', ''], frame: ['Frame', ''], ocr: ['Copy text', ''], save: ['Save', 'Ctrl+S'], copy: ['Copy picture', 'Ctrl+C'], minus: ['Zoom out', 'Ctrl −'], plus: ['Zoom in', 'Ctrl +'], pct: ['Fit to window', 'Ctrl+0'] };
const LAYOUTS = [
  { id: 'one', name: 'A. One bar below', text: 'The capture bar again: same place, same shape, everything but zoom on it. Colours and widths rise above the chosen tool and cover a strip of the picture. A window narrower than about 1,000 px needs a second row.', top: 24, bottom: 96, side: 24 },
  { id: 'two', name: 'B. Draw above, finish below', text: 'Tools sit on top with their colours beside them, or under them in a small window. Undo, zoom, frame, save and copy sit below. A fitted picture is never covered, and both bars stay in one row in small windows.', top: 84, bottom: 84, side: 24 },
  { id: 'side', name: 'C. Tools at the side', text: 'Tools stand at the left like in a drawing app, with their colours beside the chosen one, over the picture. Everything else sits below. A window lower than about 700 px needs a second column.', top: 24, bottom: 84, side: 84 }
];
const st = { bd: 'photo', zoom: 'fit' };
const sep = '<i class="sep"></i>', grip = '<span class="grip" data-tip="Drag to move|"><img src="logo-20.svg" alt="" width="20" height="20"></span>';
const btn = (k, on, off) => `<button class="b ${on ? 'on' : ''}" data-k="${k}" ${off ? 'disabled' : ''} data-tip="${NAMED[k].join('|')}" aria-label="${NAMED[k][0]}">${I(k)}</button>`;
const tools = s => TOOLS.map(([k, n, key]) => `<button class="b ${s.tool === k ? 'on' : ''}" data-tool="${k}" data-tip="${n}|${key}" aria-label="${n}" aria-pressed="${s.tool === k}">${I(k)}</button>`).join('') + LATER.map(([k, n]) => `<span class="b later" data-tip="${n}|">${I(k)}</span>`).join('');
const hist = () => btn('undo') + btn('redo', 0, 1);
const zoom = () => btn('minus') + `<button class="b pct" data-tip="${NAMED.pct.join('|')}">${st.zoom === 'fit' ? '67%' : '100%'}</button>` + btn('plus');
const out = s => btn('eye') + btn('frame', s.frame) + sep + btn('ocr') + btn('save') + `<button class="b pri" data-tip="${NAMED.copy.join('|')}">${I('copy', 18)}Copy</button>`;

function strip(s) {
  if (s.tool === 'crop') return s.crop ? '<span class="say">1248 × 693 px</span><button class="txt" data-k="uncrop">Remove crop</button>' : '<span class="say">Drag over the part to keep</span>';
  if (['select', 'blur', 'mosaic'].includes(s.tool)) return '';
  return COLORS.map((c, i) => `<button class="c ${s.color === i ? 'on' : ''}" data-c="${i}" style="--c:${c}" aria-label="Colour ${i + 1}"></button>`).join('') + sep
    + WIDTHS.map(w => `<button class="w ${s.width === w ? 'on' : ''}" data-w="${w}" style="--w:${w}px" data-tip="${s.tool === 'text' ? 'Text size' : s.tool === 'step' ? 'Step size' : 'Width'} ${w}|" aria-label="Width ${w}"></button>`).join('');
}
const panel = () => `<div class="panel glass"><h3>Frame<button class="b" data-k="frame" aria-label="Close">${I('x', 16)}</button></h3>
  <div class="row"><span>Frame</span><i class="sw"></i></div>
  <div class="row"><span>Shape</span><div class="sg"><span class="on">Auto</span><span>16:9</span><span>4:3</span><span>1:1</span></div></div>
  <div class="sg"><span>Image</span><span class="on">Gradient</span><span>Color</span><span>Blur</span></div>
  <div class="dots">${['#4b5a86,#8d5f8d', '#2a303d,#14171e', '#e88f78,#fbd0a0', '#2f7f86,#1e3b55', '#7fae8a,#3b5f57', '#c9b4d8,#8a78b0', '#d8d5ce,#a9a59b'].map((g, i) => `<i class="${i ? '' : 'on'}" style="background:linear-gradient(135deg,${g})"></i>`).join('')}</div>
  ${[['Padding', 42], ['Corners', 30], ['Shadow', 55]].map(([n, v]) => `<div class="row"><span>${n}</span><div class="sl" style="--v:${v}%"></div></div>`).join('')}
  <div class="out"><div><i><span class="bd"></span></i></div></div><small>1728 × 1028 px</small></div>`;

function notes(s) {
  const c = COLORS[s.color], w = s.width * 1.6;
  return `<svg class="ann" viewBox="0 0 1600 900" fill="none" stroke="${c}" stroke-width="${w}"><path d="M620 250L905 420"/><path fill="${c}" stroke="none" d="M940 441l${-30 - w * 2} ${-2 - w} ${12 + w} ${-22 - w * 1.4}z"/><path d="M960 452h260v150H960z"/>
   <g stroke="none"><circle cx="590" cy="232" r="27" fill="${c}"/><text x="590" y="242" text-anchor="middle" font-size="29" font-weight="700" font-family="Segoe UI" fill="${s.color === 7 || s.color === 2 ? '#1a1a1c' : '#fff'}">1</text></g></svg>`;
}

const main = document.querySelector('main');
main.innerHTML = LAYOUTS.map(l => `<section id="${l.id}"><h2>${l.name}</h2><p>${l.text}</p><div class="fit"><div class="win"></div></div></section>`).join('');
const eds = LAYOUTS.map(l => ({ ...l, tool: 'arrow', color: 0, width: 4, frame: l.id === 'two', crop: true, el: document.querySelector(`#${l.id} .win`) }));

function draw(s) {
  const W = 1200, H = 714, inH = H - s.top - s.bottom, inW = W - s.side - (s.side > 24 ? 24 : s.side);
  const k = st.zoom === 'fit' ? Math.min(inW / 1600, inH / 900) : 1, w = 1600 * k, h = 900 * k;
  const x = st.zoom === 'fit' ? s.side + (inW - w) / 2 : (W - w) / 2, y = st.zoom === 'fit' ? s.top + (inH - h) / 2 : (H - h) / 2;
  const t = strip(s), S = t && `<div class="bar strip glass">${t}</div>`;
  const bars = s.id === 'one' ? `<div class="bar main glass">${grip}${sep}${tools(s)}${sep}${hist()}${sep}${out(s)}</div>${S}`
    : s.id === 'two' ? `<div class="bar main glass">${grip}${sep}${tools(s)}</div>${S}<div class="bar low glass">${hist()}${sep}${zoom()}${sep}${out(s)}</div>`
    : `<div class="bar main up glass">${grip}${tools(s)}</div>${S}<div class="bar low glass">${hist()}${sep}${zoom()}${sep}${out(s)}</div>`;
  s.el.innerHTML = `<div class="wtop"><img src="logo-16.svg" alt="" width="16" height="16">${s.id === 'one' ? `<div class="tz">${zoom()}</div>` : ''}<div class="wname">SnaprKaps</div><div class="wbtn" aria-hidden="true"><span>${I('min', 14)}</span><span>${I('max', 14)}</span><span>${I('x', 14)}</span></div></div>
   <div class="desk"><div class="pic" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px"><div class="bd" style="transform:scale(${k})"></div><div style="position:absolute;transform:scale(${k});transform-origin:0 0">${notes(s)}</div>${s.tool === 'crop' && s.crop ? '<div class="cropped"></div>' : ''}</div>${bars}${s.frame ? panel() : ''}<div class="tip"></div></div>`;
  s.el.querySelectorAll('.bd').forEach(b => setBackdrop(b, st.bd));
  place(s, W, H);
}
function place(s, W, H) {
  const q = c => s.el.querySelector(c), m = q('.main'), z = q('.strip'), low = q('.low'), p = q('.panel'), on = m.querySelector('[data-tool].on');
  const at = (e, l, t) => { e.style.left = l + 'px'; e.style.top = t + 'px'; };
  const mid = e => (W - e.offsetWidth) / 2;
  if (s.id === 'one') { at(m, mid(m), H - 76); if (z) at(z, Math.max(16, m.offsetLeft + on.offsetLeft + 20 - z.offsetWidth / 2), H - 132); }
  if (s.id === 'two') { at(m, (W - m.offsetWidth - 8 - 403) / 2, 14); if (z) at(z, m.offsetLeft + m.offsetWidth + 8, 20); }
  if (s.id === 'side') { at(m, 14, (H - m.offsetHeight) / 2); if (z) at(z, 80, m.offsetTop + on.offsetTop - 2); }
  if (low) at(low, mid(low), H - 70);
  if (p) at(p, W - 300, Math.max(14, (H - p.offsetHeight) / 2 - (s.id === 'one' ? 40 : 0)));
}
const all = () => eds.forEach(draw);
for (const s of eds) {
  s.el.addEventListener('click', e => {
    const b = e.target.closest('[data-tool],[data-k],[data-c],[data-w]'); if (!b) return;
    const d = b.dataset;
    if (d.tool) { s.tool = d.tool; if (d.tool === 'crop') s.crop = true; }
    if (d.c) s.color = +d.c; if (d.w) s.width = +d.w;
    if (d.k === 'frame') s.frame = !s.frame; if (d.k === 'uncrop') s.crop = false;
    if (d.k === 'plus' || d.k === 'minus') { st.zoom = d.k === 'plus' ? 'in' : 'fit'; return all(); }
    draw(s);
  });
  s.el.addEventListener('pointerover', e => {
    const b = e.target.closest('[data-tip]'), t = s.el.querySelector('.tip'); if (!t) return;
    t.classList.toggle('show', !!b); if (!b) return;
    const [n, k] = b.dataset.tip.split('|'); t.textContent = n; if (k) { const kb = document.createElement('kbd'); kb.textContent = k; t.append(kb); }
    const bar = b.closest('.bar'), y = bar.offsetTop, x = bar.offsetLeft + b.offsetLeft;
    if (bar.classList.contains('up')) { t.style.left = 80 + 'px'; t.style.top = y + b.offsetTop + 4 + 'px'; if (b.classList.contains('on')) t.classList.remove('show'); }
    else { t.style.left = Math.max(8, x + b.offsetWidth / 2 - t.offsetWidth / 2) + 'px'; t.style.top = (y < 200 ? y + bar.offsetHeight + 8 : y - 40) + 'px'; }
  });
  s.el.addEventListener('pointerleave', () => s.el.querySelector('.tip')?.classList.remove('show'));
}
document.querySelector('.opts').addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b) return;
  if (b.id === 'solid') return b.setAttribute('aria-pressed', document.body.classList.toggle('solid'));
  if (b.dataset.bd) st.bd = b.dataset.bd; if (b.dataset.z) st.zoom = b.dataset.z;
  for (const o of b.parentNode.children) o.setAttribute('aria-pressed', o === b);
  all();
});
const fit = () => document.querySelectorAll('.fit').forEach(f => { f.firstElementChild.style.zoom = Math.max(.6, f.clientWidth / 1200); });
fit(); all();
const size = new ResizeObserver(fit); size.observe(main);
}
