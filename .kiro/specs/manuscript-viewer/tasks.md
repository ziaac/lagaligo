# Tasks: Manuscript Viewer

Order matters. The real Page file and Page image already exist in `resources/manuscript/` (format version 2, status `edition_aligned`). They are the owner's files and the agent does not edit them. Fixtures with invented data cover the rest of the format.

Commit rules: one change per commit, message explains the reason, no em dash, no AI co-author line. Explicit `git add` of files. Test, then build, then deploy.

- [x] 1. Page file format and validator
  - [x] 1.1 Write `docs/manuscript-format.md` (English) from design section 2: versions 1 and 2, the field tables, the rules of 2.5. _Requirements: 1.3, 1.4_
  - [x] 1.2 Add `codes/backend/src/manuscript.rs`: typed structs with unknown fields denied, version-dependent rules, the validator with all rules of design 2.5 returning every problem with its path (and warnings apart), and `load(dir)`. Look up the version of any new crate (image header reader, HMAC and SHA-256 crates used later) on crates.io, pin it, and record it in `docs/versions.md`. _Requirements: 1.1, 1.3 to 1.8_
  - [x] 1.3 Fixtures under `codes/backend/tests/fixtures/manuscript/` with invented data and a small generated image, marked as fake: a good v1 file, a good v2 file (with a split pair and a mark), and one bad variant for each rule (made in the test by changing the good fixture, so the bad file and the rule sit next to each other). One test for each rule (right problem path), plus a test that all problems are reported together, a test that a v1 file with a v2 field is rejected, and a test that a split pair whose joined text is over 64 characters is rejected. _Requirements: 12.2_
  - [x] 1.4 Test that the real `resources/manuscript/page-001.json` is accepted, and assert its known numbers (22 lines, 218 words, 24 split words in 12 pairs, 24 uncertain, all boxes approximate). Report any problem the validator finds. The agent does not edit the owner's file. _Requirements: 1.1, 12.2_
  - [x] 1.5 `scripts/validate-manuscript.ps1`: runs the validator in Docker on `resources/manuscript/` and prints every problem and warning. _Requirements: 1.4_
  - **Gate: report the validator result on the real file before Task 2.**

- [ ] 2. Backend: manuscript endpoints and markers
  - [x] 2.1 `cap_tier` pure function and an exhaustive test of all its inputs (216 combinations, so a full proof and not a sample: never above the Engine tier, never `proven` for `model_draft` or `edition_aligned`, `uncertain` and split never above `flagged`, the reason follows the table of design 3.3). _Requirements: 2.4 to 2.7_
  - [x] 2.2 Refactor the decode handler so the page code and `/api/decode` share one function. Run the existing API tests before and after to prove the answers did not change. _Requirements: 8.2_
  - [x] 2.3 Endpoints `/api/manuscript`, `/pages/{id}`, `/pages/{id}/image` with the answers and codes of design 3.2. Health shows `manuscript`. Tests: valid, absent, invalid (503 and codes), unknown page, image headers and hash, `edition_latin` and `split` returned as stored, the Edition Latin never sent to the Engine (a test with an edition word that differs from the Lontara). One test for split words: both fragments of a pair return the same candidates as `/api/decode` of the joined Lontara, the same Engine tier, `decoded_text` and `joined_with` set, and a marker at most `flagged`. Run it also on a real pair of the real page. _Requirements: 1.1, 1.5, 3.4_
  - [x] 2.4 Run the real page against the local lexicon. Count Words per marker tier and per reason (these counts are measured), record the numbers and the time to build the page in `docs/viewer-measurements.md` (written by `scripts/measure-viewer.ps1`). _Requirements: design 3.4_

