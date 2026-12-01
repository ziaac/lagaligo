# Draft: Matthes spelling to modern Bugis spelling

Status: used in the UI after the approval of the owner, always flagged. Every rule is flagged: derived from data and convention, not reviewed by a Lontara reader. The UI shows the modern spelling in bold, the Matthes spelling small and muted beside it, and the Matthes spelling alone (no message, a log line in the backend) when a piece has no rule. Table: `codes/engine/data/modern_map.csv`. Code: `codes/engine/src/modern.rs`. Measurement: `codes/engine/tests/modern_edition.rs` (run with `--nocapture`).

## Sources

Our materials hold no spelling notes of Matthes himself (`resources/README.md` only says the spelling is his own). So each rule has one of two sources:

- `matthes_map.csv + convention`: the vowel rules. The symbol is read from `matthes_map.csv`. Its target is the modern spelling of the sign that the symbol gives most often there (a test checks this for every vowel rule). Modern spelling of the signs: a is a, ae (the vowel written with the "ae" sign) is e, e is the acute e (é), i is i, o is o, u is u.
- `convention`: the consonant rules (common modern Bugis and Indonesian spelling of Dutch-based letters).
- `matthes_map.csv fold rule`: two joining marks that are dropped, as the engine fold rule does.

## Rules

| Matthes | Modern | Source | Note |
|---|---|---|---|
| oe, oê, oé, oè, oě, óe, ôe | u | data + convention | One nucleus. Longest match wins, so `oe` is never read as o then e. |
| a, á, à, â, ä, ã, ā, a͠ | a | data + convention | Where a symbol has two outcomes in the data, the majority wins: `a` is ae in 54 of 5539 cases and `â` in 358 of 5175, so a few readings will be wrong. |
| å, å̂, â̊, â̇, ǻ, ȧ, ă | e | data + convention | The sign ae. `å` gives the sign a in 111 of 2292 cases. |
| ê, e, é, ë, ē, ě, ĕ, ė, ế | é | data + convention | The sign e. Plain `e` and `é` also appear for it in Matthes. |
| i, î, í, ï, ī, ĩ, ĭ | i | data + convention | |
| o, ô, ó, ò, ō, ŏ, õ, ố and marked forms | o | data + convention | |
| ñg | ng | convention | |
| tj | c | convention | |
| dj | j | convention | |
| nj | ny | convention | |
| ñ | n | convention | The tilde marks a prenasalized letter. |
| j | y | convention | |
| b d f g h k l m n p r s t u w y | same | none | Copied. Upper case is folded to lower case first. |

Any other character gives an error that names it. Nothing is guessed. The glottal stop (written q in the 2017 edition) is not marked by Matthes, so the table cannot produce it.

## Test against the edition

For each word of `page-001.json` (218): decode the Lontara with the lexicon evidence (built from `lexicon.jsonl` like the backend builds it), take the candidate with the highest evidence strength, convert it, compare with `edition_latin` (case ignored).

| Result | Words |
|---|---|
| Exact match | 54 |
| Differs only by q | 14 |
| The strongest evidence reading differs, another candidate converts to the edition | 39 |
| No candidate converts to the edition | 4 |
| No lexicon evidence, so no comparison | 77 |
| Decode out of scope (word starts with a prenasalized letter, `MPA` or `NRA` or `NYCA`) | 6 |
| Split fragment: `edition_latin` is the whole word, the Lontara is only a piece | 24 |
| Total | 218 |

54 of 218 words match exactly. Of the 111 words that have evidence and a whole Lontara word, 54 match exactly (49%) and 68 match when q is ignored (61%). These numbers are for the page of volume 1 (2026-12-02), which cuts the lines of page 1 again. With the first page file they were 53 of 218, and 53 and 67 of 109.

Causes of the rest:

- Rule wrong: none found by this test. I read every miss that has a strongest reading. Each differs from the edition in the choice of reading, not in how a piece is spelled. This is a reading of 56 cases by one person, not a proof.
- Engine reading differs (39): the lexicon evidence prefers another reading than the one that the edition uses, for example `rônna` against `rônnang` (final ng) or `lô` against `lê`.
- No candidate matches (4): `tangngaq` twice and `tijjang`: the engine does not generate the doubled ng or the doubled j that the edition writes. And `pancéq`, now a whole word across two lines: the strongest reading `panjtjê` converts to `panycé`, not to the `nc` of the edition.
- Words without evidence (77): not compared. The top fixed-rule reading is shown only in the test output.
- Out of scope (6): the engine has no reading for the first letter. Unrelated to this table.

## What the page confirms

Rules that took part in a matching word (strongest reading only, so no rule is confirmed by a candidate chosen after looking at the answer): a to a (58), î to i (28), oe to u (15), ô to o (11), å to e (6), ê to é (5), dj to j (3), tj to c (1). Every other rule has no confirmation from this page. That is not a failure: the engine writes consonant marks folded, so ñg, ñ and the joined marks never reach the table from decode output, and the page has no word with nj or j.

## Limits

- The Lontara of the page was derived from the edition's Latin by rule (`transcription.method`). A match is therefore a consistency check of the table against the edition, not an independent proof.
- One page and one edition spelling. The result says nothing about other manuscripts.
- The modern spelling of the e and ae signs depends on the same unconfirmed vowel signs as the rest of the product, so it stays flagged.
