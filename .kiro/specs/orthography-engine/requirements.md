# Requirements: Orthography Engine

Spec 1 of 2 (the second is the manuscript viewer). The engine converts between Latin and Lontara, ranks reading candidates with lexicon evidence, and labels every result with an honesty tier. Only code decides readings. No model is called at run time.

## Glossary

- **Engine**: the Rust library crate `lagaligo-engine` in `codes/engine`. Pure: no I/O, no network, no database, no clock, no randomness.
- **Backend**: the Rust service "backrust" in `codes/backend`. A thin HTTP layer over the Engine that reads PostgreSQL.
- **Frontend**: the React Router app "frontrouter" in `codes/frontend`.
- **Lexicon**: the 8,598 entries and 18,760 readings in `resources/lexicon/lexicon.jsonl`, loaded into PostgreSQL.
- **Matthes spelling**: the Latin spelling printed in the 1874 Matthes dictionary (circumflex, tilde, acute, "oe", and so on). Not modern Bugis spelling.
- **Mapping table**: the explicit, reviewed table that maps each Matthes symbol sequence to an orthographic unit and a Lontara component.
- **Tier**: one of `proven`, `flagged`, `out_of_scope`.
- **Candidate**: one possible Latin reading of a Lontara word.
- **Evidence**: a Lexicon reading whose normalized Latin form equals a candidate.
- **Skeleton**: the first deployable slice: frontend, backend with one health endpoint reading PostgreSQL, running locally and on Dokploy.

## Requirement 1: Skeleton first

**User story:** As the project owner, I want an empty but fully deployed system before any feature, so that infrastructure risk is gone early.

1. WHEN a developer runs the documented Docker Compose command, THE system SHALL start the Frontend, the Backend, and a local PostgreSQL, without requiring Rust or Node on the host.
2. WHEN a client requests `GET /api/health`, THE Backend SHALL query PostgreSQL and return the service version, the schema version read from the database, and a database status.
3. IF PostgreSQL is unreachable, THEN THE Backend SHALL return HTTP 503 with a status of `db_unavailable` and SHALL log the cause.
4. WHEN the Skeleton is deployed to Dokploy, THE system SHALL serve the Frontend at `https://lagaligo.zia.ac` with a valid HTTPS certificate, and the Frontend SHALL display the result of the health endpoint.
5. THE Skeleton SHALL be deployed and verified before any feature task starts.
6. WHEN a deployment finishes, THE team SHALL prove that the running Backend and the running Frontend are the new build by checking a changed value in each (not by trusting a "deployed" message).
7. THE system SHALL keep all secrets (such as `DATABASE_URL`) out of the repository and supply them only as environment variables.

## Requirement 2: Explicit Matthes mapping

**User story:** As a reader of the lexicon, I want the Matthes spelling mapped by a visible table, so that nothing is guessed.

1. THE Engine SHALL load the Mapping table from a versioned data file embedded at build time.
2. THE Mapping table SHALL give each row a status, a short note, and the number of lexicon readings with `lontara_status = agree` that support it (the support count). The support count SHALL be recorded in the data.
3. A row SHALL have the status `proven` only if (a) the Unicode character name of its Lontara component matches the romanization in `letters.csv`, and (b) its support count is at least 1. The status SHALL be computed from these two recorded facts and SHALL NOT be set by decision alone. Only consonant letters (not prenasalized) with the vowels a, i, u, or o can qualify.
4. THE Mapping table SHALL give the status `flagged` to every other row: the vowel signs e and ae and the Latin symbols e, acute e and their variants, prenasalized letters, final and section marks, and every Matthes spelling rule that was derived from lexicon data. Each flagged derived row SHALL carry the note "flagged: derived from data, not reviewed by a Lontara reader".
5. THE system SHALL NOT state or imply that the Mapping table has been reviewed by a reader of Lontara. IF a reader reviews a rule later, THEN the review SHALL be recorded as a per-rule status update with reviewer and date.
6. WHEN the Engine meets a symbol that is not in the Mapping table, THE Engine SHALL return `out_of_scope` for that word and SHALL name the unmapped symbol. THE Engine SHALL NOT guess.
7. THE Engine SHALL treat precomposed and combining forms of the same Latin symbol (NFC and NFD) as identical.
8. THE project owner MAY check samples of the table. A sample check SHALL be recorded as a dated note and SHALL NOT change any status.
9. A test SHALL check that the Engine's letter data equals `resources/lontara-letters/letters.csv` (the 145 rows, code points included).

