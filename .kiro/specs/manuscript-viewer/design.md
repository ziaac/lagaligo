# Design: Manuscript Viewer

## 1. Architecture

No new service, account, or technology. The viewer adds routes to `frontrouter`, endpoints to `backrust`, and two tables to `dbpg`. No model is called anywhere.

```
owner files (resources/manuscript/)        Browser
  page-001.json  page-001.jpg                |
        |                                    v
        v                            frontrouter (React Router, SSR)
  backrust loads + validates at start        |  /:lang/manuscript, /disclaimer, /privacy, /feedback
        |                                    |  /api/* proxy (adds the client address header)
        +-- Engine (decode of every word) <--+
        +-- PostgreSQL: lexicon (read), feedback (write)
```

- The Page file and Page image are copied into the backend image by the Dockerfile (`resources/manuscript/` is in the build context). Nothing is read from the owner's machine at run time.
- The Engine stays pure. Marker tiers and candidates come from the Engine through the existing decode path. The Frontend never computes a tier.
- The existing `/api/decode` is reused by the menu. No second candidate endpoint exists.
- The Edition Latin is data from the Page file. It never enters the Engine, the ranking, or the evidence lookup.

## 2. Page file

### 2.1 Files

```
resources/manuscript/
  page-001.json     the Page file (UTF-8, no BOM), format_version 2
  page-001.jpg      the Page image, 2717 x 4441 px, 1.6 MB
```

`resources/` is read only for agents. The owner's files are used as they are. The agent adds only fixtures with invented data under `codes/backend/tests/fixtures/manuscript/` (a v1 file and a v2 file, clearly marked as fake).

### 2.2 What the real file holds (read on 2026-11-30)

22 lines (line 1 is the title, lines 2 to 22 are text), 218 words, all `legibility` `clear` or `uncertain` (194 and 24), all boxes `box_approximate: true`, 12 `split: start` and 12 `split: end` (the 24 uncertain words, each with the note "word split across lines; boundary estimated"), no marks, longest word 10 characters. The pairs of split words match by position and by `edition_latin`. The status is `edition_aligned`.

### 2.3 Format versions

Coordinates are in pixels of the Page image, origin at the top left. A box is `[x, y, width, height]`, numbers may have decimals.

Version 1 fields:

| Field | Required | Meaning |
|---|---|---|
| `format_version` | yes | `1` or `2`. |
| `page_id` | yes | 1 to 40 characters, `a-z`, `0-9`, `-`. |
| `source.manuscript`, `holder`, `folio`, `url`, `rights`, `retrieved_on` | yes (all) | Where the scan comes from. `url` starts with `https://`. `rights` is the holder's own statement. |
| `image.file` | yes | File name in the same folder, no path separator. |
| `image.width`, `image.height` | yes | Pixel size, must equal the real file (header read). |
| `image.alt.en`, `image.alt.id` | yes | Short description of the image per language. |
| `transcription.status` | yes | v1: `model_draft` or `reader_reviewed`. |
| `transcription.produced_by`, `produced_on` | yes | Who or what made the text, and when. |
| `transcription.reviewed_by`, `reviewed_on` | yes | `null` unless the status is `reader_reviewed`, then non-null. |
| `lines[].id`, `number`, `box`, `words[]` | yes | Line id `[a-z0-9-]{1,20}`, unique positive `number`, line box, words in reading order (at least one). |
| `words[].id` | yes | Unique in the file, `[a-z0-9-]{1,24}`. |
| `words[].kind` | no | `word` (default) or `mark` (one punctuation mark). |
| `words[].lontara` | yes | For `word`: code points U+1A00 to U+1A1D only, at most 64, no spaces. For `mark`: only U+1A1E or U+1A1F. `null` only when `legibility` is `unreadable`. |
| `words[].box` | yes | Word box. |
| `words[].legibility` | yes | `clear`, `uncertain`, or `unreadable`. |
| `words[].note` | no | Plain text, at most 120 characters, no control characters. |

Version 2 adds (all of these are rejected in a version 1 file):

