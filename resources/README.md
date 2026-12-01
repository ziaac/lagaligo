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
| `manuscript/page-001.jpg` | Scan of the first page of NBG-Boeg 188, volume 1 (scan 10, pencil page number 1), 2717 x 4441 px | Leiden University Libraries, unchanged master JPEG. |
| `manuscript/page-001.json` | 22 lines (title and 21 text lines), 218 words, format version 2 | Text: the published Latin edition of manuscript page [1] (see below), cut into lines in proportion to the ink width of each line. Lontara is derived from that Latin by rule (one letter per syllable, final consonants and gemination not written, é = sign E, e = sign AE). Line box edges are fitted to the black ink of each line (Matthes's red and purple marks excluded). Word boxes are shares of the line, not measured. Line boundaries can be off by a few syllables. Not checked by a reader of Lontara. Made by `scripts/manuscript/edition_page.py` and `build_page_json.py`. Replaced by `manuscript/vol1/page-001.json`. |
| `manuscript/page-001.verses.json` | The 43 verses of manuscript page [1] in Bugis with the edition's Indonesian translation, plus the title, each verse listed with the manuscript lines it falls on | Text and translation: the 2017 edition (see below), pp. 62 to 65; verse k of the translation pairs with verse k of the Bugis text. Lines per verse come from the same syllable stream as the line text, so a verse at a boundary can sit on two lines. Made by `scripts/manuscript/edition_verses.py`. Replaced by `manuscript/vol1/page-001.verses.json`. |
| `manuscript/vol1/index.json` | The 184 manuscript pages of volume 1: file names, `status` (`ok` or `no_text` with a reason), `checked`, line and verse counts, and a `warning` for pages to check first | Scan file for page n is `lg01_<n+8>`: the pencil page numbers on scans 12, 109, 159 and 191 read 4, 101, 151 and 183. |
| `manuscript/vol1/page-NNN.json`, `page-NNN.verses.json` | 180 pages with text (format version 2, plus `review`), and their verses with the edition's Indonesian translation | Same method as page 1, in one script: `scripts/manuscript/build_pages.py`. Line boxes come from `scripts/data-prep/segment_lines.py`; their edges are kept near the page's median edge (Matthes's notes in the margins excluded) and a box twice the height of a line is split in two. `review.checked` is true for pages 1 to 10: a person compared the line boxes and the first and last letters of each line with the scan (not a reading by a Lontara reader). The other pages are made by script and not compared. Pages 47, 155, 180 (verse counts of text and translation differ in the book) and 184 (its end is in volume 2) have no text. |
| `manuscript/vol1/page-NNN.jpg` / `.webp` | Scan of each page: the master JPEG for checked pages, the 2048 px WebP for the others (boxes are in the pixels of the file used) | Leiden University Libraries. |

## Lexicon status (read this before using it)

Each reading carries statuses copied from the extraction pipeline. They describe how the readings were obtained, not whether they are correct.

- Latin: two models read each entry independently; a third model settled disagreements by majority. `confidence: high` means two models agreed, `low` means no majority was reached (596 readings).
- Lontara: read in a separate pass by two models. `agree` (14,025), `resolved` by a third model (1,158), `resolved_by_latin` by a rule that compares letter counts with the Latin reading (1,035, medium confidence), `unresolved` (158), `one_model` (394), `missing` (1,990, mostly entries whose number of Lontara words differs from the number of Latin readings).
- Agreement between models is not accuracy. Two models can be wrong in the same place. **No human audit has measured accuracy yet.** The app must show these readings as flagged, never as proven.
- The Lontara strings were read from the printed dictionary page by the models and are shown with a font. Whether the models read the glyph shapes or derived them from the visible Latin has not been proven.
- Glosses (`gloss_en`, `gloss_id`) are machine translations of the Dutch headword. They are not definitions of the Bugis word. `gloss_unsure` marks 237 uncertain ones.
- The Latin spelling is Matthes's own (diacritics such as the circumflex, tilde and acute), not modern Bugis spelling. An engine must map it explicitly.

## Not included on purpose

- Other volumes of the manuscript: only volume 1 is included.
- Reading the handwriting with vision models: tested on the demo page with three models (Gemini 4 Hydrogen, Opus 5.5, GPT-6.2 Sol). They did not agree with each other (mean similarity 0.09 to 0.25), so no model reading is used. Details in `docs/data/05-bahan-siap-pakai.md`.
- The edition text and translation of other volumes, and the Said 1977 dictionary, are not part of the app data.

## Provenance and licences

- Leiden University Libraries, NBG-Boeg 188 and the 1874 dictionary by B. F. Matthes: public domain as stated by the holder at the time of download.
- Text of the demo page: *La Galigo menurut naskah NBG 188*, jilid 1, edisi kedua. Transcription draft and translation Muhammad Salim, editor Fachruddin Ambo Enre, co-editor Nurhayati Rahman. Jakarta: Yayasan Pustaka Obor Indonesia and KITLV-Jakarta, 2017 (each page file cites its book pages). Obtained from oxis.org, which states CC BY-NC 4.0 for its collection.
- Noto Sans Buginese: SIL Open Font License 1.1 (`fonts/noto-sans-buginese/OFL.txt`).
- Syllable audio: recorded by the project author.
- Everything derived (lexicon readings, glosses, glyph renders): produced for this project with the models and scripts documented in `docs/data/06-ekstraksi-kamus.md`.
