# SNAPR-019 retro

- **What failed:** the first version joined lines in anything that was not prose (code, label
  lists, settings pages) and read side-by-side labels/values and two-sided chats as columns. It
  also broke centred text at every line.
- **Root cause:** the rules were designed and tested only on prose pages (paragraphs, columns,
  lists). A screenshot tool mostly sees UI, code and chats, and none of those were in the tests.
- **How it was caught:** blind review round 1 (Sonnet) traced the code on paper. The DoD did not
  catch it because every test was prose.
- **Fix:** a prose test per block (width and right-edge share), table rows kept as lines, columns
  needing lines side by side and 8 line heights of width, and a centred-text rule. Six `ocr_screen_*`
  tests pin these cases. Round 2: ACCEPT.
- **Rule:** layout heuristics for screenshots get at least one non-prose test (code, labels, a
  settings page, a chat) before review. This is now a test file (`ocr_layout_screen_tests.rs`), not prose.
- **Also:** a fresh worktree has no git-ignored benchmark evidence, so `check_docs.py` fails there
  until the three JSON files are copied from the main checkout.
- **Still open:** the owner's hand test (two-column page and bulleted list pasted into Word).
