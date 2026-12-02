# La Galigo Reborn

Learn to read Lontara, the Bugis script, on the pages of the Leiden manuscript of La Galigo (NBG-Boeg 188, volume 1). Kiroween 2026, category Resurrection.

Live: https://lagaligo.zia.ac (English at `/en`, Indonesian at `/id`). License of the code: MIT.

## What it does

The app has three parts, in the order of learning.

- **Letters and sounds** (`/letters`): the 138 syllables of Lontara (23 letters by 6 vowel signs). Each syllable is a button that plays its recording, and each row plays its six syllables in order.
- **Words and sentences** (`/read`), in three modes:
  - Bugis (Latin letters) to Lontara: one word gives one Lontara string, the consonants that Lontara does not write, and the meaning in the 1874 Matthes dictionary, also through a stem and its affixes (`manre` is `ma-` + `anre`).
  - Lontara to Bugis (Latin letters): one Lontara word gives several readings, because Lontara does not write final or doubled consonants. Each reading is checked by the code, readings with dictionary evidence come first, with the Dutch headword, the page and a gloss.
  - Search from Indonesian or English: a word finds the Bugis words whose dictionary meaning has it as a whole word (`mau` finds `lô`).
  - Every Lontara word has a play button that sounds it syllable by syllable, joined from the recordings.
- **Manuscript** (`/manuscript/1` to `/manuscript/184`): the scan of each page with a marker on every word. A word, a phrase or a line shows its Lontara, the Latin of the 2017 edition, the readings of the engine and the Indonesian translation of the verse. A line can be played, with the syllable that sounds lit on the scan. 180 pages have the edition text, 4 show the scan alone with the reason.

Every result has a level: **proven** (a rule checked against a recorded fact), **flagged** (rests on something no reader of Lontara has reviewed) or **out of scope** (the method cannot say, and the reason is shown). Only the code decides a reading. No model is called at run time.

Also: a Disclaimer page with every limit and its source, a Privacy page, and a reader feedback form without name or email.

![Architecture: the browser calls frontrouter, which forwards the API to backrust; backrust holds the pure Rust engine, decides the marker of each word in one function, reads the lexicon from PostgreSQL and writes feedback there; the lexicon is imported and the 184 pages of volume 1 are validated at start](assets/architecture.png)

## What it does not claim

- No reader of Lontara has reviewed the mapping table, the letter table, the lexicon or the pages. Pages 1 to 10 were compared with the scan by a person (line positions, first and last letters). That is not a reading.
- The lexicon was read from the scanned dictionary by vision models. Agreement between models is not accuracy.
- Glosses are machine translations of the Dutch headword, not definitions. The search by meaning is a word search, not a translation of sentences.
- The Lontara of the pages is derived from the Latin of the edition by rule, so no word on a page is marked above flagged.
- The vowel signs e and ae, the name Tappu and the letter VA stay flagged. The only final consonant is ng. A reading with a glottal stop is out of scope.
- The sound is one speaker's recording of each syllable, joined. It is not native pronunciation of whole words.

Details and sources: `/en/disclaimer`, `docs/engine-known-limits.md`.

## Run locally

Needs Docker only.

```
copy .env.example .env
docker compose up --build
```

Open http://localhost:3000.

## Test

```
powershell -File scripts/test.ps1
```

One service: `docker compose --profile tools run --rm --build engine-test` (or `backend-test`, `frontend-test`).
Manuscript files: `powershell -File scripts/validate-manuscript.ps1`.
Browser checks (Playwright in Docker, stack running, `BASE=https://lagaligo.zia.ac` for production): `scripts/shots/volume-check.ps1`, `sound-check.ps1`, `letters-check.ps1`, `search-check.ps1`, `viewer-check.ps1`, `drawer-check.ps1`, `scrollbar-check.ps1`, `ui-check.ps1`.

## Results

- Engine against 13,994 dictionary readings (Lontara agreed by two models, Latin confidence high): Latin to Lontara equals the stored Lontara for 94.8 percent. Lontara to Latin gives the stored Latin at rank 1 for 54.1 percent without evidence and 68.5 percent with evidence from other entries. These readings are the data the table was derived from, so this is consistency, not accuracy (`docs/engine-measurements.md`).
- Page 1: 218 words, 212 flagged, 6 out of scope, 0 proven (`docs/viewer-measurements.md`). Modern spelling matches the 2017 edition for 54 of the 111 words with evidence (`docs/modern-spelling.md`).
- Tests: engine 134 (14 of them property-based, with proptest), backend 157, frontend 291.

## Layout

| Path | What |
|---|---|
| `codes/engine` | Pure Rust library: letters, mapping table, encode, decode, evidence ranking, modern spelling, affix finder, search by meaning |
| `codes/backend` | Rust service `backrust` (axum, sqlx): API, lexicon import, page and volume validator, markers, clips, feedback |
| `codes/frontend` | React Router app `frontrouter`: all pages, English and Indonesian |
| `resources/` | Prepared materials, read only: lexicon, letter table, syllable audio, font, the 184 pages of volume 1 with their scans |
| `docs/` | Measurements, limits, rules of each table, versions, deploy proof |
| `.kiro/` | Steering and specs of the project |

Deployment: Dokploy, one Dockerfile per service (`docs/dokploy-setup.md`). Pinned versions: `docs/versions.md`. Deploy proofs: `docs/deploy-proof.md`.

## Data and disclosure

- The materials in `resources/` (lexicon, letter table, syllable audio, glyphs, the page files of volume 1 and their scans) were prepared outside Kiro, with another coding assistant. They were made with the scripts in `scripts/data-prep`, `scripts/dictionary-extract`, `scripts/book-ocr` and `scripts/manuscript`. The app uses them as they are. How they were made: `docs/data/`.
- A Code Assistant was used for development acceleration and debugging.

## Sources and licences

- Manuscript scans: NBG-Boeg 188, volume 1, Leiden University Libraries, public domain as stated by the holder at download.
- Edition text, transcription and Indonesian translation, and the Lontara derived from them: CC BY-NC 4.0 as stated by oxis.org. *La Galigo menurut naskah NBG 188*, jilid 1, ed. 2. Transcription draft and translation Muhammad Salim, editor Fachruddin Ambo Enre. Jakarta: Yayasan Pustaka Obor Indonesia, KITLV-Jakarta, 2017. Each page cites its own pages of the edition.
- Dictionary: B. F. Matthes, 1874, public domain as stated by Leiden University Libraries at download.
- Syllable audio: recorded by the project author.
- Font: Noto Sans Buginese, SIL Open Font License 1.1.
- Code: MIT. The MIT license covers the code only.