## Requirement 3: Latin to Lontara

**User story:** As a learner, I want to type a word in Latin and see its Lontara, so that I can practice writing.

1. WHEN given a Latin word, THE Engine SHALL return exactly one Lontara string built only from code points in U+1A00 to U+1A1F.
2. WHEN the Latin word contains a final consonant, THE Engine SHALL omit it from the Lontara output, and SHALL list the omitted consonant in the result so the user can see what Lontara does not write.
3. WHEN the Latin word contains a geminated consonant, THE Engine SHALL write the consonant once, and SHALL list the omitted gemination in the result.
4. WHEN a prenasalized consonant sequence (for example mp, ngk, nr, nc) occurs, THE Engine SHALL use the matching prenasalized letter.
5. THE Engine SHALL return the same output for the same input on every run and on every platform.
6. THE Engine SHALL accept input of at most 64 characters per word and SHALL return `out_of_scope` with a reason for longer input.
7. WHEN a Latin run has more than one Lontara outcome in the Mapping table (a `variable` row), THE Engine SHALL return the outcome with the highest support as the Lontara string, and SHALL list every other outcome as an alternative with its support and share. WHEN two outcomes have equal support, THE Engine SHALL choose by a fixed order so the result stays deterministic.

## Requirement 4: Lontara to ranked Latin candidates

**User story:** As a learner, I want several possible readings of a Lontara word, ranked, so that I understand the ambiguity.

1. WHEN given a Lontara word, THE Engine SHALL return a list of candidates, each a Latin reading in normalized Matthes spelling.
2. THE Engine SHALL generate candidates by choosing, at each syllable boundary and at the word end, either no final consonant or one final consonant from the allowed set in the Mapping table, including gemination of the next syllable's consonant.
3. FOR EVERY candidate, THE Engine SHALL verify in the forward direction that the input Lontara is one of the outcomes that the Mapping table gives for that candidate (the result of encoding it, or one of the outcomes it lists for a variable run or vowel, in any combination). THE candidate SHALL record whether the input is exactly the result of encoding it (`exact`) or only one of the listed outcomes (`via_alternative`). A candidate that fails this check SHALL NOT be returned.
4. THE Engine SHALL return at most N candidates (default 50) and SHALL set `truncated = true` whenever candidates were cut. THE Engine SHALL NOT silently drop candidates.
5. THE candidate list SHALL contain no duplicates and SHALL have a stable order.
6. IF the input contains a character outside the Lontara table, THEN THE Engine SHALL return `out_of_scope` for that word, name the character, and return no candidates.
7. IF the input has no spaces and is longer than 24 syllables, THEN THE Engine SHALL return `out_of_scope` with the reason "word segmentation is not attempted".
8. WHEN the input contains several words separated by spaces or by the Lontara marks U+1A1E and U+1A1F, THE Engine SHALL process each word independently, in order, and SHALL keep each word's result separate.
9. THE set of final consonants used for candidates SHALL contain only consonants that have support in the Mapping table (currently `ng` only). THE Engine SHALL NOT add a final consonant without support in the data.
10. THE UI and the API SHALL state that this set is only what appears in Matthes's spelling, which may not mark the glottal stop. A candidate that would need a glottal stop, or any other final consonant outside the set, SHALL be reported as out of scope, and SHALL NOT be called wrong. (Amended 2026-11-30 by the manuscript viewer spec, requirement 9: the UI states this on the Disclaimer page `/:lang/disclaimer`, linked from the footer of every page and from the translator toolbar.)
11. WHEN the number of possible readings of a word is more than 100,000, THE Engine SHALL return `out_of_scope` with the reason `too_many_readings` and the count. THE Engine SHALL NOT sample or guess. WHEN a Lontara letter has no rule at its position (for example a word-initial prenasalized letter), THE Engine SHALL return `out_of_scope` and name the letter and the position.

