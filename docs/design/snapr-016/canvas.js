{
const P = {
  region:'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4', window:'M3 4h14v12H3zM3 7h14', full:'M2 4h16v11H2zM7 18h6',
  mic:'M10 3a2.5 2.5 0 0 1 2.5 2.5v4a2.5 2.5 0 0 1-5 0v-4A2.5 2.5 0 0 1 10 3zM5 9.5a5 5 0 0 0 10 0M10 14.5V17',
  spk:'M3 8h3l4-3v10l-4-3H3zM13 7.5a3.5 3.5 0 0 1 0 5M15 5a7 7 0 0 1 0 10', pause:'M7 4v12M13 4v12', stop:'M5 5h10v10H5z',
  pen:'M4 16l2.5-.5L15 7l-2-2-8.5 8.5zM12 6l2 2', x:'M5 5l10 10M15 5L5 15', arrow:'M4 16L15 5M8 5h7v7', rect:'M4 5h12v10H4z',
  text:'M5 5h10M10 5v11', sel:'M5 3l9 6-4 1-2 4z', hl:'M4 16h12M6 12l6-8 3 2-6 8z', step:'M10 3a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM9 7l1.5-1v8',
  blur:'M4 4h3v3H4zM9 4h3v3H9zM14 4h2v3h-2zM4 9h3v3H4zM9 9h3v3H9zM4 14h3v2H4z', trash:'M5 6h10M8 6V4h4v2M6 6l1 10h6l1-10',
  folder:'M3 6h5l2 2h7v8H3z', search:'M9 4a5 5 0 1 0 0 10a5 5 0 0 0 0-10zM13 13l4 4', chev:'M6 8l4 4 4-4', monitor:'M3 4h14v10H3zM8 17h4',
  copy:'M7 7h9v9H7zM4 13V4h9', frame:'M3 3h14v14H3zM6 6h8v8H6z', ocr:'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4M7 8h6M10 8v5',
  rec:'M10 4a6 6 0 1 0 0 12a6 6 0 0 0 0-12z', keys:'M2 6h16v9H2zM5 9h1M8 9h1M11 9h1M14 9h1M6 12h8',
  gear:'M10 7a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM10 2v3M10 15v3M2 10h3M15 10h3M4.3 4.3l2.1 2.1M13.6 13.6l2.1 2.1M4.3 15.7l2.1-2.1M13.6 6.4l2.1-2.1',
  info:'M10 3a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM10 9v5M10 6.5v.5', save:'M4 4h10l2 2v10H4zM7 4v4h6V4M7 16v-5h6v5', min:'M5 10h10', max:'M5 5h10v10H5z'
};
const I = (n, s = 16) => `<svg class="i" width="${s}" height="${s}" viewBox="0 0 20 20" aria-hidden="true"><path d="${P[n]}"/></svg>`;

const D = [
  {id:'a', name:'เลนส์ควัน', en:'Smoked acrylic', nav:'sidebar', navName:'แถบซ้ายแบบ Windows 11',
   cat:'มาตรฐานของ Windows 11 ทำให้ประณีตที่สุด', sig:'แคปซูลบางกับขอบแสงบนซ้าย', motion:'สปริงสั้น 160 ms: แถบขยายพร้อมเบลอเพิ่มตอนโผล่ ("ควบแน่น")',
   thesis:'กระจกแบบที่ Windows 11 ใช้เอง ทำให้ละเอียดที่สุด: แคปซูลบาง สีควัน ขอบแสงจากบนซ้าย ปุ่มเป็นเงาจาง ๆ ไม่สร้างภาษาใหม่ ผู้ใช้รู้สึกว่าเป็นแอปของระบบ',
   chips:[['พื้น','#18181B'],['กระจก','rgb(26 26 30/.72)'],['ขอบแสง','rgb(255 255 255/.2)'],['ตัวอักษร','#E6E3DC'],['รอง','#9C9991'],['เหลือง','#FFC93C'],['กำลังอัด','#FF7A66']],
   how:{record:'เปลี่ยนแถบเป็น popup ที่ไม่ใช่ layered แล้วขอ Acrylic จาก DWM (DWMSBT_TRANSIENTWINDOW) + มุมโค้งของ Windows 11; สีควันและขอบแสงวาดด้วย D2D',
        capture:'วาดใน overlay ด้วย D2D: เบลอภาพหน้าจอที่ค้างอยู่ใต้แถบ (Gaussian blur effect) แล้วทับสีควัน ไม่ต้องพึ่ง DWM',
        settings:'egui บน DX11: หน้าต่างใช้ Mica (DWMSBT_MAINWINDOW) ล้างพื้นเป็นโปร่ง; การ์ดเนื้อหาทึบ ไม่มีปุ่มบันทึก',
        editor:'หน้าต่าง Mica; แถบเครื่องมือลอยเบลอภาพบนผ้าใบด้วย shader ใน DX11 ของ Editor เอง (เบลอใหม่เฉพาะตอนภาพเปลี่ยน)'}},
  {id:'b', name:'ช่องมองภาพ', en:'Viewfinder', nav:'tabs', navName:'แท็บด้านบน (โครงเดิม จัดกลุ่มใหม่)',
   cat:'เครื่องมือเลนส์กล้อง ต่อจาก crop mark ของ A2', sig:'มุม crop mark สีเหลืองบนกระจกทุกชิ้น', motion:'แทบไม่ขยับ: มุมเหลืองกระโดดไปที่ปุ่มที่ชี้ ไม่มี fade',
   thesis:'แอปจับภาพควรดูเหมือนช่องมองภาพของกล้อง: กระจกใสที่สุดเพื่อให้เห็นงานข้างหลัง ป้ายทุกอันอยู่บนแผ่นทึบเล็ก มุมเหลืองแบบกรอบเลือกของ A2 อยู่ทุกชิ้น มุมเหลี่ยม ปฏิเสธแคปซูลมนแบบทั่วไป',
   chips:[['พื้น','#18181B'],['กระจก','rgb(18 18 20/.38)'],['แผ่นป้าย','rgb(12 12 14/.74)'],['ตัวอักษร','#E6E3DC'],['รอง','#9C9991'],['เหลือง','#FFC93C'],['กำลังอัด','#FF7A66']],
   how:{record:'แบบเดียวกับ A แต่ทับสีบางกว่าและเบลอน้อย; แผ่นป้ายทึบและมุมเหลืองวาดด้วย D2D ทำให้อ่านได้แม้กระจกใส',
        capture:'D2D: เบลอน้อย (10 px) ให้เห็นภาพข้างหลังชัด; มุมเหลืองใช้โค้ดเดียวกับกรอบเลือกพื้นที่',
        settings:'egui + Mica; คงแท็บด้านบนตามโครงเดิม (แก้โค้ดน้อยสุด) แต่จัดหมวดใหม่ แท็บที่เลือกมีมุมเหลือง',
        editor:'Mica; แถบเครื่องมือเป็นกระจกใสบนผ้าใบ ปุ่มอยู่บนแผ่นทึบ มุมเหลืองบอกเครื่องมือที่เลือก'}},
  {id:'c', name:'กระจกฝ้า', en:'Frosted slab', nav:'search', navName:'หน้าเดียวเลื่อนยาว + ช่องค้นหา',
   cat:'วัตถุหนาจับต้องได้ (แผงคอนโซล)', sig:'แผ่นกระจกหนาขอบนูน กับปุ่มคีย์นูนทึบ', motion:'กดแล้วปุ่มยุบลง 1 px แบบคีย์บอร์ด ไม่มีภาพเคลื่อนไหวอื่น',
   thesis:'กระจกหนาแบบพ่นทราย: เห็นสีข้างหลังแค่เป็นแสงเรือง อ่านง่ายที่สุดบนทุกพื้น ปุ่มเป็นคีย์นูนทึบเหมือนแผงคอนโซล เมื่อ Windows ปิดความโปร่งใสแทบไม่ต่างจากเดิม ปฏิเสธความใสที่แลกกับการอ่าน',
   chips:[['พื้น','#18181B'],['กระจก','rgb(44 44 49/.86)'],['ปุ่มนูน','#3A3A40'],['ตัวอักษร','#E6E3DC'],['รอง','#9C9991'],['เหลือง','#FFC93C'],['กำลังอัด','#FF7A66']],
   how:{record:'ทับสีเกือบทึบ จึงยังทำได้ด้วย layered window เดิม + Acrylic ของ DWM หรือไม่มีก็ได้; ปุ่มนูนวาดด้วย GDI/D2D',
        capture:'D2D เบลอหนัก 36 px + ขอบนูนบนล่าง; ใต้แถบเป็นแค่สีเรือง',
        settings:'egui + Mica; หน้าเดียวเลื่อนยาว ช่องค้นหากรองแถวตามคำ สารบัญซ้ายพาไปหมวด',
        editor:'Mica; แถบเครื่องมือเป็นแผ่นหนา ปุ่มคีย์นูน เหมือนแถบจับภาพ'}}
];

const SEC = [['capture','จับภาพ','region'],['record','อัดจอ','rec'],['files','ไฟล์และการบันทึก','folder'],['keys','ปุ่มลัด','keys'],['general','ทั่วไป','gear'],['about','เกี่ยวกับ','info']];
const MAP = {
  capture:[['bar-pos','ตำแหน่งแถบ บนหรือล่าง'],['bar-apps','จำนวนแอปบนแถบ'],['bar-merge','รวมปุ่มจอเป็นปุ่มเดียว'],['bar-hint','คำแนะนำสั้น ๆ ใต้แถบ'],['bar-dim','จางลงจนกว่าจะชี้'],['bar-anim','ภาพเคลื่อนไหวเล็ก ๆ'],
    ['pinned-apps','แอปที่ปักหมุด','เดิมอยู่ 2 ที่'],['borderless','ไม่ให้ Windows ใส่ขอบเหลืองตอนจับภาพหน้าต่าง','ชื่อเดิมเป็นศัพท์เทคนิค'],['frame-default','กรอบภาพเริ่มต้น','เดิมอยู่ 3 ที่; ใน Editor เหลือ "กรอบของภาพนี้"']],
  record:[['mp4-size','ขนาดวิดีโอ MP4','ใหม่'],['mp4-fps','fps ของ MP4','ใหม่'],['gif-size','ขนาด GIF','ใหม่'],['gif-fps','fps ของ GIF','ใหม่'],['clips-folder','โฟลเดอร์คลิป','ใหม่: เดิมคลิปไปลงโฟลเดอร์ภาพแม้ปิดบันทึกอัตโนมัติ'],
    ['audio-system','อัดเสียงคอมตั้งแต่เริ่ม','เดิมต้องคลิกขวาบนแถบ'],['audio-mic','อัดไมค์ตั้งแต่เริ่ม','เดิมต้องคลิกขวาบนแถบ'],['countdown','นับถอยหลังก่อนอัด'],['toast-click','คลิกแจ้งเตือนแล้วเปิดอะไร','เดิมเปิด Explorer เสมอ']],
  files:[['autosave','บันทึกภาพอัตโนมัติ'],['autosave-folder','โฟลเดอร์ภาพ','เดิมอยู่ 2 ที่'],['editor-width','ความหนาเส้นเริ่มต้นใน Editor'],['editor-palette','จานสีใน Editor'],['>','โฟลเดอร์คลิป อยู่ที่ อัดจอ']],
  keys:[['replace-prtsc','ให้ปุ่ม PrintScreen เปิด SnaprKaps','เดิมอยู่ 2 ที่'],['>','ต้องเปิดพร้อม Windows ตั้งที่ ทั่วไป'],['keys-system','ปุ่มลัดทั้งเครื่อง'],['keys-bar','ปุ่มลัดบนแถบเลือกโหมด'],['keys-editor','ปุ่มลัดใน Editor'],['keys-reset','คืนค่าปุ่มลัดทั้งหมด']],
  general:[['startup','เปิด SnaprKaps พร้อม Windows','เดิมอยู่ 3 ที่'],['startup-page','เปิดหน้า Startup ของ Windows'],['>','ความโปร่งใส ตาม Windows อัตโนมัติ ไม่มีสวิตช์']],
  about:[['version','รุ่น และคัดลอกข้อมูลรุ่น'],['privacy','ความเป็นส่วนตัว ออฟไลน์ 100%'],['report','แจ้งปัญหา'],['licences','สัญญาอนุญาตโอเพนซอร์ส']]
};

const cm = d => d.id === 'b' ? '<i class="cm a"></i><i class="cm b"></i><i class="cm c"></i><i class="cm d"></i>' : '';
const G = (d, cls, style, inner) => `<div class="glass ${cls}" style="${style}">${inner}${cm(d)}</div>`;
const btn = (ic, t, x = '') => `<button type="button" class="btn ${t ? '' : 'icon'} ${x}"${t ? '' : ` aria-label="${ic}"`}>${ic ? I(ic) : ''}${t ? `<span>${t}</span>` : ''}</button>`;
const seg = (items, on) => `<span class="seg">${items.map(([ic, t], k) => btn(ic, t, k === on ? 'sel' : '')).join('')}</span>`;
const sep = '<i class="sep"></i>';
const meter = '<span class="meter">' + [6, 11, 15, 9, 13, 7, 4].map(h => `<span style="height:${h}px"></span>`).join('') + '</span>';
const cx = (top, w) => `left:${(960 - w) / 2}px;top:${top}px;width:${w}px`;

function backdrop(kind) {
  if (kind === 'white') return `<div class="bd bd-white"><b>สรุปยอดขายไตรมาส 3</b><div class="cols2"><p>ยอดขายรวมเพิ่มขึ้นจากไตรมาสก่อน สินค้ากลุ่มอุปกรณ์สำนักงานโตเร็วที่สุด ส่วนกลุ่มของใช้ในบ้านทรงตัว ทีมขายภาคเหนือปิดดีลใหญ่สองรายในเดือนสิงหาคม และลูกค้าใหม่ส่วนใหญ่มาจากช่องทางออนไลน์ ค่าขนส่งต่อชิ้นลดลงหลังเปลี่ยนผู้ให้บริการ</p><p>ไตรมาสหน้าจะเน้นสินค้าคงคลังที่ค้างนาน และทดลองโปรโมชันแบบชุด ฝ่ายบัญชีขอให้ส่งตัวเลขจริงภายในวันที่ 5 ของเดือน</p></div><table><tr><td>อุปกรณ์สำนักงาน</td><td>1,284,500</td></tr><tr><td>ของใช้ในบ้าน</td><td>842,120</td></tr><tr><td>ของเล่นและเกม</td><td>311,900</td></tr><tr><td>รวม</td><td>2,438,520</td></tr></table></div>`;
  if (kind === 'code') return `<div class="bd bd-code"><span class="c">// ตัวอย่างโค้ด ไม่ใช่ไฟล์จริงของโปรเจกต์</span>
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

const setupBar = (d, top) => G(d, 'gm bar', cx(top, 668), btn('region', 'เปลี่ยนพื้นที่') + sep + seg([['', 'MP4'], ['', 'GIF']], 0) + btn('', '1080p · 30 fps') + btn('chev', '') + sep + btn('spk', 'เสียงคอม', 'on') + btn('mic', 'ไมค์', 'off') + sep + `<button type="button" class="btn pri"><i class="dot"></i><span>เริ่มอัด</span></button>` + btn('x', ''));
const liveBar = (d, style) => G(d, 'gm bar live', style, `<span class="time"><i class="dot" style="display:inline-block;margin-right:8px"></i>00:12.4</span>` + meter + sep + btn('pause', '') + btn('pen', 'วาด') + btn('mic', '') + sep + `<button type="button" class="btn pri">${I('stop')}<span>หยุดและบันทึก</span></button>` + btn('trash', ''));
const sel = (x, y, w, h, dim) => `<div class="selr ${dim ? 'dim' : ''}" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px"><i class="cmk tl"></i><i class="cmk tr"></i><i class="cmk bl"></i><i class="cmk br"></i></div>`;
const apps = [['C', '#5BA3F5', '#0E1A2B'], ['F', '#F2C14E', '#2A1E05'], ['N', '#7FD18B', '#0D2412']].map(([l, bg, fg]) => `<span class="app" style="background:${bg};color:${fg}">${l}</span>`).join('');
const toolbar = (d, style) => G(d, 'gm bar', style, seg([['region', 'พื้นที่'], ['window', 'หน้าต่าง'], ['full', 'ทั้งจอ']], 0) + sep + apps + sep + seg([['monitor', 'จอ 1'], ['', 'จอ 2']], 0) + sep + btn('rec', 'อัดจอ') + btn('ocr', 'ข้อความ') + btn('x', ''));
const sizeChip = (d, style, t) => G(d, 'gs chipg', style, `<span>${t}</span>`);

function boardRecord(d, bd) {
  return backdrop(bd) + sel(120, 34, 720, 330) + `<span class="tag" style="left:20px;top:400px">ก่อนอัด</span><span class="tag" style="left:20px;top:470px">กำลังอัด</span>` + setupBar(d, 388) + liveBar(d, cx(458, 520));
}
function boardCapture(d, bd) {
  return backdrop(bd) + sel(250, 70, 460, 270, true) + sizeChip(d, 'left:250px;top:32px', '460 × 270') + toolbar(d, cx(360, 760)) +
    G(d, 'gs chipg', cx(424, 330), `<span><b class="kc">Enter</b> จับภาพ</span><span><b class="kc">Esc</b> ยกเลิก</span><span><b class="kc">Space</b> ย้าย</span>`);
}

const selc = t => `<span class="sel2">${t}${I('chev', 14)}</span>`;
const tg = on => `<span class="tg ${on ? 'on' : ''}" role="img" aria-label="${on ? 'เปิด' : 'ปิด'}"></span>`;
const sg = (items, on) => `<span class="seg">${items.map((t, k) => `<button type="button" class="btn ${k === on ? 'sel' : ''}"><span>${t}</span></button>`).join('')}</span>`;
const row = (id, lb, sub, ctl) => `<div class="row" data-setting="${id}"><span class="lb">${lb}${sub ? `<small>${sub}</small>` : ''}</span>${ctl}</div>`;
const grp = (h, rows) => `<div class="grp content"><h4>${h}</h4>${rows}</div>`;
const recordPane = () => `<h2>อัดจอ</h2>` +
  grp('วิดีโอ MP4', row('mp4-size', 'ขนาด', 'แนะนำ 1080p สำหรับเครื่องนี้', selc('1080p')) + row('mp4-fps', 'เฟรมต่อวินาที', '', sg(['30', '60'], 0))) +
  grp('GIF', row('gif-size', 'ขนาด', 'GIF ยาวได้ไม่เกิน 60 วินาที', selc('720p')) + row('gif-fps', 'เฟรมต่อวินาที', '', sg(['10', '15', '20'], 1))) +
  grp('เสียงและไฟล์', row('audio-system', 'อัดเสียงคอมตั้งแต่เริ่ม', 'ลำโพงเริ่มต้นของ Windows', tg(true)) + row('audio-mic', 'อัดไมค์ตั้งแต่เริ่ม', 'ไมค์เริ่มต้นของ Windows', tg(false)) +
    row('clips-folder', 'โฟลเดอร์คลิป', 'แยกจากโฟลเดอร์ภาพ ใช้แม้ปิดบันทึกอัตโนมัติ', `<span class="path">Videos\\SnaprKaps</span><span class="sel2">${I('folder', 14)}เปลี่ยน</span>`)) +
  grp('ก่อนและหลังอัด', row('countdown', 'นับถอยหลังก่อนอัด', '', sg(['ปิด', '3 วิ', '5 วิ'], 1)) + row('toast-click', 'คลิกแจ้งเตือนเมื่ออัดเสร็จ', '', selc('เปิดคลิปด้วยโปรแกรมเล่น')));
const foot = '<div class="foot"><i class="okd"></i>เปลี่ยนแล้วมีผลทันที · เขียนลง settings.toml แล้ว 14:32</div>';
const winBar = t => `<div class="tbar">${t}<span class="wb"><span>${I('min', 14)}</span><span>${I('max', 14)}</span><span>${I('x', 14)}</span></span></div>`;

function boardSettings(d, bd) {
  let body;
  if (d.nav === 'sidebar') {
    body = `<div class="wbody"><nav class="nav" data-nav="sidebar">${SEC.map(([k, t, ic]) => `<a href="#" class="${k === 'record' ? 'act' : ''}">${I(ic)}${t}</a>`).join('')}</nav><div class="pane">${recordPane()}</div></div>`;
  } else if (d.nav === 'tabs') {
    body = `<nav class="tabs" data-nav="tabs">${SEC.map(([k, t]) => `<a href="#" class="${k === 'record' ? 'act' : ''}">${t}</a>`).join('')}</nav><div class="wbody"><div class="pane">${recordPane()}</div></div>`;
  } else {
    body = `<div class="srch content" data-nav="search">${I('search')}<span>ค้นหาการตั้งค่า เช่น fps หรือ โฟลเดอร์</span></div><div class="wbody"><nav class="idx">${SEC.map(([k, t]) => `<a href="#" class="${k === 'record' ? 'act' : ''}">${t}</a>`).join('')}</nav><div class="pane"><div>${grp('หลังจับภาพ', row('frame-default', 'กรอบภาพเริ่มต้น', 'มุมโค้ง · เงา · ระยะรอบภาพ 24 px', selc('เปิด')))}</div>${recordPane()}</div></div>`;
  }
  return backdrop(bd) + `<div class="win mica" data-scope="settings-${d.id}" style="left:60px;top:28px;width:840px;height:844px">${winBar('ตั้งค่า SnaprKaps')}${body}${foot}</div>`;
}

function boardEditor(d, bd) {
  const tools = [['sel', 'เลือก'], ['arrow', 'ลูกศร'], ['rect', 'กรอบ'], ['pen', 'ปากกา'], ['hl', 'ไฮไลต์'], ['text', 'ข้อความ'], ['step', 'ลำดับ'], ['blur', 'เบลอ']];
  const thumbs = ['#c9d6e8', '#e9dcc4', '#2c3440', '#f3f3f3', '#5a7a5f', '#d8c7e6', '#3b2f2a', '#e6e2d6'].map((c, k) => `<div class="th content"><i style="background:${c}"></i><span>${k < 3 ? 'วันนี้' : 'เมื่อวาน'} ${14 - k}:0${k}</span></div>`).join('');
  return backdrop(bd) +
    `<div class="win mica" style="left:20px;top:20px;width:610px;height:500px">${winBar('Editor · ภาพ 14:32')}<div class="canvas content">
      <div class="shot"><b>ใบเสนอราคา</b>รายการที่ 1 ชุดโต๊ะประชุม 2 ชุด<br>รายการที่ 2 เก้าอี้สำนักงาน 12 ตัว<br>ส่งของภายใน 14 วันหลังยืนยัน<br>ราคานี้รวมภาษีมูลค่าเพิ่มแล้ว
        <i class="anno" style="left:14px;top:40px;width:250px;height:28px"></i><i class="stepn" style="left:270px;top:42px">1</i></div>
      ${G(d, 'gm bar', 'left:50%;top:12px;transform:translateX(-50%)', tools.map(([ic, t], k) => k === 1 ? btn(ic, t, 'sel on') : btn(ic, '')).join(''))}
      ${G(d, 'gm bar', 'left:50%;bottom:12px;transform:translateX(-50%)', `<button type="button" class="btn pri">${I('copy')}<span>คัดลอก</span></button>` + btn('save', 'บันทึกเป็นไฟล์') + btn('frame', 'กรอบ') + btn('ocr', 'ข้อความ'))}
    </div></div>` +
    `<div class="win mica" style="left:650px;top:20px;width:290px;height:500px">${winBar('คลังภาพ')}<div class="lib content"><div class="thumbs" style="padding-top:60px">${thumbs}</div>
      ${G(d, 'gm bar', 'left:8px;right:8px;top:8px', `${btn('search', 'ค้นหาภาพ')}<span style="flex:1"></span>${seg([['', 'ภาพ'], ['', 'คลิป']], 0)}`)}</div></div>`;
}

function boardContrast(d) {
  const off = {white: '0px,0px', code: '0px,-10px', photo: '-380px,-150px'};
  return ['white', 'code', 'photo'].map((k, i) => `<div style="position:absolute;left:${16 + i * 314}px;top:16px;width:298px;height:268px;overflow:hidden;border-radius:6px">
    <div style="position:absolute;width:960px;height:540px;transform:translate(${off[k]})">${backdrop(k)}</div>
    ${G(d, 'gm bar live', 'left:12px;top:22px', `<span class="time"><i class="dot" style="display:inline-block;margin-right:8px"></i>00:12.4</span>${btn('pause', '')}<button type="button" class="btn pri">${I('stop')}<span>หยุด</span></button>`)}
    ${G(d, 'gm bar', 'left:12px;top:96px', seg([['region', 'พื้นที่'], ['window', 'หน้าต่าง'], ['full', 'ทั้งจอ']], 0))}
    ${sizeChip(d, 'left:12px;top:170px', '1052 × 720')}
    <span class="tag" style="left:12px;bottom:10px">${{white: 'เอกสารขาว', code: 'โค้ดมืด', photo: 'รูปสี'}[k]}</span></div>`).join('');
}

const BOARDS = [['record', 'แถบอัดจอ: ก่อนอัดและกำลังอัด', boardRecord, ''], ['capture', 'แถบเครื่องมือจับภาพบนพื้นที่ที่เลือก', boardCapture, ''],
  ['settings', 'หน้าต่างตั้งค่า: หมวดอัดจอ', boardSettings, 'tall'], ['editor', 'Editor และคลังภาพ', boardEditor, ''], ['contrast', 'ทดสอบอ่านง่าย: พื้นขาว มืด และรูปสี', boardContrast, 'short']];
const HOW_CONTRAST = 'ตรวจอัตโนมัติ: ตัวอักษรบนกระจก ≥ 4.5:1 และไอคอน ≥ 3:1 แม้ข้างหลังเป็นขาวล้วนหรือดำล้วน';

function mapHTML() {
  return `<section class="map" id="map" data-scope="map"><h2>โครงหน้าตั้งค่าใหม่ (เหมือนกันทุกทิศทาง)</h2>
  <p>จัดตามงานที่ทำ ทุกค่ามีที่อยู่ที่เดียว ที่อื่นมีแค่ลิงก์ไปหา เปลี่ยนแล้วมีผลทันที ไม่มีปุ่มบันทึกหรือยกเลิก สีเหลืองคือของที่ย้ายมาหรือของใหม่</p>
  <div class="cols">${SEC.map(([k, t, ic]) => `<div class="col" data-section="${k}"><h3>${I(ic)}${t}</h3><ul>${MAP[k].map(([id, lb, note]) => id === '>' ? `<li class="link">${lb}</li>` : `<li data-setting="${id}">${lb}${note ? `<small class="mv">${note}</small>` : ''}</li>`).join('')}</ul></div>`).join('')}</div></section>`;
}

function dirHTML(d, bd) {
  return `<section class="dir dir-${d.id}" id="dir-${d.id}" data-direction="${d.id}" data-nav-model="${d.nav}">
  <div class="dh"><span class="letter">${d.id.toUpperCase()}</span><h2>${d.name}<span class="en">${d.en}</span></h2><p class="thesis">${d.thesis}</p></div>
  <div class="facts"><span>แนว <b>${d.cat}</b></span><span>วัตถุประจำตัว <b>${d.sig}</b></span><span>หน้าตั้งค่า <b>${d.navName}</b></span><span>การเคลื่อนไหว <b>${d.motion}</b></span><span>ฟอนต์ <b>Segoe UI Variable · Leelawadee UI · Cascadia Mono</b></span>
  <span class="chips">${d.chips.map(([n, c]) => `<span class="chip"><i style="background:${c}"></i>${n}</span>`).join('')}</span></div>
  <div class="boards">${BOARDS.map(([k, t, fn, sz]) => `<figure class="board" data-board="${k}" style="margin:0"><h3>${t}</h3><div class="fit"><div class="stage ${sz}" data-bd-host="${k !== 'contrast'}">${fn(d, bd)}</div></div><p class="how">${k === 'contrast' ? HOW_CONTRAST : 'ทำในแอป: ' + d.how[k]}</p></figure>`).join('')}</div></section>`;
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
