{
const P = {
  // one icon family: 20 grid, 1.5 stroke, square corners, butt ends; drawn sharp, never filled (the bear logo is the only picture)
  region:'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4', window:'M3 4h14v12H3zM3 7.5h14', full:'M2.5 3.5h15v11h-15zM6 6.5h8v5H6zM7 17.5h6', monitor:'M2.5 3.5h15v11h-15zM7 17.5h6',
  mic:'M7.5 5.5a2.5 2.5 0 0 1 5 0v4a2.5 2.5 0 0 1-5 0zM4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v3',
  micoff:'M7.5 5.5a2.5 2.5 0 0 1 5 0v4a2.5 2.5 0 0 1-5 0zM4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v3M3 3l14 14',
  spk:'M3 7.5h3l4-3.5v12l-4-3.5H3zM13 7a4 4 0 0 1 0 6M15 4.5a7.5 7.5 0 0 1 0 11', pause:'M7 4v12M13 4v12', stop:'M5 5h10v10H5z',
  pen:'M4 16l1-4 8.5-8.5 3 3L8 15zM11.5 5.5l3 3', x:'M5 5l10 10M15 5L5 15', arrow:'M4 16L16 4M9 4h7v7', rect:'M3 5h14v10H3z',
  text:'M4 4h12M10 4v12M7 16h6', sel:'M5 3v13l3.5-3.5 2.5 5 2-1-2.5-5H15z', hl:'M5 13l7-9 4 3-7 9H5zM3 18h14', step:'M10 3a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM8.5 7.5L10.5 6v8',
  blur:'M3 3h4v4H3zM13 3h4v4h-4zM8 8h4v4H8zM3 13h4v4H3zM13 13h4v4h-4z', trash:'M3.5 5.5h13M8 5.5V3h4v2.5M5.5 5.5l1 11.5h7l1-11.5',
  folder:'M2.5 5h5.5l2 2h7.5v9h-15z', search:'M8.5 3a5.5 5.5 0 1 0 0 11a5.5 5.5 0 0 0 0-11zM12.5 12.5L17 17', chev:'M6 8l4 4 4-4', updown:'M7 8l3-3 3 3M7 12l3 3 3-3',
  copy:'M7 7h10v10H7zM13 7V3H3v10h4', frame:'M3 3h14v14H3zM6 6h8v8H6z', ocr:'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4M7 7.5h6M10 7.5V13',
  rec:'M10 4a6 6 0 1 0 0 12a6 6 0 0 0 0-12zM10 8a2 2 0 1 0 0 4a2 2 0 0 0 0-4z', keys:'M2 5h16v10H2zM5 8h2M9 8h2M13 8h2M6 12h8',
  gear:'M10 7a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM10 2v3M10 15v3M2 10h3M15 10h3M4.3 4.3l2.1 2.1M13.6 13.6l2.1 2.1M4.3 15.7l2.1-2.1M13.6 6.4l2.1-2.1',
  info:'M10 3a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM10 9v5M10 6v1.5', save:'M3 3h11l3 3v11H3zM6 3v4h7V3M6 17v-6h8v6', min:'M5 10h10', max:'M5 5h10v10H5z',
  video:'M2.5 5h11v10h-11zM13.5 8.5l4-2.5v8l-4-2.5'
};
const I = (n, s = 20) => `<svg class="i" width="${s}" height="${s}" viewBox="0 0 20 20" aria-hidden="true"><path d="${P[n]}"/></svg>`;

// Round 2: three mixes of "smoked lens" (thin dark glass) and "frosted slab" (thick, heavy frost), owner verdict 2026-12-15.
const D = [
  {id:'a', num:'1', name:'Dusk & Frost', form:'capsule', logo:true, picked:true,
   thesis:'Small floating bars are a thin smoked lens inside a soft frosted rim, so your work shows through; big windows are thick frosted slabs, so every word stays easy to read.',
   facts:[['Material', 'Smoked core with a frosted rim; frosted windows'], ['Signature', 'The bear is the grip of every bar; the chosen tab wears its ears'], ['Icons', 'One sharp family: 20 grid, 1.5 stroke, square corners'],
          ['Motion', 'Bars condense in 160 ms; windows never move; nothing glows'], ['Build', 'Bars: DWM Acrylic popup. Capture bar: D2D blur. Windows: Mica + egui']],
   chips:[['Ground','#18181B'],['Smoke','rgb(26 26 30/.72)'],['Rim','rgb(255 255 255/.1)'],['Frost','rgb(46 46 52/.86)'],['Text','#E6E3DC'],['Muted','#9C9991'],['Yellow','#FFC93C'],['Live','#FF7A66']]},
  {id:'b', num:'2', name:'Pebbles', form:'islands',
   thesis:'Every group of controls floats as its own soft frosted pebble, so a bar reads at a glance and feels as friendly as the widgets on a phone.',
   facts:[['Material', 'Round frosted pebbles with a smoky tint'], ['Signature', 'A round yellow Record pebble'], ['Motion', 'Pebbles slide together into one bar when recording starts'],
          ['Build', 'All pebbles in one layered window, blur drawn with D2D']],
   chips:[['Ground','#18181B'],['Pebble','rgb(34 34 39/.8)'],['Frost','rgb(42 42 48/.9)'],['Text','#E6E3DC'],['Muted','#9C9991'],['Yellow','#FFC93C'],['Live','#FF7A66']]},
  {id:'c', num:'3', name:'Lens', form:'lens',
   thesis:'The app is a camera: a clear smoked lens inside a thick frosted bezel, a shutter button for Record, and a yellow focus ring on whatever is active.',
   facts:[['Material', 'Smoked core inside a frosted bezel'], ['Signature', 'Shutter button and yellow focus ring'], ['Motion', 'The focus ring snaps to the hovered control; the shutter presses in 1 px'],
          ['Build', 'Bezel and ring drawn with D2D over DWM Acrylic; settings tabs reuse the ring']],
   chips:[['Ground','#18181B'],['Lens','rgb(22 22 26/.7)'],['Bezel','rgb(255 255 255/.1)'],['Text','#E6E3DC'],['Muted','#9C9991'],['Yellow','#FFC93C'],['Live','#FF7A66']]}
];

const SEC = [['capture','Capture','region'],['record','Record','video'],['files','Files','folder'],['keys','Shortcuts','keys'],['general','General','gear'],['about','About','info']];
// [id, label, tag]; tag: new = new setting, moved = was only on the bar, merged = was in 2-3 places, renamed = old name was jargon; '>' = link to where it lives
const MAP = {
  capture:[['bar-pos','Bar position'],['bar-apps','Apps on the bar'],['bar-merge','One button for all screens'],['bar-hint','Hints under the bar'],['bar-dim','Fade until hovered'],['bar-anim','Small animations'],
    ['pinned-apps','Pinned apps','merged'],['borderless','Hide the yellow border Windows adds','renamed'],['frame-default','Default frame','merged']],
  record:[['mp4-size','MP4 size','new'],['mp4-fps','MP4 frame rate','new'],['gif-size','GIF size','new'],['gif-fps','GIF frame rate','new'],['clips-folder','Clips folder','new'],
    ['audio-system','System sound at start','moved'],['audio-mic','Microphone at start','moved'],['countdown','Countdown','new'],['toast-click','Clicking the notice opens','new']],
  files:[['autosave','Auto-save screenshots'],['autosave-folder','Screenshots folder','merged'],['editor-width','Editor line width'],['editor-palette','Editor colours'],['>','Clips folder: see Record']],
  keys:[['replace-prtsc','Print Screen opens SnaprKaps','merged'],['keys-system','Shortcuts anywhere'],['keys-bar','Capture bar shortcuts'],['keys-editor','Editor shortcuts'],['keys-reset','Reset all shortcuts'],['>','Start with Windows: see General']],
  general:[['startup','Start with Windows','merged'],['startup-page','Open Windows startup apps'],['>','Transparency follows Windows']],
  about:[['version','Version (copy)'],['privacy','Privacy: 100% offline'],['report','Report a problem'],['licences','Open-source licences']]
};

const G = (d, cls, style, inner) => `<div class="glass ${cls}" style="${style}">${inner}</div>`;
const grip = d => d.logo ? `<span class="grip" title="SnaprKaps: drag to move"><img src="logo-20.svg" alt="" width="20" height="20"></span>` : '';
const tip = t => `<span class="tip">${t}</span>`;
// icon-first button: label only when given; tooltip text goes to title + aria-label
const btn = (ic, name, t = '', x = '', extra = '') => `<button type="button" class="btn ${t ? '' : 'icon'} ${x}" title="${name}" aria-label="${name}">${ic ? I(ic) : ''}${t ? `<span>${t}</span>` : ''}${extra}</button>`;
const seg = (items, on) => `<span class="seg">${items.map(([ic, name, t], k) => btn(ic, name, t, k === on ? 'sel' : '')).join('')}</span>`;
const sep = '<i class="sep"></i>';
const meter = '<span class="meter" aria-hidden="true">' + [6, 11, 15, 9, 13, 7, 4].map(h => `<span style="height:${h}px"></span>`).join('') + '</span>';
const cx = (top) => `left:50%;top:${top}px;transform:translateX(-50%)`;
const recBtn = (d, live) => d.form === 'lens'
  ? `<button type="button" class="btn shutter ${live ? 'live' : ''}" title="${live ? 'Stop and save' : 'Record'}" aria-label="${live ? 'Stop and save' : 'Record'}"><i></i></button>`
  : d.form === 'islands'
    ? `<button type="button" class="btn pri round" title="${live ? 'Stop and save' : 'Record'}" aria-label="${live ? 'Stop and save' : 'Record'}">${live ? I('stop') : '<i class="dot"></i>'}</button>`
    : `<button type="button" class="btn pri" title="${live ? 'Stop and save' : 'Record'}">${live ? I('stop') : '<i class="dot"></i>'}<span>${live ? 'Stop' : 'Record'}</span></button>`;
// one bar = groups of controls; capsule and lens join them in one piece of glass, pebbles give each group its own
const bar = (d, style, groups, cls = '') => d.form === 'islands'
  ? `<div class="isl ${cls}" style="${style}">${groups.map(g => G(d, 'gm pill', '', g)).join('')}</div>`
  : G(d, `gm bar ${cls}`, style, groups.join(sep));

function backdrop(kind) {
  if (kind === 'white') return `<div class="bd bd-white"><b>Quarterly sales summary</b><div class="cols2"><p>Total sales rose against last quarter. Office supplies grew fastest while home goods held steady. The northern team closed two large deals in August, and most new customers came through the online shop. Shipping cost per item fell after the courier change.</p><p>Next quarter we focus on slow-moving stock and try bundle offers. Accounts asks for the real figures by the 5th of each month.</p></div><table><tr><td>Office supplies</td><td>1,284,500</td></tr><tr><td>Home goods</td><td>842,120</td></tr><tr><td>Toys and games</td><td>311,900</td></tr><tr><td>Total</td><td>2,438,520</td></tr></table></div>`;
  if (kind === 'code') return `<div class="bd bd-code"><span class="c">// sample code, not a real project file</span>
<span class="k">pub fn</span> <span class="f">next_slot</span>(clock: &amp;<span class="t">Clock</span>, now: <span class="t">Instant</span>) -&gt; <span class="t">Option</span>&lt;<span class="t">u64</span>&gt; {
    <span class="k">let</span> elapsed = now.<span class="f">duration_since</span>(clock.start);
    <span class="k">if</span> clock.paused {
        <span class="k">return</span> <span class="t">None</span>;
    }
    <span class="k">let</span> slot = elapsed.<span class="f">as_nanos</span>() / clock.period_ns;
    <span class="k">if</span> slot &lt;= clock.last_slot {
        <span class="k">return</span> <span class="t">None</span>; <span class="c">// same frame time, skip</span>
    }
    <span class="t">Some</span>(slot <span class="k">as</span> <span class="t">u64</span>)
}

<span class="k">fn</span> <span class="f">gif_delay</span>(fps: <span class="t">u32</span>, k: <span class="t">u64</span>) -&gt; <span class="t">u16</span> {
    <span class="k">let</span> a = (k * <span class="n">100</span>) / fps <span class="k">as</span> <span class="t">u64</span>;
    <span class="k">let</span> b = ((k + <span class="n">1</span>) * <span class="n">100</span>) / fps <span class="k">as</span> <span class="t">u64</span>;
    (b - a) <span class="k">as</span> <span class="t">u16</span>
}

<span class="c">#[test]</span>
<span class="k">fn</span> <span class="f">fifteen_fps_keeps_real_time</span>() {
    <span class="k">let</span> total: <span class="t">u64</span> = (<span class="n">0</span>..<span class="n">15</span>).<span class="f">map</span>(|k| <span class="f">gif_delay</span>(<span class="n">15</span>, k) <span class="k">as</span> <span class="t">u64</span>).<span class="f">sum</span>();
    <span class="f">assert_eq!</span>(total, <span class="n">100</span>, <span class="s">"one second of GIF"</span>);
}</div>`;
  return `<div class="bd bd-photo"><i class="sun"></i><i class="hill h1"></i><i class="hill h2"></i><i class="lake"></i><i class="hill h3"></i>${[60, 120, 760, 820, 870].map((x, k) => `<i class="tree" style="left:${x}px;transform:scale(${1 - k * 0.08})"></i>`).join('')}<i class="bird" style="left:300px;top:90px"></i><i class="bird" style="left:340px;top:70px"></i></div>`;
}

const setupBar = (d, top, w) => bar(d, cx(top, w), [
  grip(d) + btn('region', 'Change area'),
  seg([['', 'MP4 video', 'MP4'], ['', 'GIF', 'GIF']], 0) + btn('', 'Size and frame rate', '1080p 30', 'opt', I('chev', 14)),
  btn('spk', 'System sound: on', '', 'on') + btn('micoff', 'Microphone: off', '', 'off', tip('Microphone: off')),
  recBtn(d, false),
  btn('x', 'Close')]);
const liveBar = (d, top, w) => bar(d, cx(top, w), [
  grip(d) + `<span class="time"><i class="dot"></i>00:12.4</span>${meter}`,
  btn('pause', 'Pause') + btn('pen', 'Draw') + btn('mic', 'Microphone'),
  recBtn(d, true),
  btn('trash', 'Discard')], 'live');
const sel = (x, y, w, h, dim) => `<div class="selr ${dim ? 'dim' : ''}" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px"><i class="cmk tl"></i><i class="cmk tr"></i><i class="cmk bl"></i><i class="cmk br"></i></div>`;
const apps = [['C', '#5BA3F5', '#0E1A2B', 'Chrome'], ['F', '#F2C14E', '#2A1E05', 'Figma'], ['N', '#7FD18B', '#0D2412', 'Notepad']].map(([l, bg, fg, n]) => `<span class="app" title="${n}" style="background:${bg};color:${fg}">${l}</span>`).join('');
const toolbar = (d, top, w) => bar(d, cx(top, w), [
  grip(d) + seg([['region', 'Area'], ['window', 'Window'], ['full', 'Full screen']], 0),
  apps,
  seg([['monitor', 'Screen 1', '1'], ['monitor', 'Screen 2', '2']], 0),
  btn('rec', 'Record this area') + btn('ocr', 'Copy text'),
  btn('x', 'Close')]);
const sizeChip = (d, style, t) => G(d, 'gs chipg', style, `<span>${t}</span>`);

function boardRecord(d, bd) {
  return backdrop(bd) + sel(120, 34, 720, 330) + `<span class="tag" style="left:20px;top:402px">Ready</span><span class="tag" style="left:20px;top:472px">Recording</span>` +
    setupBar(d, 388, 470) + liveBar(d, 458, 380);
}
function boardCapture(d, bd) {
  return backdrop(bd) + sel(250, 70, 460, 270, true) + sizeChip(d, 'left:250px;top:32px', '460 × 270') + toolbar(d, 360, 520) +
    G(d, 'gs chipg', cx(426, 300), `<span><b class="kc">Enter</b> capture</span><span><b class="kc">Esc</b> cancel</span><span><b class="kc">Space</b> move</span>`);
}

// settings: Apple-style top toolbar of icon tabs, right-aligned labels, live preview; Windows caption buttons on the right
const pop = t => `<span class="pop">${t}${I('updown', 14)}</span>`;
const tg = (on, name) => `<span class="tg ${on ? 'on' : ''}" role="img" aria-label="${name}: ${on ? 'on' : 'off'}"></span>`;
const sg = (items, on) => `<span class="seg2">${items.map((t, k) => `<button type="button" class="${k === on ? 'sel' : ''}">${t}</button>`).join('')}</span>`;
const fr = (id, lb, ctl) => `<div class="fr" data-setting="${id}"><span class="fl">${lb}:</span><span class="fc">${ctl}</span></div>`;
const winBar = (t, center, d) => `<div class="tbar ${center ? 'c' : ''}">${d && d.logo ? '<img class="wlogo" src="logo-16.svg" alt="" width="16" height="16">' : ''}<span class="tt">${t}</span><span class="wb"><span>${I('min', 14)}</span><span>${I('max', 14)}</span><span>${I('x', 14)}</span></span></div>`;
const preview = d => `<div class="pv content" aria-label="Live preview">${sel(30, 22, 200, 104)}<span class="pvl">1920 × 1080 · 30 fps</span>` +
  bar(d, 'left:50%;top:140px;transform:translateX(-50%)', [btn('region', 'Change area'), btn('spk', 'System sound') + btn('micoff', 'Microphone'), recBtn(d, false)], 'mini') + `</div>`;

function boardSettings(d, bd) {
  const tabs = `<nav class="tb" data-nav="toolbar">${SEC.map(([k, t, ic]) => `<a href="#" class="tab ${k === 'record' ? 'act' : ''}"><span class="ti">${I(ic, 20)}</span><span class="tl">${t}</span></a>`).join('')}</nav>`;
  const body = `<div class="sbody content">
    <div class="top2">${preview(d)}<div class="form">
      ${fr('mp4-size', 'MP4 size', pop('1080p'))}${fr('mp4-fps', 'MP4 frame rate', sg(['30', '60'], 0))}
      ${fr('gif-size', 'GIF size', pop('720p'))}${fr('gif-fps', 'GIF frame rate', sg(['10', '15', '20'], 1))}
      ${fr('countdown', 'Countdown', sg(['Off', '3 s', '5 s'], 1))}</div></div>
    <h4>Sound</h4><p class="help">Uses your Windows default speakers and microphone.</p>
    <div class="tbl"><span class="th2">Source</span><span class="th2">Record from the start</span>
      <span class="src" data-setting="audio-system">${I('spk')}System sound</span>${tg(true, 'System sound')}
      <span class="src" data-setting="audio-mic">${I('mic')}Microphone</span>${tg(false, 'Microphone')}</div>
    <h4>Files</h4><p class="help">Clips have their own folder, even when auto-save is off.</p>
    <div class="form wide">${fr('clips-folder', 'Clips folder', `<span class="path">Videos\\SnaprKaps</span><span class="pop">${I('folder', 14)}Change</span>`)}
      ${fr('toast-click', 'Clicking the notice opens', pop('The clip'))}</div>
  </div>`;
  return backdrop(bd) + `<div class="win mica set" data-scope="settings-${d.id}" style="left:110px;top:30px;width:740px;height:660px">${winBar('Record', true, d)}${tabs}${body}</div>`;
}

function boardEditor(d, bd) {
  const tools = [['sel', 'Select'], ['arrow', 'Arrow'], ['rect', 'Box'], ['pen', 'Pen'], ['hl', 'Highlighter'], ['text', 'Text'], ['step', 'Step number'], ['blur', 'Blur']];
  const thumbs = ['#c9d6e8', '#e9dcc4', '#2c3440', '#f3f3f3', '#5a7a5f', '#d8c7e6', '#3b2f2a', '#e6e2d6'].map((c, k) => `<div class="th content"><i style="background:${c}"></i><span>${k < 3 ? 'Today' : 'Yesterday'} ${14 - k}:0${k}</span></div>`).join('');
  return backdrop(bd) +
    `<div class="win mica" style="left:20px;top:20px;width:610px;height:500px">${winBar('Editor · Shot 14:32', false, d)}<div class="canvas content">
      <div class="shot"><b>Price quote</b>Item 1: meeting table set × 2<br>Item 2: office chair × 12<br>Delivery within 14 days of approval<br>Prices include VAT
        <i class="anno" style="left:14px;top:40px;width:250px;height:28px"></i><i class="stepn" style="left:270px;top:42px">1</i></div>
      ${bar(d, 'left:50%;top:12px;transform:translateX(-50%)', [tools.map(([ic, n], k) => btn(ic, n, '', k === 1 ? 'sel' : '')).join('')])}
      ${bar(d, 'left:50%;bottom:12px;transform:translateX(-50%)', [`<button type="button" class="btn pri" title="Copy">${I('copy')}<span>Copy</span></button>`, btn('save', 'Save as file') + btn('frame', 'Frame') + btn('ocr', 'Copy text')])}
    </div></div>` +
    `<div class="win mica" style="left:650px;top:20px;width:290px;height:500px">${winBar('Library', false, d)}<div class="lib content"><div class="thumbs" style="padding-top:62px">${thumbs}</div>
      ${bar(d, 'left:8px;right:8px;top:8px', [btn('search', 'Search', 'Search'), seg([['', 'Screenshots', 'Shots'], ['', 'Clips', 'Clips']], 0)], 'spread')}</div></div>`;
}

function boardContrast(d) {
  const off = {white: '0px,0px', code: '0px,-10px', photo: '-380px,-150px'};
  return ['white', 'code', 'photo'].map((k, i) => `<div style="position:absolute;left:${16 + i * 314}px;top:16px;width:298px;height:268px;overflow:hidden;border-radius:6px">
    <div style="position:absolute;width:960px;height:540px;transform:translate(${off[k]})">${backdrop(k)}</div>
    ${bar(d, 'left:12px;top:22px', [`<span class="time"><i class="dot"></i>00:12.4</span>`, btn('pause', 'Pause'), recBtn(d, true)], 'live')}
    ${bar(d, 'left:12px;top:96px', [seg([['region', 'Area'], ['window', 'Window'], ['full', 'Full screen']], 0), btn('x', 'Close')])}
    ${sizeChip(d, 'left:12px;top:170px', '1052 × 720')}
    <span class="tag" style="left:12px;bottom:10px">${{white: 'White page', code: 'Dark code', photo: 'Photo'}[k]}</span></div>`).join('');
}

const BOARDS = [['record', 'Recording bar', boardRecord, ''], ['capture', 'Capture toolbar', boardCapture, ''],
  ['settings', 'Settings · Record', boardSettings, 'tall'], ['editor', 'Editor + Library', boardEditor, ''], ['contrast', 'Readability: white, dark, photo', boardContrast, 'short']];

function mapHTML() {
  return `<section class="map" id="map" data-scope="map"><h2>Settings map</h2>
  <p>Grouped by job. Each setting lives in one place; changes apply right away, no Save button.
  <span class="legend"><b class="tg2 new">new</b><b class="tg2 moved">moved</b> was only on the bar <b class="tg2 merged">merged</b> was in 2–3 places <b class="tg2 renamed">renamed</b> old name was jargon</span></p>
  <div class="cols">${SEC.map(([k, t, ic]) => `<div class="col" data-section="${k}"><h3>${I(ic)}${t}</h3><ul>${MAP[k].map(([id, lb, tag]) => id === '>' ? `<li class="link">${lb}</li>` : `<li data-setting="${id}">${lb}${tag ? ` <b class="tg2 ${tag}">${tag}</b>` : ''}</li>`).join('')}</ul></div>`).join('')}</div></section>`;
}

function dirHTML(d, bd) {
  return `<section class="dir dir-${d.id}" id="dir-${d.id}" data-direction="${d.id}">
  <div class="dh"><span class="letter">${d.num}</span><h2>${d.name}${d.picked ? ' <span class="picked">Picked · round 3</span>' : ''}</h2><p class="thesis">${d.thesis}</p></div>
  <div class="facts">${d.facts.map(([k, v]) => `<span>${k} <b>${v}</b></span>`).join('')}
  <span class="chips">${d.chips.map(([n, c]) => `<span class="chip"><i style="background:${c}"></i>${n}</span>`).join('')}</span></div>
  <div class="boards">${BOARDS.map(([k, t, fn, sz]) => `<figure class="board" data-board="${k}" style="margin:0"><h3>${t}</h3><div class="fit"><div class="stage ${sz}" data-bd-host="${k !== 'contrast'}">${fn(d, bd)}</div></div></figure>`).join('')}</div></section>`;
}

const app = document.getElementById('app');
let bd = 'photo';
function render() { app.innerHTML = mapHTML() + D.map(d => dirHTML(d, bd)).join(''); fit(); }
function fit() {
  for (const f of document.querySelectorAll('.fit')) {
    const s = f.firstElementChild; const z = Math.min(1, f.clientWidth / 960);
    s.style.zoom = z;
  }
}
const fitObs = new ResizeObserver(fit);
fitObs.observe(app);
function setTransparency(on) { document.documentElement.dataset.transparency = on ? 'on' : 'off'; const b = document.getElementById('tr-off'); if (b) b.setAttribute('aria-pressed', String(!on)); }
function setBackdrop(k) {
  bd = k;
  for (const st of document.querySelectorAll('.stage[data-bd-host=true]')) { const old = st.querySelector(':scope > .bd'); if (old) old.outerHTML = backdrop(k); }
  for (const b of document.querySelectorAll('[data-bd]')) b.setAttribute('aria-pressed', String(b.dataset.bd === k));
}
for (const b of document.querySelectorAll('[data-bd]')) b.addEventListener('click', () => setBackdrop(b.dataset.bd));
const tb = document.getElementById('tr-off');
if (tb) tb.addEventListener('click', () => setTransparency(document.documentElement.dataset.transparency === 'off'));
setTransparency(true);
render();
window.__canvas = {ready: true, setTransparency, setBackdrop, directions: D.map(d => d.id)};
}
