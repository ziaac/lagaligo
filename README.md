# La Galigo Reborn

Learn to read Lontara (the Bugis script) with the help of a deterministic orthography engine and the 1874 Matthes dictionary. Kiroween 2026, category Resurrection.

Live: https://lagaligo.zia.ac (English at `/en`, Indonesian at `/id`)

Status: both specs are built and deployed: the orthography engine with the Words and sentences page, and the manuscript viewer for the 184 pages of volume 1 of the Leiden manuscript NBG-Boeg 188 (180 with the edition text, 10 of them compared with the scan by a person).

## What it does

- Latin to Lontara: one Latin word (Matthes spelling) gives one Lontara string, the consonants that Lontara does not write, and the other outcomes that the data shows.
- Lontara to Latin: one Lontara word gives several possible readings, because Lontara does not write final consonants or doubled consonants. Every reading is checked by the code. Readings supported by the Matthes lexicon come first, with the Dutch headword, the page and a gloss in English or Indonesian.
- Manuscript viewer: one real page of NBG-Boeg 188. Each word carries a small marker of its level. A click (or Enter, or a tap) on a word, a phrase or a line shows the Lontara derived from the 2017 edition, the Latin of the edition as printed, and the readings of the engine. The derived text on the image is hidden at first, so the original hand is seen.
- Reader feedback: a form without name or email, with the place on the page filled in when it comes from the viewer. Only a keyed hash of the address is kept, for 24 hours, for the rate limit.
- Every result has a level: **proven**, **flagged** or **out of scope**. A word that the method cannot read is shown with its reason. Nothing is guessed, and no model decides a reading. Only the code does.

![Architecture: the browser calls frontrouter, which forwards the API to backrust; backrust holds the engine, decides the marker of each word in one function, reads the lexicon from dbpg and writes feedback there; the lexicon file is imported and the demo page file is validated at start](assets/architecture.png)

## What it does not claim

- No person who reads Lontara has reviewed the mapping table, the letter table or the lexicon. Every Matthes spelling rule is flagged: derived from data, not reviewed.
- The lexicon was read from the scanned dictionary by vision models. Agreement between models is not accuracy.
- Proven means that the rules used are checked against a recorded fact. It does not mean that a reading is the right word in context.
- The letter VA stays flagged: its Unicode name is VA, while the data reads it as w.
- The only final consonant is ng. A reading with a glottal stop is out of scope, not wrong.
- Glosses are machine translations of the Dutch headword, not definitions of the Bugis word.
- Without lexicon evidence the order of readings is a fixed rule, not a likelihood.
- The tool reads words. It does not split unspaced text or read sentences.
- The text of the demo page is the Latin of the 2017 edition, cut into lines by rule. Its Lontara is derived from that Latin by rule, and the word boxes are estimated shares of the line. No reader of Lontara has checked the text, the line cut or the boxes, so no word on the page is marked above flagged.
- Three vision models were tested on reading this page and did not agree with each other, so no model reading is used.

The same notes, with their sources, are on the Disclaimer page (`/en/disclaimer`, `/id/disclaimer`), linked from the footer of every page. Known limits of the engine are in `docs/engine-known-limits.md`.

## Run locally

Needs Docker only. Rust and Node run in containers.

```
copy .env.example .env
docker compose up --build
```

Open http://localhost:3000. The lexicon is imported at start. To import it by hand: `docker compose --profile tools run --rm import`.

## Test

```
powershell -File scripts/test.ps1
```

Single services: `docker compose --profile tools run --rm --build engine-test` (also `backend-test`, `frontend-test`).

Longer property-based search: `docker compose --profile tools run --rm -e LAGALIGO_PBT_CASES=5000 engine-test cargo test --locked -p lagaligo-engine --test properties`.

Measurement report against the lexicon: `powershell -File scripts/measure.ps1` (writes `docs/engine-measurements.md`).

