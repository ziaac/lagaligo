# Tasks: Learning path

Order of the owner: the verses first, then the Reader (rename, edition translation) and the finder, then the home page and the reading rules. "Letters and sounds" waits for the review of the audio by the owner. Test, then build, then deploy. One change, one commit, no em dash, explicit `git add`. Reports in Indonesian.

- [x] 0. Spec
  - [x] 0.1 Requirements, design and tasks. _All requirements_
  - **Gate: stop and report. Wait for the approval of the spec.**

- [ ] 1. Verses of the edition (Requirements 6 and 7.1 for the manuscript page)
  - [x] 1.1 Commit the files of the owner alone, with explicit `git add`: `resources/manuscript/page-001.verses.json`, `scripts/manuscript/edition_verses.py`, `resources/README.md`. Check the line endings and that no other file is in the commit. _6.8_
  - [x] 1.2 Validator for the verses file in `manuscript.rs`, one fixture test per rule of 6.1, the real file validated, and `validate-manuscript.ps1` prints the problems. A missing file is a warning, a broken file turns the verses off. _6.1_
  - [x] 1.3 Endpoint `GET /api/manuscript/pages/{id}/verses`, tests (ok, unknown page, broken file). _6.2_
  - [x] 1.4 `lib/verses.ts` with tests (one line, two lines with notes, title, no verse). _6.3, 6.5_
  - [x] 1.5 `VerseBox` and its use in the menu of the manuscript page, keys in EN and ID, the label in both languages without machine translation, the (i). Render tests in both languages. _6.3, 6.4, 6.6_
  - [x] 1.6 Disclaimer: claim key `disclaimer.claims.verses`, citation and licence, rows in `docs/disclaimer-sources.md`, `check-disclaimer-sources.ps1` and the number check. _6.7_
  - [x] 1.7 Browser checks (`viewer-check`, `check-menus`) with the verses, screenshots EN and ID at 1100 and 390 px, all tests, push, deploy proof (a new value in the health or API output and a new string in the bundle), the checks on production. _8.2, 8.3_
  - **Gate: report with screenshots.**

- [ ] 2. The Reader: name, route, honesty, translation of the line (Requirements 1 and 7)
  - [x] 2.1 "Before" screenshots of the Reader from production for the example line (tag `lp-before`). _8.2_
  - [x] 2.2 Rename route, files, keys and texts; redirect with the query; `readerHref`; i18n test for the old names; search the repository for the old name and list what changed. _1.1 to 1.3, 1.6_
  - [x] 2.3 The visible note of what the Reader does and does not do, in both languages. Main result order: reading with the modern spelling first. _1.4, 1.5_
  - [x] 2.4 The line match box shows the verses of the line with `VerseBox` and the link. Tests: a whole line matches and shows the verses, a part of a line does not, Latin mode, a verse on two lines. _7_
  - [x] 2.6 Meaning of a typed Latin word (Requirement 9): the four levels, the Latin cut with the carried vowel, the lookup in the API, the display, the modern examples, `docs/affix-rules.md`, the Disclaimer claim. The Latin side of 3.1 to 3.3 is done by this task; the Lontara side stays in task 3. _9, 5_
  - [x] 2.5 All tests, browser checks, screenshots, push, deploy proof. _8_

- [ ] 3. Prefix, suffix and clitic finder (Requirement 5)
  - [ ] 3.1 `affix_map.csv` draft with the rules and settings of design 6.1, each form checked to parse as whole syllables, the unstated meanings left empty. Tests of the table (every rule flagged, has a source, a form that parses). _5.1_
  - [ ] 3.2 `affix.rs`: `propose_splits` and `accept_splits`, unit tests and the property test of design 6.2, the two test words. _5.2 to 5.6, 5.10_
  - [ ] 3.3 `affix_edition.rs` measurement over the 218 words, `docs/affix-rules.md`. List every wrong finding and its cause. Do not change a rule only to raise a number: every change is explained in the document. _5.11, 5.12_
  - **Gate: send the table and the result to the owner. Nothing of the finder is shown in the UI before the owner approves it.**
  - [ ] 3.4 Backend: batch evidence query for the stems, `splits` and `splits_status` in the response, limits and tests (the two words through the API, a lexicon failure, the cap, a word with whole-word evidence gets no splits). _5.9, 5.7_
  - [ ] 3.5 Frontend: `SplitList` in the word card, the summary mark "via stem", keys in EN and ID, tooltip, tests. _5.5, 5.8_
  - [ ] 3.6 Disclaimer: the finder, its status and the measured numbers, checked against `docs/affix-rules.md`. _5.13_
  - [ ] 3.7 All tests, browser checks, screenshots (the example line and ᨆᨙᨒᨚᨀ ᨆᨋᨙ), push, deploy proof. _8_
  - **Gate: report with screenshots.**

- [ ] 4. Home page and reading rules (Requirements 2 and 4)
  - [ ] 4.1 Examples of `rule-examples.ts` chosen by running the engine on the page, with the tests of design 5. Report what was chosen and why. _4.3, 4.4_
  - [ ] 4.2 `routes/rules.tsx`, texts in EN and ID, the example links, the honest note on the prenasalized initial letters. _4.1, 4.2, 4.5, 4.6_
  - [ ] 4.3 Home page with the three steps and the small Reader link, step 1 as "Coming soon" without a link, header nav. Render tests and the real-browser check at 390 px. _2_
  - [ ] 4.4 All tests, browser checks, screenshots, push, deploy proof. _8_
  - **Gate: report with screenshots.**

- [ ] 5. Letters and sounds (Requirement 3). BLOCKED until the owner has reviewed the audio.
  - [x] 5.1 Backend `GET /api/letters` and `GET /api/letters/audio/{key}` from a fixed key list, the tests of design 4, Dockerfile copy, the Watch Path note to the owner. _3.2, 3.5_
  - [x] 5.2 `routes/letters.tsx`, `SyllableTable`, `SyllableButton`, `useSyllableAudio`, flagged icons for e, ae and "Tappu", the source of the sound. _3.1, 3.3, 3.4, 3.6_
  - [x] 5.3 Set `LETTERS_READY` so step 1 links to the page. Browser check with audio played in a real browser (the clip loads, one clip at a time). _2.5_
  - [ ] 5.4 All tests, browser checks, screenshots, push, deploy proof. _8_
  - **Gate: report.**

- [ ] 6. Close
  - [ ] 6.1 Update `product.md` and the README (name, scope, what the Reader does not do). Search for the old name and report. _8.6_
  - [ ] 6.2 The spec "submission" stays pending until the owner asks for it.
- [ ] 7. Changes of the owner on 2026-12-02 (not in the first spec)
  - [x] 7.1 Search from Indonesian or English, the meaning of each result, and the order that puts a whole gloss item above a phrase (`docs/meaning-search.md`).
  - [x] 7.2 A stem of one vowel is never offered by the affix finder (Latin side; the Lontara side will use the same function).
  - [x] 7.3 Thin scroll indicator instead of the native scrollbars, the viewer pans by dragging, and the menu of a word does not block the page behind it.
  - [x] 7.4 The page is called "Words and sentences" (EN) and "Kata dan kalimat" (ID). The home page lists letters and sounds first, then words and sentences, then the manuscript. The logo says "Reborn" without capital letters spread out.
  - [x] 7.5 Sound of the syllables on the words page, in the table (a play button for each row) and in the menu of the manuscript page, with the syllable and the box lit while it sounds (`docs/syllable-sound.md`).
  - **Gate: report with screenshots, then push.**