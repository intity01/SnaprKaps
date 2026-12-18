# SNAPR-019 decision log

## 2026-12-18 Base branch
- This worktree started at `main` (d37baf0), which has no OCR code. The OCR code lives on the
  SNAPR-016..018 line. The branch was moved (before any commit) to `b68a518`, the common base of
  `claude/wonderful-jemison-b950ba` (018A) and `claude/upbeat-northcutt-d3298f` (018B). The OCR
  files are identical on both, so this work merges into either. Only `crates/snaprkaps-core/src/lib.rs`
  (two added lines on 018A) and `CHANGELOG.md` may need a trivial merge.

## 2026-12-18 Owner answers (from the starting session and the contract question)
- Paragraphs are joined and separated by one blank line (`\n\n`).
- Several columns: the left column to the end, then the right.
- Each list item on its own line (`\n`), a wrapped item joined back into one line.
- A word broken with a hyphen at a line end keeps the hyphen and gets no space (`infor-mation`),
  so real compounds (`self-aware`) stay right.

## 2026-12-18 Where the code lives
- WinRT reading stays in `crates/snaprkaps-editor/src/ocr.rs` (`read_words`, language tag from
  `OcrEngine.RecognizerLanguage().LanguageTag()`). The layout is pure, in `snaprkaps-core`
  (`ocr_layout.rs` columns, `ocr_blocks.rs` paragraphs and items, `ocr_text.rs` script and marker
  rules), so tests run on made-up word boxes. No new dependency or windows feature.
- Word text is rebuilt from `Words()` rather than `OcrLine.Text()`, so Japanese lines (which the
  engine reports with a space between characters) lose those spaces too.