## Requirement 5: Ranking and lexicon evidence

**User story:** As a learner, I want candidates that appear in a real 19th-century dictionary to rise to the top, with the proof shown.

1. THE Backend SHALL look up Lexicon readings whose normalized Latin gives the input word as one of its Lontara outcomes (not only the best outcome), at most 200 readings per word, and SHALL pass them to the Engine as plain data. WHEN more readings exist, THE response SHALL say so. WHEN the Lexicon cannot be read, THE response SHALL say that evidence was unavailable and the Engine SHALL still answer without it.
2. THE Engine SHALL rank candidates by this order: (a) has Lexicon evidence, (b) strength of the evidence, (c) fewer inserted final consonants, (d) lexicographic order of the Latin string as the last tie-break.
3. THE strength of evidence SHALL be derived only from stored fields (for example `latin_confidence`, `lontara_status`) by a documented fixed rule.
4. THE system SHALL NOT present the ranking as a probability or percentage.
5. WHEN a candidate has evidence, THE result SHALL include for each supporting reading: the Dutch headword, the printed page number, the gloss in both languages, and the reading's statuses.
6. WHEN a candidate has no evidence, THE result SHALL say "not found in the Lexicon" and SHALL NOT mark it as wrong.

## Requirement 6: Honesty tiers

**User story:** As a user, I want to know what is proven, what is only flagged, and what the method cannot say.

1. THE Engine SHALL attach a consistency tier to every word result and every candidate:
   - `proven`: re-encoding matches the input and every mapping row used has status `proven` (so the input must use only plain letter-level syllables whose rows qualify under Requirement 2.3).
   - `flagged`: re-encoding matches the input but at least one mapping row used is `flagged`. Every word that needs a Matthes spelling rule is `flagged`.
   - `out_of_scope`: the Engine cannot process the input.
2. THE evidence for a candidate SHALL always carry the tier `flagged` and a statement that the Lexicon has not been audited by a person. Lexicon evidence SHALL NEVER raise a tier to `proven`.
3. THE Engine SHALL NOT claim that a candidate is the correct word in context. `proven` means orthographically consistent only.
4. WHEN a result depends on the vowel sign e or ae, THE tier SHALL be at most `flagged`.
5. THE UI SHALL show a tier badge on every result, and SHALL show the limits of the method in a visible place, in both languages. (Amended 2026-11-30: the visible place is the Disclaimer page, linked from the footer of every page and from the translator toolbar. The tier badges, the reasons, and the fixed-rule statement stay on each result.)
6. THE UI SHALL state, in both languages, that glosses are machine translations of the Dutch headword and not definitions of the Bugis word. (Amended 2026-11-30: stated on the Disclaimer page and in the (i) of every gloss.)
7. WHEN the stored Lontara of a Lexicon reading differs from the Engine's encoding of its Latin form, THE system SHALL record the mismatch and SHALL show it as `flagged`. It SHALL NOT be hidden.
8. WHEN a syllable row is flagged with `name_mismatch` (for example the letter VA), THE data SHALL record the exact reason and THE UI SHALL show it in both languages: the Unicode name of the letter differs from the romanization in `letters.csv`, the lexicon pairs it with a Latin spelling with the recorded support count, the support shows consistency of the model readings and not correctness, and no Lontara reader has reviewed it. THE system SHALL NOT state that the reading is certainly correct, and SHALL NOT make an exception to the name rule because the support is large.
9. THE UI SHALL show the thresholds used by the Mapping table (minimum occurrences 3, low support below 10, variable share below 90%) and SHALL say that they are choices that can be changed.

## Requirement 7: Lexicon in PostgreSQL

**User story:** As the owner, I want the lexicon loaded safely and repeatably.

