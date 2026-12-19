// Shared pieces: the icon family from SNAPR-016 (20 grid, 1.5 stroke, square corners) and the drawn backdrops.
const P = {
  region:'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4', window:'M3 4h14v12H3zM3 7.5h14', full:'M2.5 3.5h15v11h-15zM6 6.5h8v5H6zM7 17.5h6', monitor:'M2.5 3.5h15v11h-15zM7 17.5h6',
  all:'M6.5 3.5h11v8h-11zM4 6.5H2.5v8h11V14M6 17.5h6', mic:'M7.5 5.5a2.5 2.5 0 0 1 5 0v4a2.5 2.5 0 0 1-5 0zM4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v3',
  micoff:'M7.5 5.5a2.5 2.5 0 0 1 5 0v4a2.5 2.5 0 0 1-5 0zM4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v3M3 3l14 14',
  spk:'M3 7.5h3l4-3.5v12l-4-3.5H3zM13 7a4 4 0 0 1 0 6M15 4.5a7.5 7.5 0 0 1 0 11', spkoff:'M3 7.5h3l4-3.5v12l-4-3.5H3zM13 8l4 4M17 8l-4 4',
  pause:'M7 4v12M13 4v12', play:'M6 4l10 6-10 6z', stop:'M5 5h10v10H5z', pen:'M4 16l1-4 8.5-8.5 3 3L8 15zM11.5 5.5l3 3', x:'M5 5l10 10M15 5L5 15',
  trash:'M3.5 5.5h13M8 5.5V3h4v2.5M5.5 5.5l1 11.5h7l1-11.5', folder:'M2.5 5h5.5l2 2h7.5v9h-15z', chev:'M5 7.5l5 5 5-5', ocr:'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4M7 7.5h6M10 7.5V13',
  video:'M2.5 5h11v10h-11zM13.5 8.5l4-2.5v8l-4-2.5', keys:'M2 5h16v10H2zM5 8h2M9 8h2M13 8h2M6 12h8', info:'M10 3a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM10 9v5M10 6v1.5', min:'M5 10h10', max:'M5 5h10v10H5z',
  gear:'M10 7a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM10 2v3M10 15v3M2 10h3M15 10h3M4.3 4.3l2.1 2.1M13.6 13.6l2.1 2.1M4.3 15.7l2.1-2.1M13.6 6.4l2.1-2.1'
};
const I = (n, s = 20) => `<svg class="i" width="${s}" height="${s}" viewBox="0 0 20 20" aria-hidden="true"><path d="${P[n]}"/></svg>`;
const calm = matchMedia('(prefers-reduced-motion:reduce)');
const APPS = [['Chrome', 'C', '#5BA3F5', '#0E1A2B'], ['Figma', 'F', '#F2A14E', '#2A1705'], ['Notepad', 'N', '#7FD18B', '#0D2412'], ['Word', 'W', '#8FA6FF', '#101A3A'], ['Slack', 'S', '#E58BB5', '#330F20'], ['Excel', 'E', '#5CC7B2', '#08261F']];
const appIcon = a => `<i class="app" style="background:${a[2]};color:${a[3]};font-style:normal">${a[1]}</i>`;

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