| Field | Required | Meaning |
|---|---|---|
| `transcription.status` | yes | Also `edition_aligned`. |
| `transcription.method` | required for `edition_aligned`, else optional | Short free text, at most 300 characters. |
| `text_source.citation`, `url`, `licence` | required for `edition_aligned`, else not allowed | The edition: citation (at most 500 characters), `https://` url, licence as the source states it (at most 120 characters). |
| `words[].edition_latin` | required for `edition_aligned` words of kind `word`, else not allowed | The word as printed in the edition, 1 to 64 characters, no control characters. |
| `words[].split` | no | `start` or `end`. Only for `edition_aligned`. |
| `words[].box_approximate` | no (default `false`) | `true` when the word box is an estimate. |

Not allowed in any version: a Latin reading by a model, a candidate, a tier, a probability, a translation. Any other field makes the file invalid.

Example (real values from the page):

```json
{
  "format_version": 2,
  "page_id": "nbg188-part1-p001",
  "source": { "manuscript": "NBG-Boeg 188", "holder": "Leiden University Libraries",
    "folio": "Vol. 1, scan 10 (pencil page number 1)", "url": "https://hdl.handle.net/1887.1/item:29355",
    "rights": "public domain as stated by the holder at download", "retrieved_on": "2026-11-25" },
  "image": { "file": "page-001.jpg", "width": 2717, "height": 4441,
    "alt": { "en": "...", "id": "..." } },
  "transcription": { "status": "edition_aligned", "produced_by": "scripts/manuscript/edition_page.py and build_page_json.py",
    "produced_on": "2026-11-30", "reviewed_by": null, "reviewed_on": null,
    "method": "Edition Latin text of manuscript page [1] cut into lines in proportion to ink width; ..." },
  "text_source": { "citation": "La Galigo menurut naskah NBG 188, jilid 1, ed. 2. ... 2017, pp. 62-64",
    "url": "https://oxis.org/", "licence": "CC BY-NC 4.0 as stated by oxis.org" },
  "lines": [ { "id": "l01", "number": 1, "box": [571,335,1558,159], "words": [
    { "id": "l01w01", "lontara": "ᨕᨗᨕ", "box": [623.0,335,207.3,159], "legibility": "clear",
      "edition_latin": "IA", "box_approximate": true },
    { "id": "l05w08", "lontara": "ᨆᨔᨒᨗᨇᨛ", "box": [1949.7,1015,322.3,176], "legibility": "uncertain",
      "edition_latin": "massalimperrang", "split": "start", "box_approximate": true,
      "note": "word split across lines; boundary estimated" } ] } ]
}
```

### 2.4 How the viewer treats each field

| Field | Use |
|---|---|
| `lontara` | Drawn on the box. Sent to `/api/decode` for candidates. |
| `edition_latin` | Shown in the menu with the source label. Never sent to the Engine. |
| `split` | Both fragments are decoded as one joined word (3.3). Marker cap `flagged`. The "split across two lines" note. The partner fragment is found by pairing (rule 11). |
| `box_approximate` | The box is drawn with a dashed outline, and the legend has a key for it. The Disclaimer page explains it. |
| `legibility` | `uncertain` caps the marker at `flagged`. `unreadable` has no text and is `out_of_scope`. |
| `transcription.status` | Cap of the marker and the reason (3.3). |
| `text_source`, `source`, `method` | Disclaimer page only. |
| `note` | The menu only, as stored. |

### 2.5 Validation rules (all reported together, one test each)

1. The file is valid JSON and UTF-8, and has only the fields of its version.
2. `format_version` is 1 or 2. `page_id` matches its pattern.
3. All `source` fields are present and non-empty. `source.url` starts with `https://`.
4. `image.file` exists, has no path separator, its real width and height equal the declared ones, and the file is at most 8 MB.
5. `transcription.status` is allowed for the version. `reviewed_by` and `reviewed_on` are `null` unless the status is `reader_reviewed`, and then both are non-null.
6. For `edition_aligned`: `transcription.method` and `text_source` are present and non-empty, `text_source.url` starts with `https://`, and every word of kind `word` has `edition_latin`. For the other statuses `text_source`, `edition_latin`, and `split` are absent.
7. Ids are unique and match their patterns. Line numbers are unique positive integers.
8. Every box has four finite numbers, width and height above 0, and lies inside the image.
9. A word box outside its line box is a warning (shown by the validator and logged), not an error.
10. `lontara` follows its kind (table 2.3). It is `null` exactly when `legibility` is `unreadable`. `kind: mark` has legibility `clear`.
11. Split pairing: a word with `split: start` is the last word of its line, and the first word of the next line by `number` has `split: end` and the same `edition_latin`. A word with `split: end` is the first word of its line and the last word of the previous line has `split: start` and the same `edition_latin`. A split word has legibility `uncertain`. The joined word (start text plus end text) is at most 64 characters and has only the characters of kind `word`.
12. Counts: at most 60 lines and 400 words.
13. `note` is at most 120 characters and has no control characters.