1. THE system SHALL store the Lexicon in PostgreSQL tables defined by versioned migrations.
2. WHEN the import runs, THE system SHALL read `resources/lexicon/lexicon.jsonl` and load all entries and readings in one transaction.
3. WHEN the import runs again with the same file, THE system SHALL leave the database in the same state (idempotent) and SHALL report that nothing changed.
4. WHEN the import runs with a changed file, THE system SHALL update changed rows, add new rows, and remove rows no longer in the file.
5. IF any line of the file is invalid, THEN THE import SHALL abort without changing the database, and SHALL name each invalid line number and reason.
6. WHEN the import finishes, THE import SHALL read back row counts from the database and compare them with the counts in the file, and SHALL fail if they differ.
7. THE import SHALL keep entries that have no readings, and SHALL keep entries with no gloss, without inventing values.
8. THE import SHALL NOT require a database at compile time. All SQL SHALL use runtime queries with bound parameters.
9. THE import SHALL use the Engine to compute the normalized Latin form and the engine-encoded Lontara of each reading, so that one implementation serves import and runtime.

## Requirement 8: HTTP API

1. THE Backend SHALL expose `GET /api/health`, `POST /api/encode`, and `POST /api/decode`.
2. THE Backend SHALL validate input size and shape at the boundary and SHALL return HTTP 400 with a machine-readable error code on invalid input.
3. THE Backend SHALL cap request body size, number of words, and word length.
4. THE Backend SHALL return glosses in both languages (`gloss_en`, `gloss_id`, and flags for which are empty). THE Frontend SHALL choose which to show.
5. THE Backend SHALL NOT call any model or any external service to decide a reading.
6. THE Backend SHALL log failures with their cause and SHALL NOT swallow errors.

## Requirement 9: Language switching

**User story:** As an English or Indonesian reader, I want the whole interface in my language and the choice to stick.

1. THE Frontend SHALL offer English and Indonesian, with English as the default.
2. THE Frontend SHALL show a language switch that is visible on every page.
3. THE URL SHALL carry the language as the first path segment (`/en/...`, `/id/...`).
4. WHEN a user opens `/` without a language, THE Frontend SHALL redirect to the remembered language, and to `/en` if none is remembered.
5. WHEN a user switches language, THE Frontend SHALL stay on the same page and keep the page's own parameters (for example the query text), and SHALL remember the choice in the browser.
6. WHEN a user opens a shared link with a language prefix, THE Frontend SHALL render in that language regardless of the remembered one.
7. THE Frontend SHALL load all UI text from one translation file per language (`en.json`, `id.json`). THE components SHALL contain no literal UI text.
8. A test SHALL fail if any translation key is present in one language file and missing in the other, if any value is empty, or if the placeholders of a key differ between languages.
9. A test SHALL fail if any translation value contains an em dash.
10. THE Frontend SHALL NOT mix languages within one page. Only dictionary content that exists in one language only is shown in the other, with a clear label.

## Requirement 10: Gloss language

1. WHEN the selected language is English, THE Frontend SHALL show `gloss_en`. WHEN it is Indonesian, THE Frontend SHALL show `gloss_id`.
2. IF the selected language's gloss is empty and the other is not, THEN THE Frontend SHALL show the other language's gloss with a label naming that language, for example "Indonesian only".
3. IF both glosses are empty, THEN THE Frontend SHALL say that no gloss exists. THE Frontend SHALL NOT make one up.
4. WHEN `gloss_unsure` is true, THE Frontend SHALL mark the gloss as uncertain.
5. THE Dutch headword SHALL always be shown with its gloss.

## Requirement 11: Quality gates

1. THE Engine SHALL have property-based tests for the correctness properties in the design document.
2. THE Engine tests SHALL run inside Docker with one short command.
3. THE system SHALL include a measurement report (not a pass/fail gate) of how many agreeing Lexicon readings the Engine reproduces exactly, with the mismatches listed.
4. THE UI SHALL follow the UI rules in `.kiro/steering/rules.md` (no native dialogs, skeletons for loading, breadcrumbs, (i) tooltips, no left borders, one component per job).
5. THE repository SHALL contain no em dash in any file.

## Out of scope for this spec

The manuscript page viewer and line-by-line reading flow (spec 2). Training or running any model. Word segmentation of unspaced text. Meaning of sentences. Third-party books or dictionaries as data. Accounts and login.
