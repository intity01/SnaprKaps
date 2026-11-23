# ทบทวนเครื่องมือจากบทความ (2026-11-23)

คำถาม: เครื่องมือในบทความช่วย snapr, task-contract, phantom-kit, isolated-agent ได้จริงไหม และ "สมอง" ควรเชื่อมข้าม worktree / บัญชี / session อย่างไร

## 1. หลักฐาน (ดึงจาก GitHub API วันที่ 2026-11-23)

| repo | ดาว | สร้างเมื่อ | push ล่าสุด | license | อายุ |
|---|---:|---|---|---|---|
| obsidianmd/obsidian-skills (ย้ายจาก kepano/) | 53,484 | 2026-01-02 | 2026-11-20 | MIT | 11 เดือน, org ทางการของ Obsidian |
| kepano/kepano-obsidian | 6,262 | 2023-09-12 | 2026-01-09 | MIT | 3 ปี |
| kepano/defuddle | 10,148 | 2025-02-27 | 2026-11-21 | MIT | 21 เดือน, ยังพัฒนาอยู่ |
| libracoder/kiri | 12,397 | 2026-11-02 | 2026-11-22 | Apache-2.0 | **3 สัปดาห์** |
| EL4CTEO/fast-anything | 2,098 | 2026-11-21 | 2026-11-23 | MIT | **2 วัน** |
| H-mmer/pentest-agents | 1,317 | 2026-04-01 | 2026-06-12 | **ไม่มี** | ไม่ได้ push 5 เดือน |
| thaitype/gmem | 13 | 2026-06-07 | 2026-11-23 | MIT | alpha, ผู้เขียนคนเดียว |
| NatthaphongY/corral-lite | 7 | 2026-11-21 | 2026-11-22 | Apache-2.0 | **2 วัน**, ผู้เขียนคนเดียว |

หลักการอ่านตาราง: ดาวคือความนิยม ไม่ใช่ความถูกต้อง repo อายุ 2 วันที่มีดาวหลักพันแปลว่า "เพิ่งไวรัล" ยังไม่ผ่านการใช้งานจริง
สิ่งที่บอกความน่าเชื่อถือได้ดีกว่า: อายุ, การ push ต่อเนื่อง, license, ใครเป็นเจ้าของ, และ **อ่านโค้ดเองแล้วตรงกับที่โฆษณาไหม**

## 2. ผลการตรวจทีละตัว

### corral-lite — ไม่ใช้กับ Rust; Python ใช้ได้แบบมีเงื่อนไข
- ตรวจ source `ast_rules.py` แล้ว: ฝั่ง Python ใช้ `ast` จริง แต่ฝั่ง Rust (RS001/RS002) เป็น **การค้นข้อความ** (`".unwrap("` บรรทัด 549, regex บรรทัด 567) ไม่ได้ parse Rust
  → จะจับ `.unwrap(` ในคอมเมนต์/สตริงผิด และพลาดรูปแบบที่ regex ไม่ครอบ
- clippy ทำสิ่งเดียวกันด้วย AST จริงและอยู่ใน DoD ของ snapr แล้ว: `clippy::unwrap_used`, `expect_used`, `panic`, `if_same_then_else` (ตัวสุดท้ายเปิดอยู่แล้วโดยค่าเริ่มต้น = RS002)
- ข้อเสนอ: เพิ่ม lint ใน `[workspace.lints.clippy]` แทน (ต้องตัดสินนโยบาย `expect` ก่อน — ดูคำถาม E3)
- สคริปต์ Python ใน `tasks/` ของเรา: ถ้าจะใช้ ให้ pin commit hash และอ่านโค้ดทั้งหมด (`ast_rules.py` ยาวเกิน 680 บรรทัด) ก่อน หรือใช้ ruff (`E722`, `S602`, `B006`, `S105`, `S307`) ที่ครอบกฎเดียวกันและผ่านการใช้งานมาหลายปี

### fast-anything — แนวคิดถูก แต่ snapr ไม่ต้องใช้ตัวเครื่องมือ
- snapr เป็น Rust อยู่แล้ว ไม่มีอะไรให้ port
- แนวคิดที่ควรยืม: "บันทึก input/output จริง แล้วเทียบผลก่อน/หลังเปลี่ยน" = golden test
  ใช้กับ `snapr-annotate::export` ได้ทันที: เก็บ hash ของภาพ export จากเอกสารตัวอย่าง ถ้าเปลี่ยน renderer แล้ว hash เปลี่ยนต้องมีคนยืนยัน
