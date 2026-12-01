# Design: Learning path

## 1. Findings before the design (checked on 2026-12-01)

- The lexicon has the two stems of the test words. Decoding ᨒᨚ gives the reading `lô` with evidence that includes Willen, p. 1110. Decoding ᨕᨋᨙ gives `anrê` with evidence that includes Spijs, p. 1061. The whole words ᨆᨙᨒᨚᨀ (12 readings) and ᨆᨋᨙ (2 readings) have no evidence today. So the finder has real work to do on both.
- `anrê` has 36 evidence entries, many of them not about food (for example "Beboeten", "Brand"). The lexicon is noisy. The meaning line already shows "see all", and the splits must not show more than the first meanings.
- `letters.csv` has 145 rows: 138 syllables (23 letters by 6 vowels), 5 vowel signs, 2 marks. `audio_manifest.csv` has 138 rows, all with `reviewed=yes`, `speaker_code=A`, `audio_source=human`. The 138 WAV files together are 10.7 MB. Every `validated` value of `letters.csv` is `no`.
- `page-001.verses.json`: format 1, 43 verses, title at line 1, 25 verses on one line and 18 on two lines, line numbers 2 to 22, no empty text.
- The Reader has no reading for six words of the demo page that begin with a prenasalized letter (`MPA`, `NRA`, `NYCA`). Rule 3 of the reading rules must say so.
- The modern spelling test showed 79 of the 218 words without lexicon evidence. The finder aims at some of these.

## 2. Names and routes

| Today | After |
|---|---|
| `routes/translate.tsx`, `/:lang/translate` | `routes/read.tsx`, `/:lang/read`. A route `translate` stays only as a redirect (301) that keeps the query. |
| keys `translate.*`, `nav.translator`, `home.translate` | keys `read.*`, `nav.reader`, `home.reader` (the values are "Words and sentences" and "Kata dan kalimat", after a second rename by the owner on 2026-12-02; the first names were "Lontara reader" and "Pembaca Lontara") |
| `translatorHref` in `lib/viewer.ts` | `readerHref`, same query |

- A test reads both language files and fails when a UI string names the tool "translator", "penerjemah" or "terjemahan" (the word "translation" and "terjemahan" stay allowed for the edition translation: the test allows them only in keys under `verse.` and `match.`).
- The README and `product.md` change in the last task (Requirement 8.6). A search for the old name runs over the README, docs, specs, scripts and the i18n files, and the list of what changed is in the report.

## 3. Home page (Requirement 2)

```
            [ logo with name ]
   UNESCO sentence (as now)
   [1 Letters and sounds] [2 Reading rules] [3 Read the La Galigo manuscript]
                 Words and sentences (small link)
```
- `routes/home.tsx`: three `StepCard` components (`ol` of `li`), each with `step-number`, title, one line, and a link. Step 1 has no link while `LETTERS_READY` is false (a constant that the letters task sets to true). It shows "Coming soon". No other file decides it.
- At 390 px the cards stack. The cards use the existing `.result-card` surface, not a card in a card. The "Words and sentences" link is a `link-button`.
- The header nav gets the three steps and the Reader, in the same order. The footer stays (disclaimer, privacy, feedback, status dialog).

## 4. Letters and sounds (Requirement 3), specified only

