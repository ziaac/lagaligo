# Devpost submission: La Galigo Reborn

Text for the submission form, in English. Fields marked OWNER are answers only the owner can give.

## Inspiration

La Galigo is a Bugis epic from South Sulawesi. UNESCO's Memory of the World register describes it, an estimated 6,000 folio pages, as possibly the most voluminous literary work in the world. It is written in Lontara, a script that few people can read today, including many Bugis. The manuscripts sit in libraries, scanned and public, but a heritage learner cannot open one and start reading.

The category is Resurrection, so we chose a script that is close to being lost and a manuscript that is already out there. The aim is not to translate La Galigo for someone. The aim is to let someone learn to read it, letter by letter, on the real pages.

## What it does

La Galigo Reborn teaches reading Lontara on the 184 pages of volume 1 of the Leiden manuscript NBG-Boeg 188, in English and Indonesian. It has three parts.

- **Letters and sounds**: the 138 syllables (23 letters by 6 vowel signs). Each syllable plays a recording, each row plays in order.
- **Words and sentences**: type Bugis in Latin letters and get Lontara; paste Lontara and get the possible readings, with the evidence of the 1874 Matthes dictionary; or search from Indonesian or English to find Bugis words by meaning. Every Lontara word can be played syllable by syllable.
- **The manuscript**: every page with a marker on each word. A word, a phrase or a line shows its Lontara, the Latin of the 2017 edition, the readings of the engine and the Indonesian translation of the verse. A line can be played while the syllable that sounds is lit on the scan.

Lontara does not write final or doubled consonants, so one Lontara word has many readings. The app shows them all, ranked by dictionary evidence, and says what Lontara leaves out. Every result has an honesty level: proven, flagged or out of scope. A word the method cannot read is shown with its reason. No model decides a reading at run time; a deterministic engine and its tests do.

## How we built it

- **Orthography engine**: a pure Rust library with no I/O. Latin to Lontara gives one string; Lontara to Latin gives ranked candidates, and every candidate is checked by encoding it again. The mapping table was derived from the dictionary data and is stored as a data file with its support counts. Property-based tests (proptest) check round trips, determinism and that information loss is exactly the unwritten consonants.
- **Backend** (`backrust`): Rust with axum and sqlx. It imports the lexicon (8,598 entries, 18,760 readings) into PostgreSQL, validates the 184 manuscript pages and their scans at start, serves the syllable clips after checking them against their SHA-256, and decides the marker of every word in one function.
- **Frontend** (`frontrouter`): React Router in framework mode, server rendered, English and Indonesian with the language in the URL. A test fails when a key is missing in either language.
- **Kiro**: four specs (requirements, design, tasks) and four steering files set the rules before any code: honesty levels, no em dash, no literal UI text, pinned versions, test before build before deploy. Every change followed a task, and every task ended with tests and real-browser checks.
- **Deployment**: Dokploy, one multi-stage Dockerfile per service, and a proof after each deploy that the new code is what runs (build id in the health check, a new string in the served bundle).

## Challenges we ran into

- **One script, many readings.** A Lontara word like ᨆᨋᨙ can be read many ways. Ranking them without guessing meant building evidence from a dictionary that itself was read by models, and labelling all of it as flagged.
- **Honesty under pressure.** It is easy to show a reading as if it were certain. We kept three levels apart everywhere, and checked each claim of the Disclaimer against its source with a script.
- **Words that meant the wrong thing.** Searching "mau" (want) first returned a word meaning "tidak mau" (not want). We ranked meanings that are a whole gloss item above meanings inside a phrase.
- **An affix finder that cut too much.** "ai" was cut into a + -i. A stem of one vowel is now never offered.
- **Scale.** Going from one demo page to 184 pages meant a volume index, a validator for every page, scans read from disk on demand, and new numbers for every measurement.

## Accomplishments that we're proud of