- สัญญา SNAPR-002 มีกฎ "C/C++ เพิ่มได้เมื่อ benchmark แสดงว่า Rust ไม่ถึงเป้า" ตรงกับหลัก "แก้เฉพาะ 5% ที่ช้า" อยู่แล้ว

### gmem — แนวคิดดีที่สุดในชุด แต่ยังไม่มีหลักฐานว่าได้ผล
- ผู้เขียนบอกเองว่า "ไม่มีระบบ Eval อะไรทั้งนั้น" — เป็นประสบการณ์คนเดียว ไม่ใช่การพิสูจน์
- ส่วนที่ซ้ำกับ task-contract อยู่แล้ว: retro (`tasks/*.retro.md`), rule-over-prose (`promote_to_rule`), คนอนุมัติก่อนเปลี่ยนกฎ
- ส่วนที่ task-contract ยังไม่มี: (1) learnings ข้ามงานพร้อม `index.md` (2) ขั้น prune/retire ความจำที่ล้าสมัย (3) แยก rules (ห้ามละเมิด) กับ precedents (ทำต่างได้ถ้ามีเหตุผล)
- จุดที่เราทำได้ดีกว่า gmem: `gmem-tidy` ใช้ AI ตรวจความล้าสมัย เราตรวจแบบ **deterministic** ได้ — ทุก path, คำสั่ง, ชื่อฟังก์ชันที่ memory อ้างถึง ต้องยังมีอยู่จริง (สคริปต์เล็ก ๆ ไม่ต้องใช้ AI)

### Claude auto memory ต่างจาก memory ที่เขียนเองใน git อย่างไร
- auto memory = ไฟล์ที่ Claude เขียนเองใน `~/.claude/projects/<path ของโฟลเดอร์>/memory/`
- **หลักฐานจากเครื่องนี้:** `~/.claude/projects/` มีโฟลเดอร์แยกของ LAYRA 8 ชุด (repo หลัก + worktree 6 อัน + `eval-wt`) และ game-none-xex อย่างน้อย 3 ชุด
  → ความจำผูกกับ **path** ไม่ใช่กับโปรเจกต์ worktree แต่ละอันจึงเริ่มจากความจำว่าง ไม่เห็นของกันและกัน
- ไม่ข้ามเครื่อง ไม่ไป session บน cloud และไม่อยู่ใน git จึงไม่มี `git diff` ให้ตรวจ
- สลับบัญชี Claude บนเครื่องเดียวกัน: ไฟล์อยู่ใน user profile ของ Windows ไม่ได้อยู่กับบัญชี จึงน่าจะยังเห็น — **ยังไม่ได้ทดสอบ**
- ตัวแปร `CLAUDE_CODE_DISABLE_AUTO_MEMORY` มาจาก README ของ gmem ยังไม่ได้ตรวจกับเอกสารทางการ
- ไฟล์ใน git (CLAUDE.md, `tasks/*.interview.md`, `docs/`) ไปทุกที่ที่ repo ไป: ทุก worktree, ทุกบัญชี, ทุกเครื่อง, cloud — snapr ทำแบบนี้อยู่แล้วโดยไม่ได้ตั้งชื่อ

### "สมองเชื่อมกัน" ต้องเขียนโปรแกรมไหม
ไม่ต้องเขียนโปรแกรมใหญ่ ต้องการ 3 ชิ้น:
1. **ความรู้ของโปรเจกต์** อยู่ใน repo นั้น (`docs/agent/` หรือ `tasks/LEARNINGS.md` + index) — ไปกับ worktree เอง
2. **ความรู้ข้ามโปรเจกต์** (นิสัยการทำงานของเจ้าของ, กฎทั่วไป) อยู่ใน private git repo หนึ่งอัน ("brain") clone ไว้ที่เดียวต่อเครื่อง
3. **ตัวชี้:** CLAUDE.md ของแต่ละโปรเจกต์บอกว่าให้อ่าน index ไหน (CLAUDE.md ถูกโหลดทุก session อยู่แล้ว จึงไม่ต้องมี hook) — hook SessionStart เพิ่มทีหลังถ้าวัดแล้วพบว่า agent ไม่อ่าน
- memory ของ Claude ใช้ลิงก์ `[[ชื่อ]]` แบบเดียวกับ Obsidian อยู่แล้ว เปิด brain repo เป็น Obsidian vault ได้ทันที เห็นกราฟความเชื่อมโยง และ obsidian-skills (org ทางการ, MIT) ช่วยให้ agent เขียน frontmatter/wikilink ไม่เพี้ยน
- เครื่องมือที่ต้องเขียนจริงมีชิ้นเดียว: สคริปต์ตรวจความล้าสมัย (ข้อ gmem ด้านบน) ใส่เป็นคำสั่งใน task-contract (`tc.py memory-check`)

