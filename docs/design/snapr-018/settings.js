// The Settings window (740 x 671, as built) with the new Capture, Editor, Shortcuts and General tabs.
const win = document.getElementById('win');
const TABS = [['capture', 'Capture', 'region'], ['record', 'Record', 'video'], ['editor', 'Editor', 'pen'], ['keys', 'Shortcuts', 'keys'], ['general', 'General', 'gear'], ['about', 'About', 'info']];
const V = {tab:'capture', bottom:true, apps:4, merge:false, hint:true, dim:false, anim:true, pins:[true, true, false, false, false, false], frame:true, shape:'Auto', bg:0, corners:12, padding:38, shadow:.55, winbar:false, width:4, autosave:false, border:false, startup:true, prt:true, open:'', listen:'', undo:null};
const K0 = {'Open the capture bar':'Ctrl Alt S', 'Capture full screen':'Ctrl Alt F', 'Repeat last region':'Ctrl Alt R', 'Reopen last capture':'Ctrl Alt E', 'Record screen':'Ctrl Alt V'};
const BAR0 = {Region:'1', Window:'2', 'Full screen':'3', 'App 1':'4', 'App 2':'5', 'App 3':'6', 'App 4':'7', 'App 5':'8', 'App 6':'9', 'Screen 1':'', 'Screen 2':'', 'Screen 3':'', 'Screen 4':'', 'All screens':'', Cancel:'Esc', 'Hide or show':'Tab'};
const ED0 = {Select:'V', Arrow:'A', Rectangle:'R', Pen:'P', Highlighter:'H', Text:'T', 'Step number':'N', Blur:'B', Pixelate:'M', Crop:'C', Undo:'Ctrl Z', Redo:'Ctrl Y', Copy:'Ctrl C', Save:'Ctrl S', 'Zoom to fit':'Ctrl 0', 'Zoom 100%':'Ctrl 1', Delete:'Del', Deselect:'Esc'};
const DEF = {...K0, ...Object.fromEntries(Object.entries(BAR0).map(([k, v]) => ['b:' + k, v])), ...Object.fromEntries(Object.entries(ED0).map(([k, v]) => ['e:' + k, v]))};
let keys = {...DEF};
const BGS = ['linear-gradient(135deg,#5d6fa8,#a06a98 60%,#e39a83)', 'linear-gradient(135deg,#23414a,#4f8a82)', '#C9C2B4', '#26262B'];

const sg = (k, items) => `<span class="sg">${items.map(([v, t]) => `<button type="button" data-k="${k}" data-v="${v}" aria-pressed="${String(V[k]) === String(v)}">${t}</button>`).join('')}</span>`;
const sw = (k, t, bare) => `<button type="button" class="sw ${bare ? 'bare' : ''}" data-t="${k}" aria-pressed="${k.startsWith('pin') ? V.pins[k.slice(3)] : V[k]}"><span>${t}</span></button>`;
const row = (t, c) => `<div class="row"><span>${t}</span><span>${c}</span></div>`;
const range = (k, t, min, max, step, unit = '') => row(t, `<span class="rg"><input type="range" data-r="${k}" aria-label="${t}" min="${min}" max="${max}" step="${step}" value="${V[k]}"><output>${V[k]}${unit}</output></span>`);
const caps = v => v ? v.split(' ').map(k => `<kbd>${k}</kbd>`).join('') : '<span class="hint">None</span>';
const kb = id => V.listen === id ? `<button type="button" class="kb rec" data-kb="${id}">Press keys</button>` : `<button type="button" class="kb" data-kb="${id}" aria-label="Change ${id.replace(/^[be]:/, '')}">${caps(keys[id])}</button>`;