- Data: the backend reads `letters.csv` and `audio_manifest.csv` from the image at start (the engine already embeds the letter rows). `GET /api/letters` gives the 138 syllables: key, text, romanization (`roman`, `roman_unconfirmed`), tier from the engine, `audio` (true when the key is in the manifest). It gives the speaker information once (speaker code, source, reviewed, review note).
- Audio: `GET /api/letters/audio/{key}` answers `audio/wav` from a map that is built from the manifest at start. A key that is not in the map answers 404 with the usual error body. The path is never built from the request. `Cache-Control: public, max-age=86400`, and the SHA-256 of the manifest as ETag.
- The Dockerfile of the backend copies `resources/lontara-letters/audio/` (10.7 MB), `audio_manifest.csv` and `letters.csv`. The Dokploy Watch Paths of backrust must then also have `resources/lontara-letters/**` (the owner adds it, as before).
- Frontend: `routes/letters.tsx`, a `SyllableTable` (grid of 23 rows by 6 columns; the heading row has the vowels), `SyllableButton` (a button with `aria-label` "ᨀ ka"), and one `useSyllableAudio` hook that owns a single `Audio` object, stops the clip that plays when another starts, and never plays by itself. A click on a cell whose clip fails to load shows a small line under the table (not an alert) and logs the cause.
- Tiers: each cell shows `TierIcon` as received. A cell of the e or ae column has `roman_unconfirmed`, so its icon carries the sentence about the unconfirmed vowel sign. The name "Tappu" appears where letters.csv or the product notes name it, with the flagged icon.
- At 390 px the table is a grid of 6 columns with small cells (about 56 px each). If it does not fit, it scrolls inside its own box. The page itself never scrolls sideways (the real-browser check measures it).
- Tests: the key list equals the manifest; a key with `..`, `/`, `%2f` or an unknown name answers 404; the response is `audio/wav` with the bytes of the file (hash equal to `sha256` in the manifest); every one of the 138 syllables is in the page; the e and ae cells have the flagged icon; no autoplay (no `autoplay` attribute, no `play()` outside a click handler, by a source test).

## 5. Reading rules (Requirement 4)

- `routes/rules.tsx`, three `RuleBlock` components, each with a title, up to three sentences from the language files, and a list of `ExampleLink` (a link to `/:lang/read?mode=lontara&text=...`).
- Examples live in one file `lib/rule-examples.ts` as data: `{ rule, lontara, edition_latin, why }`. They are chosen by the tests of this task from `page-001.json` by running the engine, not by hand, and are written down only after the check:
  - rule 1 (final consonants): a word whose readings include a final `ng` that Lontara does not write (for example from `ronnang` or `limpengié` if its Lontara reads so);
  - rule 2 (doubled consonants): `pammulanna` of line 1. The text says: 16 readings, because the doubled m and n are not written;
  - rule 3 (prenasalized letters): a word of the page with a prenasalized letter inside the word that the Reader reads, and one word that begins with one (for example `mpunga`) that the Reader marks out of scope, shown on purpose.
- A test per example checks: its Lontara is a word of `page-001.json`; the claim holds in the engine output (an omitted letter of the named kind in some reading, or the out of scope reason `NoReadingForLetter` for the initial prenasalized letter); `edition_latin` is shown next to it as given.
- Flagged icons stand where a statement rests on the unconfirmed vowel signs. A tooltip says that nobody who reads Lontara has reviewed the page.

## 6. Prefix, suffix and clitic finder (Requirement 5)

### 6.1 Data

`codes/engine/data/affix_map.csv`, columns: `rule_id, kind, lontara, latin, meaning_en, meaning_id, source, status, note`. `kind` is `prefix`, `suffix` or `clitic`. `source` is `convention`. `status` is `flagged`. A meaning that the materials do not state is the empty string, and the UI says "meaning not stated". The file also holds two settings as comment-free rows of kind `setting`: `max_prefixes=1`, `max_tails=2`, `single_syllable_min_weight=3` (with the reason in `note`).

Draft Lontara forms (to be checked against the engine, each form must parse as whole syllables, a form that does not stays out and is reported):

| Rule | Lontara |
|---|---|
| ma-, maq-, mak- (one form) | ᨆ |
| me- | ᨆᨙ |
| pa- | ᨄ |
| ri- | ᨑᨗ |
| ta- | ᨈ |
| si- | ᨔᨗ |
| ka- | ᨀ |
| na- (he, she) | ᨊ |
| u- (I) | ᨕᨘ |
| mu- (you) | ᨆᨘ |
| -i | ᨕᨗ |
| -eng | ᨕᨛ |
| -ang | ᨕ |
| -ka, -kaq (I) | ᨀ |
| -ko, -ki, -ni, -na, -mu, -ku, -ta | ᨀᨚ, ᨀᨗ, ᨊᨗ, ᨊ, ᨆᨘ, ᨀᨘ, ᨈ |
| -é | ᨕᨙ |

