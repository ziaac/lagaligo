# Known limits of the orthography engine

These are limits that were found and are accepted for now. They are not hidden and not fixed yet.

## Two choices at once are not covered by the alternatives (found in Task 4, 2026-11-30)

`encode` returns the Lontara of the best-supported choice for every run and every vowel. It also lists alternatives, but each alternative changes only one choice at a time. When the stored Lontara needs two or more non-best choices together, it is neither the result nor one alternative.

Example: `tâttá` is stored as ᨈᨛᨈᨛ. In the data both vowels `â` and `á` are written with the sign ae in this reading. The engine returns ᨈᨈ (both vowels as the sign a, the best-supported choice for each). Changing only one vowel to ae gives ᨈᨛᨈ or ᨈᨈᨛ, so ᨈᨛᨈᨛ is not offered.

Measured on 13,994 agree readings with Latin confidence high: 71 readings (0.5 percent) match neither the result nor an alternative. 17 of them have a different number of syllables in Latin and in the stored Lontara. 54 have the same number of syllables, and many of those need two choices at once.

Decision of the owner (2026-11-30): record this as a known limit and do not fix it now.

Note for decoding (Lontara to Latin): the candidates are checked against all combinations of choices, so this limit does not hide a candidate there. A candidate may re-encode to the input only through alternatives. It is then marked `via_alternative`.

## The table is derived from the data it is measured on

Every match rate of the engine against the lexicon is measured on the same readings that the Mapping table was derived from. It shows consistency with the data, not accuracy on unseen words. The Lontara in the lexicon is the agreement of vision models and has not been audited by a person.

## Spelling variants of vowels are folded to one form

A candidate is written in one normalized spelling per vowel sign: the most frequent Matthes spelling of that sign in the data (for example `ê` for the sign e, `oe` for the sign u). Other Matthes spellings of the same sign are not listed as separate candidates. They are the same reading.

## Words that begin with a prenasalized letter

No agree reading in the lexicon begins with the letters MPA, NGKA, NRA or NYCA. The table has no word-initial rule for them, so a Lontara word that begins with one of them is out of scope. This says that the data has no example, not that such words cannot exist.

## Decoding: variable vowel spellings are not generated (found in Task 5, 2026-11-30)

`decode` writes each vowel sign with one spelling: the most frequent Matthes spelling of that sign. The table also has rare outcomes where a spelling that is usually another sign stands for this sign (for example `â` is usually the sign a, but is the sign ae in 6.9 percent of its uses). A candidate that needs such a spelling is not generated. It appears only if the lexicon supplies it as evidence, because evidence is checked in the forward direction and added when it passes.

Measured on the 13,994 agree readings with Latin confidence high, comparing the stored Latin with the candidates of its stored Lontara, without evidence:

| Result | Readings |
|---|---|
| The stored Latin has no normalized form (a piece without a rule), so it cannot be compared | 89 |
| Rank 1 | 7,528 |
| Rank 2 to 3 | 3,804 |
| Rank 4 to 10 | 1,890 |
| Rank 11 to 50 | 100 |
| Not among the candidates | 583 |

Of the 583: 538 are valid readings that are not generated (the variable vowel spelling above), 1 was cut by the cap of 50, and 44 are pairs where the stored Latin and the stored Lontara are not consistent under the table (data that does not match its own reading).

Decision of the owner (2026-11-30): record as a known limit, do not fix now.

## Decoding: without evidence the order is a fixed rule, not a likelihood

The ranking key is more evidence strength, then fewer inserted consonants, then the Latin string. Without evidence, the key puts the reading with no inserted consonant first. Real words often have a geminate or a final `ng`, so rank 1 holds for 54.1 percent of the comparable readings above, and rank 1 to 3 for 81.5 percent. The lexicon evidence is what lifts the right reading. The order is never shown as a probability.

The number of candidates per word (all readings, before the cap): median 4, 90th percentile 12, maximum 648. 27 of 13,994 words have more than the cap of 50.

These numbers are measured on the readings the table was derived from. They are consistency with the data, not accuracy on unseen words.

## The limits panel moved to the Disclaimer page (2026-11-30)

The owner asked that the translator page stays short and that all long explanations are on one page. The panel "What this tool does not claim" was removed from the translator page. Its statements are on the Disclaimer page (`/:lang/disclaimer`) with the same wording, linked from the footer of every page and from the translator toolbar. Each result on the translator still shows its tier badge, its reasons, and the statement when the order is only the fixed rule. The engine spec requirements 4.10, 6.5 and 6.6 were amended to say so.
