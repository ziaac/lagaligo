# La Galigo Reborn

Learn to read Lontara (the Bugis script) with the help of a deterministic orthography engine and the 1874 Matthes dictionary. Kiroween 2026, category Resurrection.

Live: https://lagaligo.zia.ac (English at `/en`, Indonesian at `/id`)

Status: the orthography engine, the lexicon import, the API and the translator page are built and deployed. The manuscript viewer for one page of the Leiden manuscript NBG-Boeg 188 is the second spec and is not built yet.

## What it does

- Latin to Lontara: one Latin word (Matthes spelling) gives one Lontara string, the consonants that Lontara does not write, and the other outcomes that the data shows.
- Lontara to Latin: one Lontara word gives several possible readings, because Lontara does not write final consonants or doubled consonants. Every reading is checked by the code. Readings supported by the Matthes lexicon come first, with the Dutch headword, the page and a gloss in English or Indonesian.
- Every result has a level: **proven**, **flagged** or **out of scope**. A word that the method cannot read is shown with its reason. Nothing is guessed, and no model decides a reading. Only the code does.

![Architecture: browser, frontrouter, backrust with the engine, dbpg, and the lexicon file](assets/architecture.png)

## What it does not claim

- No person who reads Lontara has reviewed the mapping table, the letter table or the lexicon. Every Matthes spelling rule is flagged: derived from data, not reviewed.
- The lexicon was read from the scanned dictionary by vision models. Agreement between models is not accuracy.
- Proven means that the rules used are checked against a recorded fact. It does not mean that a reading is the right word in context.
- The letter VA stays flagged: its Unicode name is VA, while the data reads it as w.
- The only final consonant is ng. A reading with a glottal stop is out of scope, not wrong.
- Glosses are machine translations of the Dutch headword, not definitions of the Bugis word.
- Without lexicon evidence the order of readings is a fixed rule, not a likelihood.
- The tool reads words. It does not split unspaced text or read sentences.

The same notes are shown on the translator page, in both languages. Known limits of the engine are in `docs/engine-known-limits.md`.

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

Screenshots and a check for mixed languages in a real browser: `powershell -File scripts/shots/shoot.ps1`.

## Results

Measured on the 13,994 readings with Lontara status agree and Latin confidence high (`docs/engine-measurements.md`):

- Latin to Lontara equals the stored Lontara for 94.8 percent. Another outcome that the table lists gives 4.2 percent. 0.6 percent is out of scope.
- Lontara to Latin, the stored Latin at rank 1: 54.1 percent without lexicon evidence, 68.5 percent with evidence from other entries (leave-one-out). A word that may find itself gives 75.9 percent. That number is inflated and is not a result.

These numbers use the same readings from which the mapping table was derived. They show consistency with the data, not accuracy on unseen words. The stored Lontara is the agreement of two models.

## Layout

| Path | What |
|---|---|
| `codes/engine` | Pure Rust library: letters, mapping table, `encode`, `decode`, evidence ranking, property-based tests |
| `codes/backend` | Rust service `backrust`: API, PostgreSQL schema, lexicon import |
| `codes/frontend` | React Router app `frontrouter`: translator, two languages |
| `resources/` | Prepared materials, read only (lexicon, letter table, audio, glyphs, font) |
| `scripts/` | Test, measurement and screenshot scripts, and the scripts that prepared the data |
| `docs/` | Mapping study, measurements, known limits, versions, deploy proof, data documents |
| `.kiro/` | Steering and the specs |

Deployment: Dokploy project `lagaligo`, one Dockerfile per service (`docs/dokploy-setup.md`). Pinned versions with their sources: `docs/versions.md`. Proof of each deploy: `docs/deploy-proof.md`.

## Data and disclosure

The materials in `resources/` (the lexicon, the letter table, the syllable audio and the glyph images) were prepared before the app was built, outside Kiro, with another coding assistant. They are used as they are and are not changed by the app. How they were made is in `docs/data/`.

A Code Assistant was used for development acceleration and debugging.

Sources: the Matthes dictionary (1874) and the Leiden manuscript NBG-Boeg 188, public domain as stated by Leiden University Libraries at the time of download. The syllable audio was recorded by the project author. The font is Noto Sans Buginese (SIL Open Font License 1.1, `codes/frontend/public/fonts/OFL.txt`).

## License

The MIT license covers the code only.

- Text of the demo page (`resources/manuscript/page-001.json`, the fields `edition_latin` and the Lontara derived from it): CC BY-NC 4.0 as stated by oxis.org. Edition: *La Galigo menurut naskah NBG 188*, jilid 1, ed. 2. Transcription draft and translation Muhammad Salim, editor Fachruddin Ambo Enre. Jakarta: Yayasan Pustaka Obor Indonesia, KITLV-Jakarta, 2017, pp. 62-64.
- Manuscript image: public domain as stated by Leiden University Libraries.