function barPreview() {
  const u = (n, c = '#e8e5de') => `<u style="background:${c}"></u>`.repeat(n), line = '<s></s>';
  const apps = V.apps ? line + APPS.slice().sort((a, b2) => V.pins[APPS.indexOf(b2)] - V.pins[APPS.indexOf(a)]).slice(0, V.apps).map(a => u(1, a[2])).join('') : '';
  return `<div class="pv" id="pv">${photo()}<div class="glass" style="top:${V.bottom ? 152 : 12}px;opacity:${V.dim ? .6 : 1}">${u(1, 'var(--acc)')}${u(2)}${line}${u(V.merge ? 1 : 3)}${apps}${line}${u(1)}</div>${V.hint ? `<span class="hints" style="top:${V.bottom ? 129 : 45}px">Enter capture · Esc cancel</span>` : ''}</div>`;
}
function framePreview() {
  const p = V.frame ? V.padding : 0, [a, b2] = {Auto:[16, 10], '16:9':[16, 9], '4:3':[4, 3], '1:1':[1, 1]}[V.shape], h = V.frame ? 190 : 150, w = Math.min(280, h * a / b2);
  return `<div class="stagef"><div class="framed" style="width:${w}px;height:${V.frame ? Math.min(h, w * b2 / a) : h}px;padding:${p * .6}px;background:${V.frame ? BGS[V.bg] : 'none'};border-radius:${V.frame ? 8 : 0}px"><div class="doc" style="border-radius:${V.frame ? V.corners * .7 : 0}px;box-shadow:${V.frame ? `0 8px 22px rgb(0 0 0/${V.shadow})` : 'none'}">${V.frame && V.winbar ? '<em><i></i><i></i><i></i></em>' : ''}<b></b><s></s><s></s><s style="width:60%"></s></div></div></div>`;
}
const body = {
  capture: () => `<div class="two">${barPreview()}<div>${row('Position', sg('bottom', [[false, 'Top'], [true, 'Bottom']]))}${row('Apps', sg('apps', [[0, 'None'], [4, '4'], [6, '6']]))}
      ${row('Show', sw('hint', 'Hints beside the bar'))}${row('', sw('merge', 'One button for all screens'))}${row('', sw('dim', 'Fade when not in use'))}${row('', sw('anim', 'Small animations'))}</div></div>
    <h3>Pinned apps<span class="sp"></span><button type="button" class="btn">Add app</button></h3><p class="hint">They come first on the bar while they are open.</p>
    <div class="apps">${APPS.map((a, k) => `<div>${appIcon(a)}<span>${a[0]}</span>${sw('pin' + k, 'Pin ' + a[0], true)}</div>`).join('')}</div>`,
  editor: () => `<div class="two">${framePreview()}<div>${row('Frame', sw('frame', 'Frame every capture'))}${V.frame ? row('Shape', sg('shape', ['Auto', '16:9', '4:3', '1:1'].map(s => [s, s]))) +
      row('Background', `<span class="dots">${BGS.map((g, k) => `<button type="button" data-k="bg" data-v="${k}" aria-label="Background ${k + 1}" aria-pressed="${V.bg === k}" style="background:${g}"></button>`).join('')}</span>`) +
      range('padding', 'Padding', 0, 64, 1) + range('corners', 'Corners', 0, 32, 1) + range('shadow', 'Shadow', 0, 1, .05) + row('', sw('winbar', 'Window bar')) : '<p class="hint off">Captures keep their own edges. Turn this on to add a background, corners and a shadow.</p>'}</div></div>
    <h3>Drawing</h3>${range('width', 'Line width', 1, 16, 1, ' px')}${row('Colors', `<span class="dots">${['#FF3B30', '#FF9F0A', '#FFD60A', '#30D158', '#0A84FF', '#BF5AF2', '#000', '#fff'].map(c => `<i style="background:${c}"></i>`).join('')}</span>`)}`,
  keys: () => {
    const changed = Object.keys(DEF).some(k => keys[k] !== DEF[k]);
    const fold = (id, t, set, p) => `<button type="button" class="fold" data-fold="${id}" aria-expanded="${V.open === id}">${t}<small>${Object.keys(set).length} keys</small>${I('chev', 16)}</button>${V.open === id ? `<div class="mini">${Object.keys(set).map(k => `<div><span>${k}</span>${kb(p + k)}</div>`).join('')}</div>` : ''}`;
    return `<h3>Anywhere in Windows<span class="sp"></span>${V.undo ? '<button type="button" class="btn" data-undo>Undo reset</button>' : ''}<button type="button" class="btn" data-reset ${changed ? '' : 'disabled'}>Reset all</button></h3><p class="hint">Click a shortcut, then press the new keys.</p>
      <div class="keys">${Object.keys(K0).map(k => `<span>${k}</span><span>${kb(k)}</span><span>${keys[k] !== DEF[k] ? `<button type="button" class="btn" data-one="${k}">Reset</button>` : ''}</span>`).join('')}</div>
      <div class="prt">${sw('prt', 'Print Screen also opens the capture bar')}</div>${fold('bar', 'While the capture bar is open', BAR0, 'b:')}${fold('ed', 'In the editor', ED0, 'e:')}`;
  },
  general: () => `<h3>Windows</h3>${row('Startup', sw('startup', 'Start with Windows'))}${row('Capture', sw('border', 'Hide the yellow border Windows adds'))}
    <h3>Screenshots</h3>${row('Auto-save', sw('autosave', 'Save every screenshot to the folder'))}${row('Folder', `<code>Pictures\\SnaprKaps</code><button type="button" class="btn">Change</button>`)}<p class="hint ind">Clips have their own folder, on the Record tab.</p>`
};
function paint(keepScroll) {
  const was = win.querySelector('.body')?.scrollTop || 0, act = document.activeElement, f = win.contains(act) ? [...act.attributes].filter(a => a.name.startsWith('data-')).map(a => `[${a.name}="${CSS.escape(a.value)}"]`).join('') : '';
  const pic = {record:'tab-record.png', about:'tab-about.png'}[V.tab], name = TABS.find(t => t[0] === V.tab)[1];
  win.innerHTML = `<div class="wtop"><img src="logo-16.svg" alt="" width="16" height="16"><div class="wname">${name}</div><div class="wbtn" aria-hidden="true"><span>${I('min', 14)}</span><span>${I('max', 14)}</span><span>${I('x', 14)}</span></div>
    <div class="tabs" role="tablist">${TABS.map(([k, t, ic]) => `<button type="button" class="tab" role="tab" data-tab="${k}" aria-selected="${V.tab === k}">${I(ic)}${t}</button>`).join('')}</div></div>
    <div class="body ${pic ? 'pic' : ''}" role="tabpanel" aria-label="${name}">${pic ? `<img src="${pic}" alt="${name} tab as it is in the app today">` : body[V.tab]()}</div>`;
  if (keepScroll) win.querySelector('.body').scrollTop = was;
  if (f) win.querySelector(f)?.focus({preventScroll:true});
}
win.addEventListener('click', e => {
  const t = e.target.closest('button'); if (!t) return; const d = t.dataset;
  if (d.tab) { V.tab = d.tab; V.listen = ''; return paint(); }
  if (d.k) V[d.k] = d.v === 'true' ? true : d.v === 'false' ? false : isNaN(d.v) ? d.v : Number(d.v);
  else if (d.t) { if (d.t.startsWith('pin')) V.pins[d.t.slice(3)] = !V.pins[d.t.slice(3)]; else V[d.t] = !V[d.t]; }
  else if (d.fold) V.open = V.open === d.fold ? '' : d.fold;
  else if (d.kb) V.listen = V.listen === d.kb ? '' : d.kb;
  else if ('reset' in d) { V.undo = keys; keys = {...DEF}; }
  else if ('undo' in d) { keys = V.undo; V.undo = null; }
  else if (d.one) keys[d.one] = DEF[d.one];
  else return;
  paint(true);
});
win.addEventListener('input', e => { const k = e.target.dataset.r; if (!k) return; V[k] = Number(e.target.value); e.target.nextElementSibling.textContent = V[k] + (k === 'width' ? ' px' : ''); const s = win.querySelector('.stagef'); if (s) s.outerHTML = framePreview(); });
addEventListener('keydown', e => {
  if (!V.listen || ['Control', 'Alt', 'Shift', 'Meta'].includes(e.key)) return;
  e.preventDefault();
  if (e.key !== 'Escape') { keys[V.listen] = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.code.replace(/^Key|^Digit/, '')].filter(Boolean).join(' '); V.undo = null; }
  V.listen = ''; paint(true);
});
function fitWin() { const w = win.parentElement.clientWidth - 20; win.style.zoom = Math.min(1, w / 740); }
paint(); fitWin(); addEventListener('resize', fitWin);