Rules with the same Lontara form (ma-, maq-, mak-; -ka, -kaq) are one split with the names joined, because Lontara cannot tell them apart. This is the same lesson as the reading of final consonants. Nasal changes of a prefix before a stem (mang-, mam-) are out of scope and are named so in `docs/affix-rules.md`.

### 6.2 Engine

New module `affix.rs`, pure, like `modern.rs`.

```
propose_splits(table: &AffixTable, mapping: &MappingTable, word: &str) -> Vec<SplitProposal>
SplitProposal { prefix: Option<RuleRef>, tails: Vec<RuleRef>, stem: String, carrier: bool }
accept_splits(table, proposals, evidence_for: &dyn Fn(&str) -> Vec<EvidenceReading>) -> Vec<Split>
```
- `propose_splits` parses the word into syllables with `parse_word`. For each prefix option (none, or each prefix rule whose form is the start of the syllable list and leaves at least one syllable), it takes the rest, and builds two stems: the rest as written, and, only after a prefix, the rest with ᨕ put in front (skipped when the rest already starts with the letter A). Then it removes up to `max_tails` tail rules from the end, each whole-syllable match, never leaving an empty stem. A stem and its pieces are one proposal. The same stem with the same pieces is kept once. The number of distinct stems is capped at `MAX_STEMS` (64); a cap that is reached is reported in the result, never silent.
- `accept_splits` gets the evidence of each stem as data, decodes the stem with `decode_word` and its evidence, and accepts the stem when its top evidence candidate exists and, for a stem of one syllable, has an evidence weight of at least `single_syllable_min_weight`. The tier of a split is `Flagged`. It is never raised by anything.
- Order: fewest pieces first (a stem without prefix and with one tail comes before a stem with prefix and two tails), then the strength of the stem evidence, then the Lontara of the stem for a stable order.
- Tests: the two test words (the engine test uses an evidence fixture built from `lexicon.jsonl` like `modern_edition.rs`); the carrier letter rule (ma + ᨋᨙ gives the stem ᨕᨋᨙ); the cap; no empty stem; one prefix at most; two tails at most; one syllable stem without strong evidence is refused; the order; property test that every accepted split re-assembles to the input (prefix form + stem without carrier + tail forms equals the word).

### 6.3 Backend

- `decode` computes the splits of a word only when it has no whole-word evidence and decoding is in scope. It collects all proposed stems of the word (at most `MAX_STEMS`) and reads their evidence in one query: `WHERE r.lontara_outcomes && $1::text[]`, selecting `lontara_outcomes` too, to give each row to the stems it contains. The limit of rows is the same constant as now, shared across the stems, and a cut is reported.
- The response of a word gets `splits`: a list of `{ pieces, stem, tier }` and `splits_status`: `ok`, `not_needed` (the word has whole-word evidence), `unavailable` (the lexicon could not be read) or `capped`. A piece is `{ kind, rule_id, latin, meaning_en, meaning_id }`. The stem is `{ lontara, carrier, candidate }`, where `candidate` has the same shape as a candidate of the word (so the frontend reuses the same component) and the entries of its evidence are added to `entries`. The pieces and the stem carry `modern` like the candidates.
- A failure to read the lexicon never fails the word: splits are `unavailable` and the whole-word readings are given, as with evidence today.

### 6.4 Frontend

- `SplitList` inside the word card, under the readings, only when `splits` is not empty: the heading "Found through the stem" with the flagged icon, at most 3 splits, the rest behind a button. One split is one line: stem in modern spelling bold and Matthes small, its meaning in italics, then the pieces "+ -ka (I)". The tooltip of the icon says that the splitting is by rule, from a table of convention, and not reviewed by a reader of Lontara.
- The line summary column of a word without evidence shows the stem meaning of its first split, with the mark "via stem", never as if it were the meaning of the whole word.

### 6.5 Measurement and document

- `codes/engine/tests/affix_edition.rs` (the Rust engine only, like `modern_edition.rs`) runs over the 218 words, prints the numbers and lists every finding. For a stem found it converts the Matthes spelling of the stem with `to_modern` and checks whether it is contained in `edition_latin` (lower case, q removed from both sides). It never asserts a target number. It asserts that every word is counted once, that the two test words give their stems, and that no accepted split fails the re-assembly check.
- `docs/affix-rules.md`: sources, the table, the test words, the measurement (words without evidence before, with a stem now, stems contained in the edition, wrong findings with the cause), the limits. The result goes to the owner before the UI uses the finder, as for the modern spelling.

