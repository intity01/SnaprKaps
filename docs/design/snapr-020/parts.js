// Icons: the bars' own family (20 grid, 1.5 stroke, square ends), plus the editor's new ones. Backdrops come from SNAPR-018.
const P = {
  select: 'M5 2.5L15.5 11.5H10L5 16.5z', arrow: 'M4 16L15.5 4.5M8.5 4h7.5v7.5', rect: 'M3.5 5h13v10h-13z',
  pen: 'M4 16l1-4 8.5-8.5 3 3L8 15zM11.5 5.5l3 3', marker: 'M6.5 10.5L13 4l3 3-6.5 6.5h-3zM3 17h14', text: 'M4 6.5V4h12v2.5M10 4v12M7.5 16h5',
  step: 'M10 2.5a7.5 7.5 0 1 0 0 15a7.5 7.5 0 0 0 0-15zM8 8l2.25-1.75V14', blur: 'M10 2.5L5.5 9a5.5 5.5 0 1 0 9 0z',
  mosaic: 'M3 3h14v14H3zM7.67 3v14M12.33 3v14M3 7.67h14M3 12.33h14', crop: 'M6 2v12h12M2 6h12v12',
  eraser: 'M3.5 12L12 3.5l4.5 4.5L8 16.5zM7.75 7.75l4.5 4.5M8 16.5h9', sticker: 'M10 2.5a7.5 7.5 0 1 0 0 15a7.5 7.5 0 0 0 0-15zM7.5 7v2M12.5 7v2M6.5 11.5a3.8 3.8 0 0 0 7 0',
  undo: 'M7 4L3.5 7.5L7 11M3.5 7.5h8.5a4.25 4.25 0 0 1 0 8.5h-5', redo: 'M13 4L16.5 7.5L13 11M16.5 7.5H8a4.25 4.25 0 0 0 0 8.5h5',
  eye: 'M2 10L5.5 6.5a6.4 6.4 0 0 1 9 0L18 10L14.5 13.5a6.4 6.4 0 0 1-9 0zM10 7.8a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 0 0 0-4.4z', frame: 'M2.5 3.5h15v13h-15zM6 7h8v6H6z',
  ocr: 'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4M7 7.5h6M10 7.5V13', save: 'M3.5 3.5H14l2.5 2.5v10.5h-13zM7 3.5v4h5.5v-4M6.5 16.5v-5h7v5', copy: 'M7 7h9.5v9.5H7zM13 4V3.5H3.5V13H4',
  minus: 'M5 10h10', plus: 'M5 10h10M10 5v10', x: 'M5 5l10 10M15 5L5 15', min: 'M5 10h10', max: 'M5 5h10v10H5z'
};
const I = (n, s = 20) => `<svg class="i" width="${s}" height="${s}" viewBox="0 0 20 20" aria-hidden="true"><path d="${P[n]}"/></svg>`;

// a ridge line from a few sines, so the hills look drawn and never repeat
function ridge(y, amp, k, shift) {
  let d = `M0 900V${y}`;
  for (let x = 0; x <= 1600; x += 16) d += `L${x} ${(y - amp * (.55 * Math.sin(x / k + shift) + .3 * Math.sin(x / (k * .41) + shift * 2.3) + .15 * Math.sin(x / (k * .13) + shift * 5))).toFixed(1)}`;
  return d + 'V900z';
}
let photoN = 0;
function photo() {
  const id = 'p' + photoN++;
  const water = [...Array(26)].map((_, i) => { const y = 668 + i * 8.6, w = 190 - i * 4 + 46 * Math.sin(i * 2.4); return `<path d="M${(1010 - w / 2 + 16 * Math.sin(i * 1.7)).toFixed(0)} ${y}h${w.toFixed(0)}" stroke-opacity="${(.6 - i * .018).toFixed(2)}"/>`; }).join('');
  return `<svg viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><defs>
    <linearGradient id="${id}s" x2="0" y2="1"><stop stop-color="#34295c"/><stop offset=".38" stop-color="#8c5688"/><stop offset=".62" stop-color="#e88f78"/><stop offset=".76" stop-color="#fbd0a0"/></linearGradient>
    <linearGradient id="${id}w" x2="0" y2="1"><stop stop-color="#e39a83"/><stop offset=".4" stop-color="#8d5f8d"/><stop offset="1" stop-color="#2f2750"/></linearGradient></defs>
    <path fill="url(#${id}s)" d="M0 0h1600v900H0z"/><circle cx="1010" cy="520" r="62" fill="#fff0cf"/>
    <path fill="#b9708a" d="${ridge(560, 70, 150, 1)}"/><path fill="#854f80" d="${ridge(612, 62, 120, 3.4)}"/><path fill="#553a6c" d="${ridge(650, 40, 170, 5.2)}"/>
    <path fill="url(#${id}w)" d="M0 660h1600v240H0z"/><g stroke="#ffe3b8" stroke-width="3">${water}</g>
    <path fill="#271f40" d="${ridge(850, 34, 210, 2.2)}"/></svg>`;
}
const CODE = `<s>// sample code, not a real project file</s>
<i>pub fn</i> <u>next_slot</u>(clock: &amp;Clock, now: Instant) -&gt; Option&lt;u64&gt; {
    <i>let</i> elapsed = now.<u>duration_since</u>(clock.start);
    <i>if</i> clock.paused {
        <i>return</i> None;
    }
    <i>let</i> slot = elapsed.<u>as_nanos</u>() / clock.period_ns;
    <i>if</i> slot &lt;= clock.last_slot {
        <i>return</i> None;
    }
    Some(slot <i>as</i> u64)
}

<i>fn</i> <u>gif_delay</u>(fps: u32, k: u64) -&gt; u16 {
    <i>let</i> a = (k * 100) / fps <i>as</i> u64;
    <i>let</i> b = ((k + 1) * 100) / fps <i>as</i> u64;
    (b - a) <i>as</i> u16
}

<s>#[test]</s>
<i>fn</i> <u>fifteen_fps_keeps_real_time</u>() {
    <i>let</i> total: u64 = (0..15).<u>map</u>(|k| <u>gif_delay</u>(15, k) <i>as</i> u64).<u>sum</u>();
    <u>assert_eq!</u>(total, 100);
}`;
const PARA = 'Total sales rose against last quarter. Office supplies grew fastest while home goods held steady. The northern team closed two large deals in August, and most new customers came through the online shop. Shipping cost per item fell after the courier change. Next quarter we focus on slow-moving stock and try bundle offers. ';
function setBackdrop(el, kind) {
  el.className = 'bd ' + (kind === 'photo' ? '' : kind);
  el.innerHTML = kind === 'photo' ? photo() : kind === 'white' ? `<b>Quarterly sales summary</b><div>${PARA.repeat(5)}</div>` : CODE;
}
// the rim brightens where the pointer is
document.addEventListener('pointermove', e => {
  const g = e.target.closest?.('.glass'); if (!g) return;
  const r = g.getBoundingClientRect(), z = r.width / g.offsetWidth || 1;
  g.style.setProperty('--mx', (e.clientX - r.left) / z + 'px'); g.style.setProperty('--my', (e.clientY - r.top) / z + 'px');
});
