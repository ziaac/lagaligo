# Prepared materials

These materials were prepared before the app was built, outside the app tooling. The app reads them as they are. Nothing here is generated at run time. Scripts that produced them are in `scripts/` and the methods and numbers are in `docs/data/`.

## Contents

| Path | What it is | Source and status |
|---|---|---|
| `lexicon/lexicon.jsonl` | 8,598 entries, 18,760 readings: Dutch headword, Latin reading in Matthes's 1874 spelling, Lontara string, EN and ID glosses | Read from the scanned 1874 Matthes dictionary (public domain) by vision models. See "Lexicon status". |
| `lexicon/summary.json` | Counts per status | Generated from the lexicon. |
| `lontara-letters/letters.csv` | 145 rows: 23 consonants x vowel signs, prenasalized letters, final marks, with Unicode code points | Built from the Unicode block U+1A00 to U+1A1F. `validated=no` for the e and acute-e vowel signs and for the name "Tappu"; they have not been checked by a reader of Lontara. |
| `lontara-letters/glyphs/` | 145 PNG glyphs (512 px, transparent) | Rendered with Noto Sans Buginese. These are font shapes, not the shapes of the printed or handwritten originals. |
| `lontara-letters/audio/` | 138 syllable clips (23 consonants x 6 vowels) | Recorded by the project author and split by script; every clip was reviewed by ear. 114 are flagged as clipped (loud peaks), which is audible but not a defect in content. |
| `lontara-letters/audio_manifest.csv` | One row per clip with timing and review fields | Generated. |
| `fonts/noto-sans-buginese/` | Font and licence (SIL OFL 1.1) | Google Noto project. |

## Lexicon status (read this before using it)

Each reading carries statuses copied from the extraction pipeline. They describe how the readings were obtained, not whether they are correct.

- Latin: two models read each entry independently; a third model settled disagreements by majority. `confidence: high` means two models agreed, `low` means no majority was reached (596 readings).
- Lontara: read in a separate pass by two models. `agree` (14,025), `resolved` by a third model (1,158), `resolved_by_latin` by a rule that compares letter counts with the Latin reading (1,035, medium confidence), `unresolved` (158), `one_model` (394), `missing` (1,990, mostly entries whose number of Lontara words differs from the number of Latin readings).
- Agreement between models is not accuracy. Two models can be wrong in the same place. **No human audit has measured accuracy yet.** The app must show these readings as flagged, never as proven.
- The Lontara strings were read from the printed dictionary page by the models and are shown with a font. Whether the models read the glyph shapes or derived them from the visible Latin has not been proven.
- Glosses (`gloss_en`, `gloss_id`) are machine translations of the Dutch headword. They are not definitions of the Bugis word. `gloss_unsure` marks 237 uncertain ones.
- The Latin spelling is Matthes's own (diacritics such as the circumflex, tilde and acute), not modern Bugis spelling. An engine must map it explicitly.

## Not included on purpose

- Manuscript page images and transcriptions: no transcription of any manuscript page exists yet. A demo page needs a reader of Lontara to validate it.
- Books and dictionaries by other authors (the Indonesian translation of NBG 188, the Said 1977 dictionary): third-party material, not part of the app data. If used for private evaluation, they are cited in the README of the repo with their licences.

## Provenance and licences

- Leiden University Libraries, NBG-Boeg 188 and the 1874 dictionary by B. F. Matthes: public domain as stated by the holder at the time of download.
- Noto Sans Buginese: SIL Open Font License 1.1 (`fonts/noto-sans-buginese/OFL.txt`).
- Syllable audio: recorded by the project author.
- Everything derived (lexicon readings, glosses, glyph renders): produced for this project with the models and scripts documented in `docs/data/06-ekstraksi-kamus.md`.