The same validator runs as `scripts/validate-manuscript.ps1` in Docker, prints every problem and warning, and runs in the backend at start. The real file is one of the test inputs.

## 3. Backend: manuscript endpoints

### 3.1 Loading

At start, `manuscript::load(dir)` reads and validates the file, computes the SHA-256 of the image, and keeps the page in memory (read only). The result is `Absent`, `Invalid(problems)`, or `Valid(page)`. Problems are logged with their paths. `GET /api/health` gains `manuscript`: `absent`, `invalid`, or `ok` with `page_id`. A missing or invalid file never stops the service.

### 3.2 Endpoints (all `GET`, no input except the path)

| Path | Answer |
|---|---|
| `/api/manuscript` | `{ "pages": [{ "page_id", "line_count", "word_count", "mark_count" }] }` or 503 `manuscript_absent` / `manuscript_invalid`. |
| `/api/manuscript/pages/{page_id}` | The page as stored (metadata, `text_source`, lines, words) plus a `reading` summary on every word of kind `word` (3.3). 404 `page_not_found`. |
| `/api/manuscript/pages/{page_id}/text` | The page as stored, without readings (nothing is decoded). Used by the feedback form to show the place an entry refers to. Added in Task 6. |
| `/api/manuscript/pages/{page_id}/image` | The image bytes with the right `content-type`, `etag` (the SHA-256), and `cache-control: public, max-age=86400`. The Frontend uses `?v=<first 12 hex of the hash>`. |

### 3.3 Word reading summary and marker

For each word of kind `word` with text, the Backend decodes `decoded_text`: the Page text of the word, or, for a fragment of a Split word, the joined word (start text plus end text, found by the pairing of rule 11). The two fragments of a pair share one decode and get the same candidates and the same Engine tier. The Backend runs the same function as `/api/decode` (shared code, not a copy) with the evidence lookup and the default cap. The Edition Latin is not an input. It returns:

```json
"reading": {
  "marker_tier": "flagged",
  "marker_reason": "edition_aligned",
  "engine_tier": "flagged",
  "decoded_text": "ᨆᨔᨒᨗᨇᨛᨑ...",
  "joined_with": null,
  "candidate_count": 6,
  "truncated": false,
  "order_basis": "evidence",
  "out_of_scope_reason": null
}
```

`marker_tier` is the lowest of the Engine tier, the status cap, and the legibility cap (requirement 2.4). `marker_reason` is chosen in this order, first match wins:

| Order | Condition | `marker_reason` |
|---|---|---|
| 1 | Legibility `unreadable` (tier `out_of_scope`) | `not_transcribed` |
| 2 | Engine tier is `out_of_scope` | `engine` |
| 3 | Legibility is `uncertain` or the Word is a fragment of a Split word | `uncertain_word` |
| 4 | The status cap applies and the final tier is `flagged` | `draft_text` for `model_draft`, `edition_aligned` for `edition_aligned` |
| 5 | Otherwise | `engine` |

With the real page (status `edition_aligned`), every Word is at most `flagged`, and a Word is `out_of_scope` only when the Engine says so. The viewer never shows `proven` on a Marker for this page.

`order_basis` is `evidence` when at least one candidate has lexicon evidence, `fixed_rule` when candidates exist without evidence, and `none` when there are none. For an unreadable word `reading` has `marker_tier` and `marker_reason` only.

The Frontend sends `decoded_text` to `/api/decode` for the menu and to the translator link, so the menu shows the same candidates as the page summary. `joined_with` holds the id of the partner fragment, or `null`.

A pure function `cap_tier(engine_tier, status, legibility, split) -> (tier, reason)` holds the rule. Its property test: the result is never above `engine_tier`; never `proven` for `model_draft` or `edition_aligned`; `uncertain` and split fragments never above `flagged`; the reason follows the table. It is the only place where a marker tier is decided.