## 7. Verses of the edition (Requirements 6 and 7)

- Validator: `manuscript.rs` gets `validate_verses(value, page)` and `load` reads `<stem>.verses.json` next to the Page file. Problems use the same `Problem` type, so `validate-manuscript.ps1` and the start of the backend print them. A missing verses file is a warning (the manuscript page works without it). A broken file is an error for the verses only: the endpoint answers `verses_unavailable` and the page shows the line as before.
- Rules (Requirement 6.1) are tests with fixtures, one per rule, and the real file is validated at the end.
- Endpoint: `GET /api/manuscript/pages/{id}/verses` returns `{ page_id, title, verses, text_source, method }` as stored.
- `lib/verses.ts` (pure): `versesForLine(verses, title, lineNumber)` gives the list for a line and, per verse, the note (`continues_on`, `continues_from`) from `lines`. A test covers a one-line verse, a verse on two lines (shown on both with the right note), the title on line 1, and a line without verse.
- `VerseBox` (one component): the Bugis text of the edition (`lang="und"`), the translation in italics (`lang="id"`), the label ("Indonesian translation (2017 edition)" or "Terjemahan Indonesia (edisi 2017)") with an (i) that says that the translation is per verse and not per word and is not compared with the readings. It is used by the menu of the manuscript page and by the line match box of the Reader. Fetched through `useVerses(pageId)`, which logs a failure and shows nothing.
- The Disclaimer gets one claim key `disclaimer.claims.verses` with the citation and the licence, and rows for it in `docs/disclaimer-sources.md` (quotes from `page-001.json`'s `text_source`).
- The owner's files are committed first, alone (`resources/manuscript/page-001.verses.json`, `scripts/manuscript/edition_verses.py`, `resources/README.md`). Dokploy Watch Paths already include `resources/manuscript/**`.

## 8. The Reader (Requirements 1 and 7)

Order on the page: heading; line match box with the edition verses (when the text equals a line); the heading "Possible readings" with its (i); the line summary; the word cards (letters line, at most 3 readings with the modern spelling, "N other spellings", the splits when the word has no evidence). A visible note under the page title says what the Reader does and does not do (Requirement 1.4). The (i) tooltip of the note names the evidence rules.

## 9. Proof

| Requirement | Proof |
|---|---|
| 1 | redirect test with a query; i18n test for the old names; search of the repository for the old name, listed in the report |
| 2 | render test of the home page (order, links, step 1 without link); real-browser check of the stack at 390 px |
| 3 | tests of section 4 (after the audio review) |
| 4 | tests of section 5 |
| 5 | engine tests and the measurement of 6.5, `docs/affix-rules.md`, the owner's review |
| 6 | validator tests, endpoint test, `lib/verses.ts` tests, render test of `VerseBox` in both languages |
| 7 | render test of the line match box with verses; browser check on the example line |
| 8 | all tests, the browser checks, the CSS test, the number check, screenshots in both languages at 1100 and 390 px |

## 10. Decisions to confirm with the owner

1. The finder offers splits only for a word without whole-word evidence (Requirement 5.7). Showing them also for words with evidence would add noise: `anrê` alone has 36 entries.
2. A stem of one syllable needs an evidence weight of 3 or more. The owner wrote "only accepted if there is lexicon evidence". Every split already needs evidence, so this threshold is an addition of this design. It can be removed in the data file.
3. The meaning of -ni and of any affix that the materials do not state stays empty until the owner gives it.
4. The edition translation is third-party text (CC BY-NC 4.0). The owner decided (2026-12-01) that it may be shown in the app, the Devpost text and the video, with the citation and the licence, because the contest is non-commercial. `rules.md` and `product.md` were changed to say so. If the Devpost terms say otherwise, the owner decides when the text is pasted.
5. The audio files add 10.7 MB to the backend image and need the Watch Path `resources/lontara-letters/**`.
