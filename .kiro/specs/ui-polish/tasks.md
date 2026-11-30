# Tasks: UI polish

Order matters. Screenshots "before" are taken first, from production, before any change. Test, then build, then deploy. One change, one commit, no em dash, explicit `git add`.

- [x] 1. Before state and sources
  - [x] 1.1 Add `scripts/shots/polish-shots.ps1` (value `TAG` in the file names) and take the "before" screenshots from production (home, translator decode and encode, both languages, 1100 and 390 px). _Requirements: 7.4_
  - [x] 1.2 Count the (i) icons and tier badges on one decoded word with evidence, from the current code, and record the numbers. _Requirements: 6.3_
  - [x] 1.3 Read the UNESCO page again, copy the exact passage, URL and date into `docs/disclaimer-sources.md`. _Requirements: 2.1_
  - [x] 1.4 Write the contrast test (tokens parsed from `app.css`) and run it on the current colors. Report the lowest pairs. _Requirements: 7.3_

- [x] 2. Romanization note (bug)
  - [x] 2.1 Engine: `roman` and `roman_unconfirmed` in the letter data, test over all 145 rows; `roman_draft` and the CSV equality test unchanged. _Requirements: 8.3_
  - [x] 2.2 Backend API: the two fields in each syllable, test that no `roman` contains "(". _Requirements: 8.4_
  - [x] 2.3 Frontend: show `roman`, the unconfirmed sentence in the tier explanation (EN and ID), test with a `ke (to confirm)` fixture in both languages. _Requirements: 8.1, 8.2, 8.5_

- [x] 3. Home page and status dialog
  - [x] 3.1 Copy the logo to `codes/frontend/public/logo/`, hash test against `assets/logo`. _Requirements: 1.2, 1.6_
  - [x] 3.2 Home layout, bare header on the home page only, claim and source line, two buttons, keys in EN and ID, number test over the home keys. _Requirements: 1, 2.2, 2.3_
  - [x] 3.3 `StatusDialog` with `HealthPanel`, footer button "Status", focus trap, Escape, close button, focus back. Tests. _Requirements: 3_

- [x] 4. Translator page
  - [x] 4.1 Tokens `--hairline`, remove the thick lines, notice dot. _Requirements: 4_
  - [x] 4.2 `TierIcon` (hover, focus, tap, aria-label), `inheritedTier`, once per card, exhaustive test of the combinations. _Requirements: 5_
  - [x] 4.3 Merge the (i) icons per the plan of design 6, test that every removed text has a place. _Requirements: 6_
  - [x] 4.4 Type classes of design 7 and the components switched to them. _Requirements: 7.1, 7.2_
  - [x] 4.5 Contrast test passes for every pair. _Requirements: 7.3_

- [ ] 5. Checks and release
  - [x] 5.1 All tests in Docker. List every changed old test and why. _Requirements: 9.3_
  - [x] 5.2 Real-browser checks locally, "after" screenshots, look at them. _Requirements: 7.4, 9.2_
  - [ ] 5.3 Em dash scan, push, deploy proof (new string in the bundle), the checks again on production, "after" screenshots from production. _Requirements: 9.2, 9.5_
  - **Gate: stop and report with the before and after screenshots.**

- [ ] 6. Revision 2 of 2026-11-30: line summary and readings per word (Requirement 10)
  - [x] 6.1 "Before" screenshots of the example line from production `e190c56` (tag `rev2-before`, EN and ID, 1100 and 390 px). _Requirements: 10.9_
  - [x] 6.2 Draft modern spelling table, source per rule, 218-word test against the edition, `docs/modern-spelling.md`. Stop for the owner before any use in the UI. _Requirements: 10.8_
  - [x] 6.3 Remove `text-transform` and `letter-spacing` from `app.css`, tooltip width, CSS test. _Requirements: 10.6_
  - [x] 6.4 `lib/reading.ts` helpers (readings to show, meanings, references, omitted phrases) with unit tests, keys in EN and ID. _Requirements: 10.3, 10.4_
  - [x] 6.5 `WordCard`, `OtherSpellings`, `MeaningLine`, tier icon tooltip sentences, the compact letters line. Tests for the limit of 3, the expander, "see all", the reference line. _Requirements: 10.3, 10.4, 10.6, 10.7_
  - [x] 6.6 `LineSummary` and the single "Possible readings" heading with the order tooltip. Tests for columns, dashes, shared tier icon, the note. _Requirements: 10.1, 10.5_
  - [x] 6.7 `LineMatch` and `lib/lineMatch.ts`. Tests for Lontara and Latin matching, partial lines, page number parse, link. _Requirements: 10.2_
  - [x] 6.8 Real-browser scripts for the new classes, all tests, list of changed old tests, "after" screenshots (tag `rev2-after`). _Requirements: 10.9_
  - [ ] 6.9 Push, deploy proof, the checks on production. _Requirements: 10.9_
  - **Gate: stop and report with the before and after screenshots and the answer on the modern spelling table.**

- Superseded on 2026-12-01: the unfinished part of the translator view (the gate of task 6.9 and its release) is merged into the spec learning-path. The finished work of task 6 stays in use.