### 3.4 Cost

At most 400 words, decoded in chunks of 32 with one evidence query per word. The time per page is measured with the real page and the real lexicon in the local database and recorded. Nothing is cached. If too slow, a result keyed by the lexicon hash and engine fingerprint may be precomputed at start (a fixed fact). Not planned now.

## 4. Backend: feedback

### 4.1 Tables (migration `0003_feedback.sql`)

```sql
CREATE TABLE IF NOT EXISTS feedback (
  id          bigserial PRIMARY KEY,
  created_at  timestamptz NOT NULL DEFAULT now(),
  kind        text NOT NULL CHECK (kind IN ('reading','line_reading','translation','suggestion','other')),
  message     text NOT NULL CHECK (char_length(message) BETWEEN 10 AND 2000),
  contact     text CHECK (contact IS NULL OR char_length(contact) BETWEEN 1 AND 200),
  lang        text NOT NULL CHECK (lang IN ('en','id')),
  page_id     text,
  line_id     text,
  word_ids    text[]
);
CREATE TABLE IF NOT EXISTS feedback_attempts (
  ip_hash       bytea NOT NULL,
  attempted_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS feedback_attempts_idx ON feedback_attempts (ip_hash, attempted_at);
```

`feedback` has no address, hash, or user agent. `feedback_attempts` has only the hash and the time and is purged of rows older than 24 hours on every attempt. The migration is idempotent and is tried on a copy of the local database first.

### 4.2 `POST /api/feedback`

Request (JSON, at most 8192 bytes):

```json
{ "kind": "line_reading", "message": "text", "contact": "optional", "lang": "en",
  "context": { "page_id": "nbg188-part1-p001", "line_id": "l05", "word_ids": ["l05w08"] },
  "website": "" }
```

`context` is optional. `website` is the honeypot. Steps in order:

1. Body too large: 413 `input_too_large` (the body is read with a limit).
2. Derive the client address (6), hash it with HMAC-SHA256 and the secret. Take a transaction advisory lock on the hash, so two requests at once cannot both pass.
3. Purge old attempts. Count attempts of this hash. At 5 in the last hour or 20 in the last 24 hours: 429 `rate_limited` with `retry_after_seconds`. Otherwise record this attempt.
4. Honeypot filled: log `feedback_honeypot` (no content), answer 201 `{ "status": "received" }`, store nothing.
5. Validate: kind in the list; message trimmed, 10 to 2000 characters, no control characters except newline; contact trimmed, 1 to 200 characters or absent; lang `en` or `id`; context ids exist in the loaded page and the word ids belong to the line; at most 32 word ids. Failure: 400 with a code (`invalid_kind`, `message_too_short`, `message_too_long`, `invalid_contact`, `invalid_context`, `invalid_lang`).
6. Insert with bind parameters, read the row back by id, compare. Mismatch or error: log the cause, 503 `feedback_not_saved`.
7. Answer 201 `{ "status": "received" }`. The id is not returned.

The attempt is counted before validation (requirement 7.8).

### 4.3 Address hash

`ip_hash = HMAC-SHA256(secret, normalized_address)`. IPv4 as is. IPv6 cut to its first 64 bits. The secret is `FEEDBACK_HASH_SECRET` (a Dokploy variable that the owner creates; the agent never asks for the value). If missing, a random per-process secret is created and a warning without values is logged. A test proves the tables hold no raw address and that one address gives one hash within a process.

## 5. Limits (choices, changeable)

| Item | Value |
|---|---|
| Submissions per address hash | 5 per hour and 20 per 24 hours |
| Message | 10 to 2000 characters |
| Contact | absent or 1 to 200 characters |
| Body | 8192 bytes |
| Word ids in context | at most 32 |
| Page limits | 60 lines, 400 words, image at most 8 MB |

## 6. Frontend proxy changes

The current proxy (`app/proxy.server.ts`) forwards only GET and POST, sends `accept: application/json`, forces the response content type from upstream, and drops all other headers. Three changes:

