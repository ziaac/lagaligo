# Manuscript viewer measurements

Written by `scripts/measure-viewer.ps1` on 2026-11-30. Page `nbg188-part1-p001` against the local lexicon (8598 entries, 18760 readings), read through the frontend proxy. Nothing here is accuracy. The counts say how the code classified the words of this page.

## Words by marker tier

The marker tier is the lowest of the Engine tier, the cap of the status (`edition_aligned`: at most flagged), and the cap of the legibility.

| Tier | Words |
|---|---|
| `flagged` | 212 |
| `out_of_scope` | 6 |

Total words with a marker: 218. Marks: 0. Counts from the API: proven 0, flagged 212, out of scope 6.

## Words by marker reason

| Reason | Words |
|---|---|
| `edition_aligned` | 188 |
| `engine` | 6 |
| `uncertain_word` | 24 |

## Words by Engine tier (before the caps)

| Engine tier | Words |
|---|---|
| `flagged` | 212 |
| `out_of_scope` | 6 |

## Candidates and evidence

| Item | Value |
|---|---|
| Words decoded | 218 |
| Candidates per word, median | 6 |
| Candidates per word, maximum | 144 |
| Words whose list was cut by the cap of 50 | 1 |
| Words with lexicon evidence for the first order | 117 |
| Words ordered by the fixed rule only | 95 |
| Words without any candidate | 6 |
| Words where the evidence lookup failed | 0 |

Out of scope by the Engine, by reason:

| Reason | Words |
|---|---|
| `no_reading_for_letter` | 6 |

## Split words

24 fragments. 24 have a partner and are decoded as the joined word. Marker tiers of the fragments: flagged 24.

## Time to build the page

Five requests in a row, in milliseconds: 329, 250, 235, 241, 235. Median 241. Nothing is cached, so every request decodes every word with one lexicon query per distinct text.

## What this does not show

- It does not say that a Lontara word is a correct reading of the manuscript. The text is derived from an edition by rule and has not been checked by a reader of Lontara.
- It does not say that a word box sits on the right word. The boxes are shares of the line.
- A candidate count is the number of readings that pass the forward check, not a likelihood.

## Checks of the real page in the app (Task 8, 2026-11-30)

These are observations, not accuracy. There are no true word boxes to compare with.

- Overlay of all boxes on the page image: `powershell -File scripts/shots/overlay-boxes.ps1` writes `scripts/shots/out/overlay-boxes.png` (full size) and `overlay-boxes-half.jpg`. Blue: line box. Orange dashed: word box (all 218 are marked approximate). Magenta: the 24 parts of split words.
- First run (before commit `9162191`), as seen by the agent (not a reader of Lontara): a short stroke of ink stood left of every line box on lines 2 to 22, outside every box, and on several lines (11 to 22 most clearly) the line box reached past the end of the ink on the right. The owner found that the stroke is the first letter of each line.
- The owner fitted the line boxes to the black ink (red and purple marks of Matthes not counted) in commit `9162191` ("Fit manuscript line boxes to the ink"). The validator gives OK, 22 lines, 218 words, image hash unchanged (`b595b29e...`). The commit changed 213 of 218 word boxes and no word text (id, lontara, edition_latin, legibility and split are the same), so the readings and the counts above stay valid.
- Second run (after `9162191`), as seen by the agent:
  - There are 22 line boxes for the 22 rows of ink. Each line box now starts at the first letter of its row and ends at the last ink on the right.
  - Neighbouring line boxes still overlap a little in height (for example lines 3 and 4, and 8 and 9).
  - The word boxes are equal shares of the line. Their edges do not follow visible gaps, because the handwriting has no gaps between words. Whether a box sits on its word can be judged only by a reader of Lontara.
  - The split parts are at the ends and starts of lines, as the file states.
- Every menu, checked in a real browser with `powershell -File scripts/shots/check-menus.ps1`: 218 words opened (run again after `9162191`, same result). 212 show Engine readings and 6 an out-of-scope reason. Every word shows the derived Lontara, the edition Latin exactly as stored with the label "Edition 2017", and the Engine block. The 24 split parts show the readings of the whole word and the line indicator. Escape closes each menu and gives the focus back to the word. 0 problems.
- Zoom at 100 and 200 percent: `scripts/shots/out/viewer-zoom-100.png` and `viewer-zoom-200.png`. The frame scrolls inside itself, the page does not scroll sideways. In the first version a derived Lontara text that was wider than its estimated box was cut at the edge of the box.
- Text on the image (owner decision at the Task 8 gate): the derived Lontara is hidden at first and one switch "Show text" shows it, remembered for the browser session. When shown, the background is more transparent and each text is measured in the browser and made smaller until it fits its box. `powershell -File scripts/shots/viewer-check.ps1`: before the measuring step 172 of 218 texts were wider than their box (the size was only estimated from the code points), after it 0. No text is cut (overflow stays visible). With the text hidden the words stay buttons and a thin dashed box shows on hover and focus.