- [ ] 3. Backend: feedback
  - [x] 3.1 Migration `0003_feedback.sql` (idempotent, kind list includes `line_reading`). Try it on a copy of the local database that holds the lexicon first. _Requirements: 7.7_ Done on 2026-11-30, in the wrong order: the old health test migrated the main local database before the copy was tried (no data changed, the feedback tables were empty, lexicon 8,598 / 18,760). The copy was then put back to the state before 0003 and migrated (versions 1,2 to 1,2,3, lexicon checksum unchanged, a second start changed nothing). The health test now uses a throwaway database.
  - [x] 3.2 Handler `POST /api/feedback` with the steps of design 4.2: body limit, address hash (HMAC, IPv6 cut to 64 bits), advisory lock, rate limits, honeypot, validation, insert, read back, answer. Missing secret: random per-process secret and a warning. _Requirements: 7, 11_
  - [x] 3.3 Tests against a throwaway database: valid entry stored and read back (each kind, including `line_reading` with the context of a real split word); each validation code; unknown context id and word of another line; honeypot stores nothing and answers like a success; the sixth attempt in an hour gets 429; bad requests also count; two parallel requests cannot pass the limit together; the tables hold no raw address and no user agent; attempts older than 24 hours are purged. Delete the test data. _Requirements: 7.4 to 7.13, 12.2_

- [ ] 4. Frontend proxy
  - [x] 4.1 Forward `x-client-addr` (last `X-Forwarded-For` entry, overwritten, never taken from the client), allow `etag` and `cache-control` for the image path, do not force `accept` there. Unit tests for each. _Requirements: 11.3_
  - [x] 4.2 Add `TRUST_CLIENT_ADDR` and `FEEDBACK_HASH_SECRET` handling to the Backend config, `.env.example` (names only), compose, and the Dokploy notes in `docs/` for the owner. _Requirements: 11.1_

- [x] 5. Frontend shell: footer, Disclaimer page, Privacy page, translator change
  - [x] 5.1 `SiteFooter` in `lang-layout` with three links, wrapping at 390 px. (Two links now. The link "Reader feedback" is added with the Feedback page in Task 6, so the footer never links to a page that does not exist.) Tests: present on home, translator, viewer, Disclaimer, Privacy, feedback. _Requirements: 6_
  - [x] 5.2 Disclaimer page: sections and keys in `en.json` and `id.json` from the table in design 7.6, with the Page file metadata rendered from the API. Breadcrumb, no left border. The text of the removed translator limits panel is carried over, not rewritten. _Requirements: 4, 9.1_
  - [x] 5.3 Test: every number in `disclaimer.*` appears in a source file, and both languages carry the same numbers. Mount the source files read only into the frontend test container. Show a mutation proof (change a number, the test fails). _Requirements: 4.6, 12.2_
  - [x] 5.4 Check the page text against the sources line by line. Write the result as a table in `docs/disclaimer-sources.md`. The tested models are not named. _Requirements: 4.6_
  - [x] 5.5 Privacy page with the statements of design 7.7 and the test that compares the `feedback` columns with the page. _Requirements: 5_
  - [x] 5.6 Translator: remove `LimitsPanel` and its keys, add the toolbar link, keep badges, reasons, and the fixed-rule statement. Existing tests stay green. Amend Engine spec requirements 4.10 and 6 and record the reason in `docs/engine-known-limits.md`. _Requirements: 9_

- [x] 6. Frontend: Feedback page
  - [x] 6.1 `FeedbackForm`, `ContextChip`, `CharCounter`, honeypot field (hidden from sight, keyboard, and screen readers), states for success, 400, 429, 503 (text kept on 429 and 503), kind `line_reading` preselected from `?kind=`. i18n in both languages. _Requirements: 7.1 to 7.5, 7.9 to 7.12_
  - [x] 6.2 Tests: the form builds the right request; context from the URL; honeypot not focusable; messages for each state exist in both languages; no personal data in the URL. _Requirements: 7.5, 10.1_