1. **Binary image.** The response already streams `upstream.body` and copies `content-type`. For the image path it must also copy `etag` and `cache-control`, and the request must not force `accept` to JSON. All other paths keep `cache-control: no-store`.
2. **Body limit.** The proxy limit of 8 KB equals the feedback limit of 8192 bytes. Kept.
3. **Client address.** Traefik appends the address it saw to `X-Forwarded-For`. Earlier entries can be forged by the client, so the proxy takes the last entry and sends it to the Backend as `x-client-addr`, overwriting any value from the client. The Backend uses that header only when `TRUST_CLIENT_ADDR=true` (set in Dokploy and compose, because the Backend is reachable only from the Frontend over the internal network). Otherwise it uses the socket address. A production check sends a forged first entry and shows that the hash key does not change.

## 7. Frontend

### 7.1 Routes

```
/:lang/manuscript    viewer
/:lang/disclaimer    Disclaimer page
/:lang/privacy       Privacy page
/:lang/feedback      Feedback page (query: kind, page, line, word repeated)
```

Home gets a second button to the viewer. The translator reads `?mode=lontara&text=...` already.

### 7.2 Components (search names first, then add)

| Component | Job |
|---|---|
| `SiteFooter` | The three footer links, used once in `lang-layout`. |
| `WordMarker` | The small marker for a tier, same shapes and colors as `TierBadge`, no name text, short tooltip. `TierBadge` stays the one with a name. |
| `PageViewer` | Frame, image, zoom, show or hide text, legend, Word buttons positioned by percent. |
| `WordButton` | One Word: text on its box, marker, dashed outline when `box_approximate`, focus ring. |
| `ListView` | The same Lines and Words as a list with large targets (same menu). |
| `ReadingMenu` | Popover on wide screens, bottom sheet at 390 px, focus kept inside, Escape closes. |
| `EdLatin` | The Edition Latin with its short source label and the split indicator. One component for this job. |
| `SelectionResult` | Calls `/api/decode` for the Selection words and renders each with the translator's result pieces (`CandidateRow`, `OutOfScopeNotice`). |
| `FeedbackForm`, `ContextChip`, `CharCounter` | The form, the readable context with a remove control, the counter. |
| `DocSection` | One section of the Disclaimer and Privacy pages. |

### 7.3 Viewer layout

Positions use percentages of the image size (`left = x / width * 100%`), so scaling needs no script. The text size of a Word is the box height times 0.7 with a container query unit on the frame, so it scales with zoom. The frame has `overflow: auto` and a zoom factor (100, 150, 200, 300 percent). The text layer is separate and the toggle hides it. A Word is a `button` with an accessible name built from i18n ("Line 5, word 8, flagged").

The legend (one row): the three markers with one word each and the count of Words per tier, the dashed-box key with two words, and the link to the Disclaimer page. No sentence.

The line control is a numbered button at the left of each Line, 44 px target, and selects the whole Line. On the real page the Page image is 2717 px wide and a line is about 160 px high, so at 390 px width a line is about 23 px high, below 44 px. Below 600 px width the page opens in `ListView` by default, with a tab switch "Image / List". The same menu opens from both.

### 7.4 Menu content (top to bottom)

1. Header: the Word or Line, and `WordMarker` with the tier name and one short phrase from `marker_reason` ("derived from the edition, not checked", "word marked uncertain", and so on).
2. Three labeled blocks: **Lontara** (the Page text, derived), **Edition Latin** (`EdLatin`, with "Edition 2017" and the split indicator), **Engine candidates**. For a split fragment the Lontara block shows the fragment, and the candidates block says "whole word" with the joined Lontara and the note that the word is split across two lines.
3. For each Word of the Selection: candidates with `CandidateRow`, each with its own tier and reason, capped at the Engine default. A line "N readings, M shown" when cut, with the translator link for the full list. Out-of-scope or failed words appear with `OutOfScopeNotice`.
4. One short phrase when the order is only the fixed rule. (Amended 2026-12-02: the order sentence is in the (i) of the label "Possible readings", the marker of the word is the tier icon beside the Lontara label with its reason in the tooltip, and the sentence about the sound is in the tooltip of the speaker button. The menu shows no note box besides out-of-scope and error notices.)
5. Controls: "Add previous word", "Add next word", "Open in translator", "Send feedback", "Report a wrong boundary or reading".

The Edition Latin and the candidates are shown next to each other and are never compared. The label "Latin of the 2017 edition" is a translation key. A frontend test reads `text_source.citation` of the real Page file and fails if it or the label does not contain "2017".

