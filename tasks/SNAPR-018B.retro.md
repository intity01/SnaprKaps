# SNAPR-018B retro

| What went wrong | Real cause | Caught by | Fix |
|---|---|---|---|
| Opening the Editor tab would have rounded a hand-written line width (2.55 to 3) | `fixed_decimals` on an egui slider rounds the value it holds, not only the text | Reading the code again after every test had passed | Round only what the user sets; test `looking_at_the_tab_changes_no_setting` |
| A duplicate shortcut named itself ("Region: Duplicates Region") | The message was written for one side of the pair and shown on both | Picture of the tab with a conflict in it | The other side names the right key; test for the fold |
| The bar preview ran out of its picture with 6 apps and 3 screens | Spacing was measured only at the default settings | Test with the largest bar | Smaller gaps above 15 buttons |
| The Library's button still says "Files" | `library_cards.rs` was left out of the allowed paths, though it names the tab | Searching for the old tab name | Asked the owner; a rename needs that search before the contract is written |
| Recording a key went on after leaving Shortcuts and held back saving | Nothing ended it on a tab change; older than this task | Independent check | `stop_listening` on every other tab, with a test |
| The owner's hand test showed a white window | The loop compares a time it noted with a later `Instant::now()`; only a slow (debug) build always loses. Nothing here had shown a real window, only offscreen pictures | Owner; then the stuck thread's stack read with cdb | Windows with news answer with a time already past, with a test; hand tests get a release build |
| The test for the white window could pass with the bug in place | It compared two clock readings that may be equal | Independent check, round 3 | The test waits 2 ms between them; the bug was put back once to see it fail |

Proposals: a contract that renames something should list every file that holds the old name. Any
settings page drawn with sliders needs a test that looking at it changes no setting.