## 2026-12-18 Thresholds (h = line height: the lower median of line box heights)
- Cut an OCR line into pieces at a word gap > 1.2 h (that line's own height). Word gaps are about
  0.3-0.6 h even in justified text; a column gutter is usually 1.5-2 em.
- Column gutter: an empty vertical band >= 1.2 h through all pieces, with at least two lines on each
  side whose median width is >= 4 h. The width rule keeps a table or a form of short cells from being
  read column by column. When a band runs through only some rows (a title over two columns), rows
  that cross it and rows that do not are split into separate blocks, top to bottom, needing at least
  two rows that share the gap.
- Pieces whose boxes overlap by half the smaller height are one row, read left to right.
- New paragraph when the top-to-top pitch exceeds the usual pitch + 0.5 h. The usual pitch is the
  lower quartile of the block's pitches (paragraph gaps are the minority), capped at 1.7 h so a block
  of one-line paragraphs still breaks. Known cost: double-spaced text may break at every line.
- Indent change: the left edge moves by > 0.8 h. Moving left after an indented first line is a
  first-line indent and stays in the paragraph.
- Size change (heading): characters >= 1.3x wider (width per narrow character; CJK counts 2,
  combining marks 0) AND box >= 1.2x taller than the neighbouring line. Box height alone would flag a
  line with no ascenders ("on a menu."); width alone would flag a line of narrow letters. Needs >= 4
  characters on both lines.
- Short line: it stops > 35% of the column width (and > 2 h) before the column's right edge, and the
  line ends a sentence (`. ! ? : 。！？`) or the next line starts with a capital or digit. Ragged-right
  text often stops one long word short; 35% keeps those lines joined.
- List items: first word is a bullet (• · - * ▪ ◦ ● ■ – ‣ ○ ・ ►), a glued bullet (`•Item`), or
  `1.` `1)` `(1)` `a.` `a)` `A)` `ก.` (numbers up to 3 digits; an upper-case letter only with `)`,
  so initials like `J. Smith` are not items). A wrapped line joins the item when its left edge sits
  between the marker and the item text (+0.8 h); later lines must line up with the first wrapped one.
- Spaceless languages: decided from the engine's language tag (ja, zh, yue, th, lo, km, my, bo); in
  those, no space is put where either side is a CJK/kana/Thai/Lao/Khmer/Burmese/Tibetan character,
  so `Windows 11の画面` keeps its Latin space.

## 2026-12-18 Red run
- Tests written first against a stub that did the old join; 12 of 16 failed
  (`tasks/SNAPR-019.red.txt`). The four that passed are one line, empty, the marker rules, and an
  older bar test whose name also starts with `ocr_`; none of them depends on the layout.

## 2026-12-18 Real picture
- `ocr_real_image_paragraphs_and_columns` draws two paragraphs in a left column and one in a right
  column with the system font and runs Windows OCR (en-US here). Output read back: three paragraphs,
  left column first (the engine dropped one full stop, which the test does not check).

## 2026-12-18 DoD run
- All command checks pass except two that do not depend on this change: `check_not_running.py`
  (the owner's own SnaprKaps is running; it was not touched, and the release build here uses this
  worktree's own target folder) and `check_docs.py`, which failed only because the git-ignored
  benchmark evidence files were absent in a fresh worktree. After copying those three files from the
  main checkout it passes (`tasks/SNAPR-019.evidence/check_docs-rerun.txt`).

## 2026-12-18 Blind review round 1 (Sonnet): ACCEPT_WITH_FIXES, four findings, all confirmed in code
1. Short non-prose lines (code, forms, label lists) were joined into one line. Fix: a block is
   prose only if it is at least 8 h wide (about 16 characters) and at least half of the lines that
   another line could join run to the right edge (within the short-line tolerance). Other blocks keep
   one line per line (`\n`), with a blank line only at a larger gap or size change.
2. A settings page (label left, value right) was read as two columns. Fix: the column minimum width
   goes from 4 h to 8 h, and a row made of pieces far apart (> 1.2 h) is kept as one line, never
   joined to its neighbours.
3. Chat bubbles on both sides were read as two columns. Fix: a gutter splits columns only if at least
   two lines on the left share a row with a line on the right; bubbles take turns and never do.
4. Centred text got a blank line between every line. Fix: when both edges move by the same amount in
   opposite directions (centre moves < 0.5 h and < a quarter of the left-edge move), the indent rule
   does not apply. A first-line indent moves only the left edge, so it still starts a paragraph.
- New tests: `ocr_screen_*` in `crates/snaprkaps-core/src/ocr_layout_screen_tests.rs`.
- Known limit kept: a two-line form ("Name: Johnathan Smith" / "Age: 30") where the first line is
  the widest still reads as prose and joins.

## 2026-12-18 Manual run on a real page: two bugs, one engine loss
Reported by the testing session (Edge page: heading, full-width paragraph, two columns, bullet list,
numbered list; editor OCR button on build 69c3d2c).
1. The full-width paragraph's second line, and every list item, came out as its own paragraph.
   Cause (confirmed with the real word boxes, `ocr_page_paragraph_columns_and_lists_in_one_picture`
   failing, `tasks/SNAPR-019.evidence/red-mixed-page.txt`): when a gutter ran through some rows only,
   `split_blocks` cut the page at every change between rows that cross the gutter and rows that do
   not. A short line ("by lunch with half a catch.", "Paint the office door.") does not reach the
   gutter, so every long line was cut away from its neighbours. Fix (new `ocr_columns.rs`): the page
   is cut only around each stretch of columns, from its first to its last row with text on both
   sides of the gutter, plus one-sided rows next to it that are nearer (top to top) to it than to the
   row outside. Everything above and below stays one block, so the paragraph and the lists are laid
   out by `layout_block` as before. Guard test: `ocr_page_longer_left_column_keeps_its_last_line`.
2. "1." came out as ". Meet at the pier at six.". Not our code: Windows OCR (en-US) on the same
   picture returns the line as `.`(91,371,3x2) `Meet` ... - the "1" is dropped by the engine. On the
   same crop scaled 2x the engine returns `1.` correctly. Left as is; scaling small captures up before
   OCR is a possible follow-up (memory and time cost, owner's call).
3. Blank lines between list items came from bug 1; with it fixed, items of one list are separated by
   one line break and the bullet list and the numbered list by a blank line (they are separate lists
   with a larger gap between them).
- 2026-12-18 manual run of 062ef26 by the testing session (not the owner's hand test, item 11 is
  still open): same Edge page, editor OCR button, paste into Notepad. Paragraph, columns and both
  lists came out whole, one line per list item, and "1." was read too. That capture's text was drawn
  a little larger than the failing one, so the dropped "1" likely depends on text size; one data
  point, the 2x upscale question stays with the owner. Files: the session's
  `scratchpad\manual\ocr-clipboard-3.txt` and `36-notepad-fixed.png`.

## 2026-12-18: small pictures are read at twice their size

The open decision is taken (owner: "fix all identified issues"). Pictures of at most 1920x1200 pixels
whose doubled sides fit Windows' limit are doubled before the read. In 27 measured cases (3 colour
pairs, 9 text sizes) doubling always gave fewer wrong characters, for example 130 to 28 at 12 px black
on white. Cost: about 30 ms for a small picture, 123 to 573 ms for a full 1080p one (debug build).
`ocr_reads_small_text_and_list_numbers` fails without the doubling ("piet", "six,").