Real-browser checks (Playwright in Docker, the stack running): `powershell -File scripts/shots/shoot.ps1` (screenshots, mixed languages, footer, 390 px), `scripts/shots/viewer-check.ps1` (keyboard, touch, menus, text switch), `scripts/shots/check-menus.ps1` (the menu of every word), `scripts/shots/privacy-check.ps1` (the Privacy page against what the form sends). Set `BASE=https://lagaligo.zia.ac` to check production. Only `shoot.ps1` with `SUBMIT_FEEDBACK=1` stores an entry.
Page file: `powershell -File scripts/validate-manuscript.ps1`. Overlay of the word boxes on the page image: `powershell -File scripts/shots/overlay-boxes.ps1`.

## Results

Measured on the 13,994 readings with Lontara status agree and Latin confidence high (`docs/engine-measurements.md`):

- Latin to Lontara equals the stored Lontara for 94.8 percent. Another outcome that the table lists gives 4.2 percent. 0.6 percent is out of scope.
- Lontara to Latin, the stored Latin at rank 1: 54.1 percent without lexicon evidence, 68.5 percent with evidence from other entries (leave-one-out). A word that may find itself gives 75.9 percent. That number is inflated and is not a result.

These numbers use the same readings from which the mapping table was derived. They show consistency with the data, not accuracy on unseen words. The stored Lontara is the agreement of two models.
- Demo page (`docs/viewer-measurements.md`): 218 words, 212 flagged and 6 out of scope, 0 proven. The order of the first reading rests on lexicon evidence for 117 words and on the fixed rule for 95. This is how the code classifies the words, not accuracy.

## Layout

| Path | What |
|---|---|
| `codes/engine` | Pure Rust library: letters, mapping table, `encode`, `decode`, evidence ranking, property-based tests |
| `codes/backend` | Rust service `backrust`: API, PostgreSQL schema, lexicon import, page validator, markers, feedback |
| `codes/frontend` | React Router app `frontrouter`: viewer, Words and sentences, letters and sounds, disclaimer, privacy and feedback pages, two languages |
| `resources/` | Prepared materials, read only (lexicon, letter table, audio, glyphs, font, the pages of volume 1 and their scans) |
| `scripts/` | Test, measurement and screenshot scripts, and the scripts that prepared the data |
| `docs/` | Mapping study, measurements, known limits, versions, deploy proof, data documents |
| `.kiro/` | Steering and the specs |

Deployment: Dokploy project `lagaligo`, one Dockerfile per service (`docs/dokploy-setup.md`). Pinned versions with their sources: `docs/versions.md`. Proof of each deploy: `docs/deploy-proof.md`.

## Data and disclosure

The materials in `resources/` (the lexicon, the letter table, the syllable audio, the glyph images, and the page files of volume 1 with their scans) were prepared outside Kiro, with another coding assistant. They are used as they are and are not changed by the app. How they were made is in `docs/data/`.

A Code Assistant was used for development acceleration and debugging.

Sources: the Matthes dictionary (1874) and the Leiden manuscript NBG-Boeg 188, public domain as stated by Leiden University Libraries at the time of download. The syllable audio was recorded by the project author. The font is Noto Sans Buginese (SIL Open Font License 1.1, `codes/frontend/public/fonts/OFL.txt`).

## License

The MIT license covers the code only.

- Text of the manuscript pages (`resources/manuscript/vol1/page-NNN.json` and `page-NNN.verses.json`, the fields `edition_latin`, the translation and the Lontara derived from them): CC BY-NC 4.0 as stated by oxis.org. Edition: *La Galigo menurut naskah NBG 188*, jilid 1, ed. 2. Transcription draft and translation Muhammad Salim, editor Fachruddin Ambo Enre. Jakarta: Yayasan Pustaka Obor Indonesia, KITLV-Jakarta, 2017, pp. 62-64.
- Manuscript image: public domain as stated by Leiden University Libraries.