### defuddle → isolated-agent: เหมาะที่สุดในชุด
- `web_extract` ตอนนี้ต้องระบุ CSS selector ต่อช่อง (ดู `src/server.ts`) งานอ่านบทความ/เอกสารยังต้องใช้ snapshot ทั้งหน้า
- defuddle (MIT, 21 เดือน, push 2 วันก่อน) ตัดเมนู/โฆษณาเหลือ Markdown → โหมด `web_extract {readable: true}` ประหยัด token ได้ วัดได้ด้วย metrics JSONL ที่ isolated-agent มีอยู่แล้ว (token ก่อน/หลัง บน `bench/tasks.json`)

### Kiri → isolated-agent: ยังไม่ใช้
- desktop executor ของ isolated-agent ต้องรันแอป **Windows** (Windows Sandbox / VM + UI Automation) Kiri รัน container **Linux** — ไม่ตรงงาน
- web executor ใช้ Playwright headless + profile แยกอยู่แล้ว ไม่ต้องมี container
- อายุ 3 สัปดาห์ และ README บอกเองว่ายังพัฒนาอยู่

### pentest-agents — ยืมความคิด ห้ามยืมโค้ด
- ไม่มี license = ไม่มีสิทธิ์นำโค้ดไปใช้ และไม่ได้ push 5 เดือน
- ความคิดที่ใช้ได้กับ task-contract-kit: **installer ที่จด manifest ทุกไฟล์ที่ติดตั้ง แล้ว rollback ได้** (kit มี `adapters/` หลายเครื่องมืออยู่แล้ว) และ "validation gate ก่อนรายงาน" ซึ่งตรงกับ verifier แบบ blind ที่เรามีแล้ว

### UI skills 10 ตัว → phantom-kit
- ติดตั้งอยู่แล้ว 8 ตัว: impeccable, taste-skill, hallmark, frontend-design, emil-design-eng, make-interfaces-feel-better, web-design-guidelines, stageshow (ขาด Anti UI Slop ของ Uizze และ UI UX Pro Max; มี vectorlab anti-slop แทน)
- ส่วนใหญ่เขียนสำหรับเว็บ phantom-kit เป็น egui (native) ข้อที่แปลงมาใช้ได้: พื้นที่กด, สถานะ hover/focus, ลำดับ Tab, จังหวะ animation
- ข้อเสนอ: ไม่ติดตั้งเพิ่ม แต่ทำ **checklist ของ phantom-kit** จาก make-interfaces-feel-better + web-design-guidelines แล้วแปลงข้อที่ตรวจด้วยเครื่องได้เป็น test (เช่น ทุกปุ่มสูง ≥ 24 px) — แตะ phantom-kit ไม่ได้ใน SNAPR-002 จึงต้องเป็นงานแยก

## 3. ลำดับที่แนะนำ (ผลต่อแรงงาน)

1. clippy lints ใน snapr (ครึ่งชั่วโมง, แทน corral-lite, deterministic)
2. learnings + index + `memory-check` แบบ deterministic ใน task-contract-kit
3. brain repo ส่วนตัว (private git, เปิดใน Obsidian ได้) + ตัวชี้ใน CLAUDE.md
4. โหมด readable ของ `web_extract` ด้วย defuddle ใน isolated-agent (วัด token ก่อน/หลัง)
5. checklist/test ของ phantom-kit (งานแยก หลัง SNAPR-002)

## 4. วิธีพิสูจน์ว่าระบบความจำใหม่ดีกว่าจริง (แทนความรู้สึก)

วัด 2 สัปดาห์ก่อนและหลังเปลี่ยน บันทึกใน retro ของทุกงาน:
- **ถามซ้ำ:** จำนวนคำถามในการสัมภาษณ์ที่เคยตอบไปแล้วในงานก่อน (ควรเป็น 0)
- **ผิดซ้ำ:** ความผิดพลาดใน retro ที่มีบทเรียนบันทึกไว้แล้ว
- **ความจำเน่า:** จำนวนข้ออ้างใน memory ที่ `memory-check` พบว่าชี้ไป path/คำสั่งที่ไม่มีแล้ว
- **ต้นทุน:** token ที่ใช้อ่าน memory ตอนเริ่ม session
ถ้าตัวเลขไม่ดีขึ้น ไม่ต้องย้ายระบบ
