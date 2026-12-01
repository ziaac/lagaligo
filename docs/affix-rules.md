# Prefix, suffix and clitic finder, and the meaning of a typed Latin word

Status: DRAFT, flagged, in use only for Latin input (the Lontara side comes later). Every rule is a convention: no reader of Lontara reviewed it. Table: `codes/engine/data/affix_map.csv`. Code: `codes/engine/src/lookup.rs`. Measurement: `codes/engine/tests/latin_lookup.rs` (run with `--nocapture`). It follows `docs/modern-spelling.md`.

## What a typed Latin word does

1. The word is looked up in the lexicon in four steps. The first step that finds something wins.
   1. `matthes`: the typed spelling equals the spelling of the dictionary as it stands (case ignored). Example: `lêñroñg`.
   2. `matthes_folded`: both are written in the normalized form of the engine (marks folded).
   3. `modern`: the typed spelling equals the modern spelling of the dictionary reading (the table of `docs/modern-spelling.md`), q ignored.
   4. `modern_loose`: the same with marks removed and e and é taken as the same. Lontara does not tell e from é, and a person who types `manre` means the word that the table writes `anré`.
2. When the whole word has no entry, it is cut by rule: at most one prefix, at most two suffixes or clitics. A stem that has an entry is shown with the cut. When the whole word has an entry, it is not cut.
3. After a prefix that ends in a, the vowel that the prefix took is put back in front of the rest: ma + anre is written manre, so the stem anre is tried too.
4. A stem with at most one vowel group needs a dictionary reading of weight 3 or more (two models agreed, or a third model decided), because short stems match by chance. The number is in the data file (`set-short-stem-min-weight`).
5. q does not count. Matthes does not mark the glottal stop, so no dictionary spelling has a q. A typed q is removed before matching.

## Sources

The forms are the Latin forms of the affixes (loose spelling). The meanings were given by the owner on 2026-12-01 and are shown as "convention". The owner corrects them. Our materials hold no note of Matthes on affixes.

| Kind | Form | Meaning (EN) | Meaning (ID) |
|---|---|---|---|
| prefix | ma- | forms verbs or adjectives | pembentuk kata kerja atau sifat |
| prefix | me- | forms verbs or adjectives (variant of ma-) | pembentuk kata kerja atau sifat (varian ma-) |
| prefix | maq- (written ma-) | forms verbs (to do; to use) | pembentuk kata kerja (melakukan; memakai) |
| prefix | mak- | forms verbs (to do; to use) | pembentuk kata kerja (melakukan; memakai) |
| prefix | pa- | agent or tool (pe-); also cause (memper-) | pelaku atau alat (pe-); juga penyebab (memper-) |
| prefix | ri- | passive (di-) | pasif (di-) |
| prefix | ta- | unintentional (ter-) | tidak sengaja (ter-) |
| prefix | si- | each other; or se- | saling; atau se- |
| prefix | ka- | forms nouns (ke-) | pembentuk kata benda (ke-) |
| prefix | na- | he or she (agent) | dia (pelaku) |
| prefix | u- | I (agent) | saya (pelaku) |
| prefix | mu- | you (agent) | kamu (pelaku) |
| suffix | -i | -i or -kan | -i atau -kan |
| suffix | -eng, -ang | -kan or -an | -kan atau -an |
| clitic | -ka, -kaq (written -ka) | I | saya |
| clitic | -ko | you | kamu |
| clitic | -i | he or she | dia |
| clitic | -ki | you (polite) | Anda (hormat) |
| clitic | -ni | already; or -lah | sudah; atau -lah |
| clitic | -na | his or her (-nya) | -nya |
| clitic | -mu | your (-mu) | -mu |
| clitic | -ku | my (-ku) | -ku |
| clitic | -ta | you or we (polite) | Anda/kita (hormat) |
| clitic | -é | the definite marker (that) | penentu (itu) |

Forms that have the same spelling are one piece in a cut (ma- and maq-, -i of a suffix and -i of a clitic), and the piece lists every meaning. The Lontara forms in the table are drafts for the Lontara finder and are not used yet.

## Mandatory tests (all pass)

- `lêñroñg`, `bôene`, `wårroeñg`, `gâm̃på` (typed Matthes spellings) each find their entries at the level `matthes` (Aal, Aalbes, Aanblazen, Aandruisschen).
- `manre` finds ânre (Spijs, p. 1061) through ma- + anre with the carried vowel, at the level `matthes_folded`.
- `meloka` finds ló (Willen, p. 1110) through me- + lo + -ka.
- `sureq` finds its entry (Brief, p. 942) at the level `modern`, and no dictionary spelling has a q.
- A stem that is one vowel (a, i, u, e, é, o) is never offered, so `ai` is not a + -i and `ua` is not u- + a. A stem that is one vowel with a consonant (`anre`) is still a stem.
- Every split rebuilds the word, never has an empty stem, has at most 1 prefix and 2 tails, and a short stem always has weight 3 or more.
- The four examples of the reader (`manre`, `meloka manre`, `mata`, `lalo`) each have a meaning.

## Measurement on the 218 words of the demo page

Each word is typed as the edition spells it, in lower case (`edition_latin`). Nothing was adjusted to raise a number.

| Result | Words |
|---|---|
| Found as a whole word | 101 |
| of which level `matthes` | 22 |
| of which level `matthes_folded` | 36 |
| of which level `modern` | 38 |
| of which level `modern_loose` | 5 |
| Found only through a stem | 40 |
| Nothing found | 77 |
| Total | 218 |

Of the 218 words, 101 are found as a whole word, 40 only through a stem, and 77 are not found. Before the rule that a stem of one vowel is never offered, the numbers were 42 and 75: `mua` (twice, as mu- + a) and `riuq` (as ri- + u) lost their cut (39 and 78). The page of volume 1 (2026-12-02) cuts the lines of page 1 again: the same 218 words, but a few words are split across lines at other places, which gives 40 and 77.

The q: 50 words of the page have a q in the edition spelling (35 different words; 51 before the new cut of the lines). 31 of them find an entry (20 as a whole word, 11 through a stem). All 31 match only because the q is ignored, because no dictionary spelling has a q. 19 words with a q find nothing.

Words that are found at one level and contradicted at another: for 9 different typed words (`ri`, `to`, `la`, `i`, `o`, `ileq`, `sawé`, `bakké`, `letté`), 29 places on the page, a later level has more entries than the level that won. The first level wins, as the owner asked, so a later level can add entries that are not shown. This is a limit of the order, not a rule.

## What is not proven

- A match is not a meaning of the word in the manuscript. The lexicon is noisy: `ri` has many entries (Aan, Betreffen, Bij, Door ...), `anrê` has 36, many of them about other things. The meaning line shows the first 5 and "see all".
- Doubtful findings that I saw in the list and that nobody who reads Lontara has judged: `patigana` as pa- + tiga + -na (Zien), `natuju` as na- + tuju. A cut is a possibility, not a reading.
- The order of the levels has a known risk: a modern j is a Matthes dj (`baja` is `badja`), but a typed `baja` also equals a Matthes `baja` (with j for y), and the Matthes level wins.
- The finder works on the loose spelling, so a typed Matthes spelling is cut without its marks.
- Nasal changes of a prefix before a stem (mang-, mam-) are not handled.
- The 218 words are one page and one edition spelling. The numbers say nothing about other texts.
- The glosses are machine translations of the Dutch headword. The meaning of an affix is a convention. Both are flagged.
