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
