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

- [ ] 6. Revision of 2026-11-30: readings as dictionary entries (Requirement 10)
  - [ ] 6.1 "Before" screenshots of the example ᨒᨙᨊᨛᨑᨚ and ᨒᨙᨋᨚ (tag `rev-before`, EN and ID, 1100 and 390 px). _Requirements: 10.8_
  - [ ] 6.2 Remove `text-transform` and `letter-spacing` from `app.css`; test that fails on either. _Requirements: 10.1_
  - [ ] 6.3 `CandidateRow` as a dictionary entry (lines 1, 2, via-alternative sentence, reference line), the keys in EN and ID, tooltip sentences of the tier icon. Tests for each rule of 10.2. _Requirements: 10.2, 10.7_
  - [ ] 6.4 One card per word, readings with hairlines, no `EvidenceCard`; the compact "Letter by letter" line; the order paragraph into the (i); remove "All N readings are shown". _Requirements: 10.3, 10.4, 10.5_
  - [ ] 6.5 Tooltip width and case; real-browser checks changed to the new structure; "after" screenshots (tag `rev-after`). _Requirements: 10.6, 10.8_
  - [ ] 6.6 All tests, list of changed old tests, push, deploy proof, the checks on production. _Requirements: 10.8_
  - **Gate: stop and report with the before and after screenshots.**