The Selection is kept in the URL as ids (`?sel=l01w01,l01w02`), so a link reopens it. It carries no personal data.

### 7.5 Keyboard and touch

Roving tabindex across Words in reading order. Arrow keys move (left and right along the Line, up and down between Lines). Enter or Space opens. Escape closes and returns focus to the Word. An open menu traps focus. Touch uses the same buttons. Nothing depends on hover: the tier name is in the menu.

### 7.6 Disclaimer page: sources

Built from i18n keys `disclaimer.*`. Every statement has its source:

| Section | Statement | Source |
|---|---|---|
| What the app is | Teaches reading with one page; the engine decides, no model decides | `product.md` |
| Where the data comes from | Page image: holder, folio, rights, retrieval date | Page file `source` |
| Where the data comes from | Page text: Latin of the 2017 edition (citation, url, licence as stated), cut into lines in proportion to ink width, Lontara derived by rule (one letter per syllable, final consonants and gemination not written, é = sign E, e = sign AE) | Page file `text_source`, `transcription.method`; `resources/README.md` (manuscript row, Provenance) |
| Where the data comes from | Word boxes are shares of the line, not measured; line boundaries can be off by a few syllables | `resources/README.md`; Page file `box_approximate`, notes |
| Where the data comes from | Three vision models tested on this page did not agree (mean similarity 0.09 to 0.25), so no model reading is used (models not named) | `resources/README.md` (Not included on purpose) |
| Where the data comes from | Lexicon: 8,598 entries, 18,760 readings, read from the scanned 1874 Matthes dictionary by vision models; Latin by two models and a third settles; Lontara by two models in a separate pass; counts per status | `resources/README.md` (Contents, Lexicon status) |
| Where the data comes from | Letters: 145 rows from the Unicode block U+1A00 to U+1A1F; glyph images are font shapes, not the original hand; audio recorded by the project author | `resources/README.md` |
| Where the data comes from | Resources were made outside Kiro with another coding assistant | `README.md` disclosure |
| What is not validated | No human audit; agreement between models is not accuracy | `resources/README.md` |
| What is not validated | The page text, the line cut, and the derived Lontara are not checked by a reader of Lontara | `resources/README.md` (manuscript row) |
| What is not validated | Vowel signs e and acute e and the name "Tappu" unconfirmed; every row of `letters.csv` has `validated=no` | `resources/README.md`, `product.md` |
| What is not validated | VA flagged: Unicode name VA, `letters.csv` and the lexicon read "w"; support shows consistency, not correctness | `product.md` |
| What is not validated | Mapping table derived from data, not reviewed by a Lontara reader; measured on the data it was derived from | `docs/engine-known-limits.md` |
| What is not validated | Whether the models read glyph shapes or derived them from the visible Latin is not proven | `resources/README.md` |
| What the app does not claim | Not arbitrary manuscripts; no segmentation of unspaced text; no sentence meaning | `product.md`, Engine spec 4.7 |
| What the app does not claim | Glosses are machine translations of the Dutch headword; 237 uncertain | `resources/README.md` |
| What the app does not claim | Final consonant `ng` only; glottal stop out of scope, not wrong | `product.md`, Engine spec 4.10 |
| What the app does not claim | Without evidence the order is a fixed rule (rank 1 holds for 54.1 percent, ranks 1 to 3 for 81.5 percent; with evidence leave-one-out 68.5 percent) | `docs/engine-known-limits.md`, `docs/engine-measurements.md` |
| What the app does not claim | Two non-best choices at once, vowel spellings not generated, word-initial prenasalized letters | `docs/engine-known-limits.md` |
| What the app does not claim | Spelling is Matthes's own; the edition spelling and the Matthes spelling are not compared | `resources/README.md`; this spec 3.3 |
| How to read the markers | The three tiers; a derived or draft text is at most flagged; the dashed box | `product.md`; this spec 2.4 |

Test: collect every number in `disclaimer.*` of `en.json` and fail if one is missing from the source files; check that `id.json` carries the same numbers. The frontend test container gets `docs/`, `resources/README.md`, `resources/manuscript/page-001.json`, `README.md`, and `.kiro/steering/product.md` mounted read only. Page file metadata (citation, licence, dates) is rendered from the API, not copied into keys.