- A learner can go from a syllable table to reading and hearing a line of a real 19th-century manuscript in one app.
- Every reading is checked by the code, and every limit is written on the page where it applies or on the Disclaimer, in two languages.
- 184 pages of volume 1 are online, 180 with the edition text and translation.
- 588 automated tests and real-browser checks in Chromium and Firefox, desktop and phone width, run against production after each deploy.

## What we learned

- Writing the honesty rules into steering at the start was what kept them true at the end.
- A spec with tasks and gates makes a long build reviewable: each step ended with evidence, not a claim.
- Measuring against the same data a table was derived from shows consistency, not accuracy, and the app has to say so.

## What's next for La Galigo Reborn

- Review by a reader of Lontara, page by page, so that markers can move from flagged to proven.
- A rules page that teaches the three core rules with examples from the pages.
- The Lontara side of the affix finder.
- More volumes of NBG-Boeg 188.

## Testing instructions

No account or credentials are needed.

1. Open https://lagaligo.zia.ac (English) or https://lagaligo.zia.ac/id (Indonesian).
2. Letters and sounds: press a syllable, then the play button of a row.
3. Words and sentences: try the examples. Lontara to Bugis with ᨆᨋᨙ; Bugis to Lontara with `meloka manre`; Search from English with `want food`. Press a play button to hear a word.
4. Manuscript: open page 1, press "Show text", click a word, then a line number, and press play in the menu. Use Previous / Next page or type a page number (try 2, 47, 184).
5. Disclaimer and limits: footer of every page.

Local run: `copy .env.example .env` then `docker compose up --build`, open http://localhost:3000. Tests: `powershell -File scripts/test.ps1`.

## How the project meets the main technology requirement (Kiro)

- **Kiro IDE agent**: the whole application (engine, backend, frontend, Docker and deployment files, tests and check scripts) was written in Kiro, task by task.
- **Specs**: four specs in `.kiro/specs/` with requirements, design and tasks: `orthography-engine`, `manuscript-viewer`, `ui-polish`, `learning-path`. Each task ended at a gate with tests, browser checks and a report.
- **Steering**: four files in `.kiro/steering/` (`product`, `rules`, `tech`, `structure`) that fix the honesty levels, the writing rules, the stack, the pinned versions, the folder layout and the order test, build, deploy.
- **Property-based testing**: the engine spec defines properties (round trip, determinism, information loss), implemented with proptest in `codes/engine/tests/properties.rs`.
- Not used: hooks, MCP servers, custom agents, powers.

## Pre-existing code or work

- The prepared materials in `resources/` were made before and outside Kiro, with another coding assistant: the lexicon read from the scanned Matthes dictionary, the letter table, the syllable audio split from the author's recording, and the page files of volume 1 with their scans. The scripts that made them are in `scripts/data-prep`, `scripts/dictionary-extract`, `scripts/book-ocr` and `scripts/manuscript`. The app uses these files as they are.
- The frontend started from the React Router template (`create-react-router@8.5.3`).
- Third-party sources: manuscript scans of Leiden University Libraries (public domain as stated by the holder), the 2017 edition text and Indonesian translation from oxis.org (CC BY-NC 4.0 as stated by oxis.org), the Matthes dictionary of 1874, the font Noto Sans Buginese (SIL OFL 1.1).
- The repository was created on 2026-11-30.

## Bonus prizes

OWNER: choose. Each needs its own items:

- Startup Project: founder confirmation, LinkedIn profile, startup website.
- Best Student: LinkedIn profiles, student emails, year and degree, school name.
- Best Kiro Crew App: a GitHub repo with a Kiro Crew app. This project is not a Kiro Crew app.
- Social Blitz: URL of a post that starts with #KiroweenHackathon26.
- Blog Prize: URL of a public blog post about Kiro, published during the submission period.

## Other fields

- Registered for Kiroween 2025: OWNER.
- Submitter type: OWNER (individual, team or organization).
- Organization name: OWNER, only when submitting for an organization.
- Employee of AWS: OWNER (yes disqualifies).
- How much the hackathon helped develop new skills: OWNER.
- How likely to use Kiro again: OWNER.