- [ ] 7. Frontend: viewer, markers, menu
  - [x] 7.1 `WordMarker` (shape and color, short tooltip, accessible name), reusing the shape styles of `TierBadge`; search class names first. _Requirements: 2.1, 2.2, 2.8_
  - [x] 7.2 `PageViewer`, `WordButton` (dashed outline for approximate boxes), zoom, hide and show text, the legend with counts and the dashed-box key, and the link to the Disclaimer page. No sentence near the text. Default to `ListView` below 600 px. _Requirements: 1.9 to 1.11, 2.3_
  - [x] 7.3 `ReadingMenu`, `EdLatin`, `SelectionResult`, extend-selection controls, line control, `ListView`, and the actions "Open in translator", "Send feedback", "Report a wrong boundary or reading". Reuse `CandidateRow`, `OutOfScopeNotice`, and `DecodeResultView` parts. Skeleton while loading. No comparison of the Edition Latin with candidates. _Requirements: 3, 8_
  - [x] 7.4 Keyboard and touch behavior of design 7.5. Selection in the URL as ids. _Requirements: 8.9, 8.10_
  - [x] 7.5 Unit tests: the marker comes from the received tier and no tier is computed in the viewer (a test searches the viewer code); counts per tier equal the listed words; translator, feedback, and report links are built right (kind `line_reading` and the ids); marks and unreadable words are not sent; "Edition 2017" matches the citation of the real file. _Requirements: 2.7, 3.2, 8.6 to 8.8_
  - [x] 7.6 Home page link to the viewer. _Requirements: 1_

- [ ] 8. Real page in the app
  - [ ] 8.1 Local run with the real page. Look at screenshots at 100 and 200 percent zoom. Do not adjust the owner's file. _Requirements: 1.9_
  - [ ] 8.1a Add `scripts/shots/overlay-boxes.ps1`: one image of the page with every line box and word box drawn over the Page image (word ids small, split pairs in a second color, approximate boxes dashed), written to `scripts/shots/out/`. The owner checks it by eye. Accuracy cannot be measured, because no true word boxes exist. Report what the image shows as it is, without an accuracy number. _Requirements: 1.9_
  - [ ] 8.2 Check that every Word's menu shows Lontara, Edition Latin, and candidates, and that split words show the candidates of the whole word with the note. _Requirements: 3_

- [ ] 9. Real-browser checks
  - [ ] 9.1 Extend `scripts/shots` with: keyboard path (Tab, Enter, arrows, Escape, focus return), a tap on a small screen, selection of a phrase and a line, the menu of an in-scope word, an out-of-scope word, and a split word, and the report action opening the form with context. _Requirements: 8.9, 8.10, 12.3_
  - [ ] 9.2 No horizontal overflow at 390 px on the viewer, menu, feedback, Disclaimer, and Privacy pages in both languages. Mixed-language check on all new pages. Look at the screenshots: text inside boxes, contrast enough. _Requirements: 8.11, 10.4, 12.3_

- [ ] 10. Release checks
  - [ ] 10.1 Run all tests in Docker. Show the output. _Requirements: 12.1_
  - [ ] 10.2 Em dash scan, secret scan, `git ls-files` review (the page files are the owner's, no feedback data), commit identity check. _Requirements: 12.5_
  - [ ] 10.3 The owner sets `FEEDBACK_HASH_SECRET` and `TRUST_CLIENT_ADDR` in Dokploy (the agent does not ask for the value). Push, deploy both services. Prove: `build_id` equals the commit, a new string in the served bundle, `GET /api/manuscript` ok, image hash right. _Requirements: 12.4_
  - [ ] 10.4 On production: send one feedback entry, read it back from the database, delete it. Prove the rate limit with a forged `X-Forwarded-For` first entry. Remove the test data. _Requirements: 7.8, 11.3_
  - [ ] 10.5 Update README (viewer, the edition licence as the file states it, and that it is not under the project licence if the owner confirms) and the diagram if the data flow changed. Search old names. Record the deploy proof in `docs/deploy-proof.md`. _Requirements: 12.6_
  - **Gate: stop and report to the owner.**
