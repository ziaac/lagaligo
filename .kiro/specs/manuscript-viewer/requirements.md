# Requirements: Manuscript Viewer

Spec 2 of 2 (the first is the orthography engine). The viewer shows one real page of NBG-Boeg 188. The Lontara on it is derived by rule from the Latin of a 2017 scholarly edition, because three vision models tested on this page did not agree with each other and no model reading is used. Each word carries a small honesty marker. All long explanations live on the Disclaimer page. Readers can send feedback. Only code decides readings: the viewer displays what the Engine and the Backend return, and it calls no model.

## Glossary

- **Page file**: the JSON file `resources/manuscript/page-001.json` supplied by the owner (format in design section 2).
- **Page image**: the scan `resources/manuscript/page-001.jpg`.
- **Page text**: the Lontara text in the Page file. Its origin depends on `transcription.status`: `model_draft` (made by a model), `edition_aligned` (derived by rule from an edition's Latin, as in the real page), or `reader_reviewed` (checked by a named reader). No status in use today means a person checked it.
- **Edition Latin**: the Latin word as printed in the edition, stored in `edition_latin`. It is data from the edition. It is not an Engine result.
- **Word**: one box in the Page file with one Lontara string (kind `word`) or one punctuation mark (kind `mark`).
- **Line**: one row of Words.
- **Split word**: a word of the edition that continues across a line break. Its two fragments are two Words with `split` `start` and `split` `end`. The **joined word** is the Page text of the start fragment followed by the Page text of the end fragment.
- **Selection**: one Word, several consecutive Words of one Line (a phrase), or all Words of one Line.
- **Marker**: the small mark next to a Word that shows its honesty tier.
- **Tier**: `proven`, `flagged`, or `out_of_scope`, as in the orthography-engine spec (requirement 6).
- **Context**: the page id, line id, and word ids that a feedback entry refers to.
- **Disclaimer page**: `/:lang/disclaimer`. **Privacy page**: `/:lang/privacy`. **Feedback page**: `/:lang/feedback`.
- **Backend, Frontend, Engine, Lexicon**: as in the orthography-engine spec.

## Requirement 1: One demo page from a supplied file

**User story:** As a learner, I want to see one real manuscript page with its Lontara text on top, so that I can look at the original while I read.

1. THE Backend SHALL load the Page file and the Page image from a fixed folder at start, validate the Page file, and serve the validated page under `/api/manuscript`.
2. THE project SHALL show exactly one page. THE format SHALL carry a page id so that a second page can be added later without a format change.
3. THE Backend SHALL accept `format_version` 1 and 2. Version 2 is version 1 plus the fields in design section 2.3 (status `edition_aligned`, `transcription.method`, `text_source`, `edition_latin`, `split`, `box_approximate`).
4. THE validation SHALL check every rule in design section 2.5 and SHALL report every problem found, not only the first. Unknown fields SHALL make the file invalid.
5. IF the Page file is missing or invalid, THEN THE Backend SHALL still start, SHALL log every problem, SHALL show `manuscript` as `absent` or `invalid` in `GET /api/health`, and SHALL answer manuscript requests with HTTP 503 and a code. THE Frontend SHALL show a clear unavailable state.
6. THE Page file SHALL NOT contain an Engine reading, a candidate, a tier, or a probability. Candidates and tiers come only from the Engine.
7. THE Page file SHALL record where the text comes from. WHEN the status is `edition_aligned`, THE file SHALL carry `transcription.method` and `text_source` (citation, url, licence). THE viewer SHALL NOT call the text confirmed, validated, or reviewed in any place unless the status is `reader_reviewed` with a named reviewer and a date.
8. THE Backend SHALL check the declared image size against the real file. A mismatch SHALL make the Page file invalid.
9. THE Frontend SHALL show the Page image with the Page text of each Word placed on its box, drawn from the Page file data, scaling with the box.
10. THE Frontend SHALL give a control to hide and show the Page text, so that the Page image can be seen without it.
11. THE Frontend SHALL give zoom controls. WHEN the zoomed image is larger than the screen, THE image frame SHALL scroll inside itself and the page SHALL NOT scroll sideways.
12. THE Frontend and the Backend SHALL call no model.

## Requirement 2: Markers, not warnings, on the text

**User story:** As a learner, I want the text to stay clean and each word to carry a small, consistent honesty mark, so that I can read without a wall of warnings.

1. THE Frontend SHALL show one Marker per Word of kind `word`. THE Marker SHALL have a shape and a color, never color alone, and SHALL be the same component everywhere a Word tier is shown.
2. THE Marker tooltip SHALL be one short phrase (at most 8 words) in the selected language, shown on hover and on keyboard focus. THE tooltip SHALL wrap and SHALL NOT overflow its box.
3. THE Frontend SHALL NOT put a sentence of warning, explanation, or limit on or next to the text. THE only text near the page SHALL be: a title, the language switch, the controls, a legend of the three markers (marker, one word, and the count of Words) with a key for the dashed box of an approximate Word box (two words), and a link to the Disclaimer page.
4. THE Backend SHALL compute the Marker tier of each Word. THE Marker tier SHALL be the lowest of: (a) the tier the Engine gives to the Word; (b) the cap of the transcription status: `flagged` for `model_draft` and for `edition_aligned`, no cap for `reader_reviewed`; (c) the cap of the legibility (point 5). Tiers order from high to low: `proven`, `flagged`, `out_of_scope`.
5. A Word with legibility `uncertain`, and each fragment of a Split word (whatever the Engine says about the joined word), SHALL have at most `flagged`. A Word with legibility `unreadable` has no text and SHALL be `out_of_scope` with the reason `not_transcribed`.
6. THE Backend SHALL return a `marker_reason` for each Marker. THE reasons are `engine`, `draft_text`, `edition_aligned`, `uncertain_word`, and `not_transcribed`, with the precedence in design 3.3. WHEN the Engine returns `out_of_scope` for a Word, THE Marker SHALL be `out_of_scope`, THE reason SHALL be `engine`, and the Engine reason SHALL be available in the menu.
7. NO display code SHALL raise a tier. THE Frontend SHALL render the Marker tier it receives and SHALL NOT compute or adjust a tier. A test SHALL prove that the Marker tier is never above the Engine tier, and never `proven` while the status is `model_draft` or `edition_aligned`.
8. THE Marker SHALL be reachable and readable by keyboard and screen reader (accessible name with the tier name and the reason in the selected language).
9. A Word of kind `mark` SHALL be shown as text without a Marker and without Engine candidates. THE counts per tier SHALL count Words of kind `word` only, and the page SHALL show the number of marks separately.

## Requirement 3: What is shown for each word and line

**User story:** As a learner, I want to see the Lontara, the Latin of the edition, and the engine's candidates side by side, so that I can see what each one is and where it comes from.

1. FOR EVERY Word and every Line, THE menu SHALL show three things, each with its own label: the Page text (Lontara), the Edition Latin, and the Engine candidates.
2. THE Edition Latin SHALL be shown exactly as stored (no case change, no normalization) with a short source label in the selected language (for example "Edition 2017"). THE label SHALL name the source, and the full citation and licence SHALL be on the Disclaimer page. (Amended 2026-12-02: the source is named in the label of the block, "Latin of the 2017 edition", instead of a separate chip.)
3. THE Edition Latin SHALL NOT be compared with the Matthes spelling or with the candidates, by code or by display, in this spec. No match mark, no score, and no "agrees" text SHALL appear.
4. THE Engine SHALL remain the only producer of candidates and tiers. THE Edition Latin SHALL NOT enter the Engine, the ranking, or the evidence.
5. FOR a Line, THE menu SHALL show the Edition Latin of its Words in order and the Page text of the Line, and the result of each Word separately. A Split word SHALL show a short indicator "continues on the next line" or "continued from the previous line".
6. FOR a Split word, THE Edition Latin SHALL show the whole edition word on both Lines, as stored. THE Backend SHALL join the Page text of the two fragments (start first, then end) into one word and the Engine SHALL decode that whole word. THE menu of either fragment SHALL show the candidates of the whole word, with a short note that the word is split across two lines. THE two fragments SHALL show the same candidates and the same Engine tier. The Marker of each fragment SHALL be at most `flagged` (requirement 2.5).
7. THE menu SHALL NOT give a meaning or a translation for a Word, a phrase, or a Line.

## Requirement 4: Disclaimer and limits page

**User story:** As a reader or judge, I want one page that states where the data comes from and what is not validated, so that the product is honest without cluttering the viewer.

1. THE Frontend SHALL provide the Disclaimer page at `/:lang/disclaimer` in English (default) and Indonesian.
2. THE Disclaimer page SHALL have these sections in this order: what the app is, where the data comes from, what is not validated, what the app does not claim, and how to read the markers.
3. THE section "where the data comes from" SHALL state at least: the source of the page image and its rights; the source, citation, and licence of the edition text as given in the Page file and in `resources/README.md`; that the Lontara of the page is derived by rule from the edition Latin; that word boxes are shares of the line and not measured (`box_approximate`); that line boundaries can be off by a few syllables; that three vision models tested on this page did not agree with each other, with the similarity range from `resources/README.md`, so no model reading is used.
4. THE section "what is not validated" SHALL state at least: no human audit of any data; the page text, the line cut, and the derived Lontara have not been checked by a reader of Lontara; the vowel signs e and acute e and the name "Tappu" are not confirmed by a reader of Lontara; the letter VA stays flagged; the Matthes mapping table is derived from data and has not been reviewed by a Lontara reader.
5. THE section "what the app does not claim" SHALL state at least: it does not read arbitrary manuscripts; it does not segment unspaced text; it does not give the meaning of sentences; glosses are machine translations of the Dutch headword; the final consonant set is `ng` only and a glottal stop is out of scope, not wrong; rank order without evidence is a fixed rule and not a likelihood; the edition spelling and the Matthes spelling are not compared by the app.
6. EVERY statement and number on the page SHALL come from `docs/engine-known-limits.md`, `resources/README.md`, `docs/engine-measurements.md`, `.kiro/steering/product.md`, or the Page file metadata. THE design SHALL list the source of each statement. A test SHALL check that every number on the page appears in one of those sources. THE page SHALL NOT name the tested models.
7. THE page SHALL exist in both languages with the same keys and the same numbers, and SHALL NOT claim that a Lontara reader reviewed anything.
8. THE page SHALL show the image source, the text source, and their licences from the Page file, as the Page file states them.

## Requirement 5: Privacy page

**User story:** As a reader, I want to know what the feedback form stores, so that I can decide whether to write.

1. THE Frontend SHALL provide the Privacy page at `/:lang/privacy` in English (default) and Indonesian, short, in plain language.
2. THE page SHALL state what is stored with a feedback entry (kind, text, optional contact, optional context, language, time) and what is not stored (address, user agent, name). THE page SHALL state that only a keyed hash of the address is kept for 24 hours for the rate limit, and that entries are kept until the owner deletes them.
3. THE page SHALL state that the feedback form sets no cookie, and that the language choice is remembered in the browser by a cookie (as `langCookie` does today).
4. EVERY statement SHALL be true of the code. A test SHALL check the stored columns against the statement (design 7.7).

## Requirement 6: Footer links on every page

1. THE Frontend SHALL show a footer on every page under `/:lang` with the links "Disclaimer and limits", "Privacy", and "Reader feedback", in one row with equal style.
2. THE footer SHALL be one component used by the layout.
3. THE footer links SHALL keep the selected language in the URL, and the footer SHALL stay inside the screen at 390 px, wrapping its links when needed.
4. THE footer SHALL NOT link to a page that does not exist.

## Requirement 7: Reader feedback page and endpoint

**User story:** As a reader, I want to tell the project about a wrong reading or a wrong line boundary without giving my name, so that the project can improve.

1. THE Frontend SHALL provide the Feedback page at `/:lang/feedback` with a form: kind, free text, automatic context, and an optional contact field.
2. THE kinds SHALL be: reading correction (`reading`), line reading (`line_reading`, a wrong line boundary or a wrong Lontara or Latin of a line), translation correction (`translation`, a correction of a gloss), suggestion (`suggestion`), and other (`other`).
3. THE form SHALL NOT require a name or an email. THE contact field SHALL be optional and SHALL carry an (i) that says what is stored and for how long.
4. THE free text SHALL be 10 to 2000 characters after trimming. THE form SHALL show the counter and the limit, and the Backend SHALL enforce the same limits. THE contact SHALL be at most 200 characters.
5. THE Context SHALL be filled from ids in the URL (page, line, word ids, and optionally the kind) and shown in the form as a short readable summary (line number, the Page text and the Edition Latin of the word) with a control to remove it. THE URL SHALL carry no personal data and no free text.
6. THE Backend SHALL validate that a given Context exists in the loaded page and that the word ids belong to the line. An unknown id SHALL be rejected with a code.
7. THE Backend SHALL expose `POST /api/feedback`, with a body limit of 8192 bytes, and SHALL store the entry in PostgreSQL (`dbpg`) with runtime queries and bind parameters.
8. THE Backend SHALL limit submissions per client address. It SHALL store only a keyed hash of the address (HMAC with a secret from an environment variable), never the address. THE limit SHALL count every attempt, accepted or rejected (design section 5).
9. WHEN the limit is reached, THE Backend SHALL answer HTTP 429 with a code and a retry time, and THE Frontend SHALL show a clear message in the selected language.
10. THE form SHALL contain a honeypot field that real users do not see and cannot reach by keyboard or screen reader. WHEN the honeypot is filled, THE Backend SHALL store nothing, return the same answer as a success, and log the event without the content.
11. WHEN an entry is stored, THE Backend SHALL read it back and only then answer success. THE Frontend SHALL show a clear confirmation and clear the form.
12. IF storing fails, THEN THE Backend SHALL log the cause and answer HTTP 503, and THE Frontend SHALL keep the text and say that the entry was not saved.
13. THE stored text SHALL be shown only as plain text. THE entry SHALL NOT contain the address, the hash, or the user agent.
14. THE Backend SHALL use no model and no third-party service for feedback. No new account or service is created.

## Requirement 8: Click menu on words, phrases, and lines

**User story:** As a learner, I want to click a word, a phrase, or a line and see what it is and how it can be read, so that I understand the ambiguity.

1. WHEN a user activates a Word, THE Frontend SHALL open a small menu for it. THE menu SHALL show the things of requirement 3.1, the Marker with its tier name and one short phrase from its reason, the Engine candidates with the reason of each (lexicon evidence or fixed rule) and their tier, and the actions "Open in translator", "Send feedback", and "Report a wrong boundary or reading".
2. THE candidate list SHALL come from the same endpoint and be shown with the same components as the translator. THE candidate count SHALL be capped as in the Engine spec (requirement 4.4), the menu SHALL show how many exist and whether the list was cut, and SHALL offer the full list in the translator.
3. WHEN the Engine returns `out_of_scope` or a failed word, THE menu SHALL show it as out of scope with its reason. THE menu SHALL NOT hide it and SHALL NOT show an empty list as if it were a result.
4. WHEN the order of candidates is only the fixed rule (no evidence), THE menu SHALL say so in one short phrase. THE full explanation SHALL be on the Disclaimer page.
5. A user SHALL be able to extend the Selection to the next or previous Word of the same Line with controls in the menu, and to select a whole Line with the line number control. A multi-word Selection SHALL show each Word's result separately.
6. THE action "Open in translator" SHALL open `/:lang/translate` in Lontara mode with the Selection text in the existing query, in the same language. Words of kind `mark` and `unreadable` Words SHALL NOT be sent.
7. THE action "Send feedback" SHALL open the Feedback page with the Context ids in the URL.
8. THE action "Report a wrong boundary or reading" SHALL open the Feedback page with the kind `line_reading` and the page, line, and word ids filled.
9. THE menu SHALL work with a keyboard: Tab reaches the Words in reading order, Enter and Space open the menu, arrow keys move between Words, Escape closes the menu and returns focus to the Word, and focus stays inside an open menu.
10. THE menu SHALL work on a touch screen: Words and Line controls SHALL have touch targets of at least 44 px. WHEN the zoom makes boxes too small, THE Frontend SHALL give a list view of the same Lines and Words that opens the same menu.
11. AT 390 px width, THE menu SHALL be a bottom sheet inside the screen, SHALL scroll inside itself, and SHALL cause no horizontal overflow on the page.
12. THE menu SHALL use no browser-native dialog, alert, or default control. WHILE the menu loads, THE Frontend SHALL show a skeleton with the shape of the result.
13. THE menu SHALL fetch candidates only for the Words in the Selection (at most 32).

## Requirement 9: Limits move from the translator page to the Disclaimer page

1. THE translator page SHALL no longer show the limits panel. THE panel text SHALL live on the Disclaimer page, with the same statements (the final consonant set is `ng` only and the glottal stop is out of scope, glosses are machine translations, the order without evidence is a fixed rule).
2. THE translator page SHALL keep the tier badges, the per-result reasons, and the "order is only a fixed rule" statement, and SHALL show a link to the Disclaimer page in its toolbar.
3. THE API SHALL keep stating the final consonant set limit as in the Engine spec (requirement 4.10). THE Engine spec text for 4.10 and 6 SHALL be amended to say that the UI states it on the Disclaimer page, and the amendment SHALL be recorded with its reason.
4. THE component and the translation keys of the removed panel SHALL be deleted when unused, and the parity test SHALL still pass.

## Requirement 10: Language and layout rules

1. EVERY visible string SHALL live in `en.json` and `id.json` with the same keys. A test SHALL fail when a key exists in only one file.
2. THE new pages SHALL use breadcrumbs, skeletons for loading, and the (i) tooltip for explanations. THE new pages SHALL use no left border on boxes and no em dash.
3. THE language switch SHALL be visible on every new page and SHALL keep the path, the query, and the Context.
4. THE new text SHALL cause no mixed-language UI. THE real-browser mixed-language check SHALL cover the new pages in both languages. THE page data (Lontara, Edition Latin, citation) is data and is shown as stored.
5. THE Marker, the footer, the menu, and the feedback form SHALL each be one component reused wherever the job appears.

## Requirement 11: Security and privacy

1. THE Backend SHALL read the secret for the address hash from an environment variable. IF the variable is missing, THEN THE Backend SHALL create a random secret for the process, log a warning without the value, and continue (limits then reset at restart).
2. THE Backend SHALL send no request to a third party for feedback or for the page.
3. THE Frontend proxy SHALL forward the client address header only in a form that the Backend can trust (design section 6), and the Backend SHALL ignore client-supplied values it cannot trust.
4. NO secret value, address, or hash SHALL appear in a log line, an API answer, a URL, or the repository.
5. THE project owner reads feedback directly in the database. No admin page or public listing of feedback exists.

## Requirement 12: Quality gates

1. All tests SHALL run in Docker with `scripts/test.ps1`: Backend unit and database tests (fixtures for format versions 1 and 2, and the real Page file), Frontend tests.
2. THE tests SHALL include: the validator accepts a good v1 file, a good v2 file, and the real Page file, and rejects each rule in design 2.5 (one test per rule); the marker tier is never above the Engine tier and never `proven` for `model_draft` or `edition_aligned`; feedback limits, honeypot, read-back, rate limit by hash, no address in the tables; Disclaimer numbers appear in the sources; i18n parity.
3. A real-browser check (Playwright, as in `scripts/shots`) SHALL prove: the keyboard path (Tab, Enter, arrows, Escape), a touch tap, and no horizontal overflow at 390 px on the viewer, the menu, the feedback page, the Disclaimer page, and the Privacy page, in both languages.
4. BEFORE a deploy, tests pass. AFTER a deploy, the new `build_id` and a new string in the frontend bundle SHALL prove the new code runs (as in the Engine spec requirement 1.6), and the real page SHALL load from production.
5. THE em dash scan and the secret scan SHALL pass before every push. THE `git ls-files` check SHALL confirm that the Page file and the Page image are the files the owner supplied and that no feedback data is in the repository.
6. THE README SHALL be updated with the viewer. IF the data flow changed, THEN the diagram SHALL be updated. Old names SHALL be searched and fixed. THE README SHALL name the licence of the edition text as the Page file states it, and say that it is not covered by the project licence (see design section 11, question 1).