### 7.7 Privacy page

Keys `privacy.*`, short. Statements and their proof: stored columns (`feedback` table definition in `0003_feedback.sql`), not stored (a database test that the tables hold no address, hash, or user agent), 24-hour attempt purge (the purge test), kept until the owner deletes (decision, this spec), cookie (`langCookie` in the code). A test lists the `feedback` columns and compares them with the list on the page.

### 7.8 Translator page change

The `LimitsPanel` component and its keys are removed (requirement 9). The statements move into the Disclaimer sections above. The translator toolbar gets a link "Disclaimer and limits". The engine requirements 4.10 and 6 text is amended to point to the Disclaimer page, with the reason recorded in `docs/engine-known-limits.md`. The tier badges, reasons, and the fixed-rule statement stay on the translator.

## 8. Honesty and display rules in this spec

- The marker tier is received from the Backend. The Frontend has no function that returns a tier from other data. A test searches the viewer code for a tier assignment.
- The viewer never says "validated", "confirmed", or "reviewed" unless the Page file says `reader_reviewed` with a named reviewer and a date.
- Out-of-scope words stay visible with their marker. The legend counts per tier come from the same list as the words (displayed counts equal listed words; marks counted apart).
- The Edition Latin is shown as data from the edition with its source label. No match mark, no score, no automatic comparison.
- Long claims stay on the Disclaimer page. The viewer shows a legend and a link only.

## 9. Error handling

| Case | Behavior |
|---|---|
| Page absent or invalid | 503, short unavailable state; health shows the status; problems are in the log. |
| Image fails to load | The Frontend shows the `ListView` and a short message; the failure is logged to the console with the URL. |
| Decode fails for the Selection | The menu shows the error code and a retry control, not an empty list. |
| Feedback 400 | The form marks the field and states the reason in the selected language. |
| Feedback 429 | Message with the retry time. The typed text stays. |
| Feedback 503 | Message that the entry was not saved. The typed text stays. |

## 10. Deployment

- The backend Dockerfile copies `resources/manuscript/` into `/app/data/manuscript/`. `MANUSCRIPT_DIR` defaults to that path.
- New Dokploy variables for `backrust`: `FEEDBACK_HASH_SECRET` (a long random value the owner creates; never asked for), `TRUST_CLIENT_ADDR=true`. Compose gets a fake local value.
- The migration `0003` runs at start (`sqlx::migrate!`), after a try on a copy.
- Order: tests, build, push, deploy, then proof: `build_id` equals the commit, a new string is in the served bundle, `GET /api/manuscript` answers, the image URL returns the right hash, and a feedback entry sent from production is read back and deleted.

## 11. Decisions and open questions

Decisions taken in this design:

1. **Marker cap.** For `model_draft` and `edition_aligned`, no marker is above `flagged`, even when the Engine says `proven` for a candidate. The proven fact is about the string, and the string is unchecked. Candidates inside the menu keep their own tier.
2. **No model Latin in the file, no automatic comparison.** `edition_latin` is shown, never compared.
3. **Boxes are rectangles.** The real file uses rectangles only.
4. **Marks** are Words of `kind: mark`, shown as text, with no marker and no candidates. The real page has none.
5. **Split fragments** are decoded as the joined word (owner decision, 2026-11-30). Both fragments show the candidates of the whole word, with a note. Each fragment keeps its own box and its own Marker, at most `flagged`.
6. **Image served by the Backend** with a hash in the URL, so the validated image is the one shown.
7. **Feedback is read in the database** by the owner. No admin page.
8. **Answers kept from the owner:** separate Privacy page, translator limits panel moved to the Disclaimer page, retention (feedback kept until deleted, attempts for 24 hours), image limit 8 MB, marks as a kind.

9. **Licence (owner decision, 2026-11-30).** The use is as the owner decided, with attribution and the licence as the Page file states it, without further claims. The README section "License" says that the MIT licence covers the code only, that the text of the demo page (esources/manuscript/page-001.json, fields dition_latin and the Lontara derived from it) follows CC BY-NC 4.0 as stated by oxis.org, with the citation of the edition, and that the manuscript image is public domain as stated by the holder.
10. **"Translation correction"** is a correction of a gloss. The Page file has no translation. (Approved with the spec.)