# Design: Orthography Engine

## 1. Architecture

```
Browser
  |  HTTPS  lagaligo.zia.ac
  v
frontrouter (React Router, Node server)  --  /:lang/... pages, i18n, same-origin /api proxy
  |  internal network, BACKEND_URL
  v
backrust (Rust, axum-style HTTP, sqlx runtime queries)
  |  path dependency                      |  DATABASE_URL (env only)
  v                                       v
lagaligo-engine (pure Rust crate)       dbpg (PostgreSQL), local compose db in dev
```

Decisions:

- The engine has no dependency on the backend, the database, or any HTTP crate. It receives evidence as plain data. This keeps it testable with property tests and reusable.
- The browser only talks to the Frontend origin. The Frontend server forwards `/api/*` to the Backend over the internal network. The Backend has no public domain. This removes CORS and reduces the public surface. It also behaves the same locally and on Dokploy.
- No WASM. The user's rule: the frontend calls the backend API.
- Exact crate and package versions are chosen in Task 1 from official sources and recorded in `docs/versions.md`. This document names libraries but does not pin versions.

Library candidates (verify each in Task 1): HTTP framework `axum` with `tokio`; database `sqlx` (postgres, runtime queries only); `serde`/`serde_json`; `unicode-normalization`; `proptest`; `tracing`. Frontend: `react-router` (framework mode), `vitest`, ESLint with `react/jsx-no-literals`.

## 2. Orthography model

### 2.1 Data the engine embeds

1. **Letter table** (145 rows) from `resources/lontara-letters/letters.csv`. The engine embeds a Rust constant table. A test reads the CSV and asserts equality of key, text, and code points (Requirement 2.7). The CSV stays the source. No data is re-extracted.
2. **Mapping table** `codes/engine/data/matthes_map.csv`, embedded with `include_str!`. Columns: `symbol` (NFC), `unit` (orthographic unit), `lontara_component`, `status` (`proven` or `flagged`), `support` (count of lexicon readings), `note`.

### 2.2 Matthes spelling is not assumed

Observed in sample lexicon rows (these are hypotheses to test in Task 2, not facts):

| Lexicon Latin | Stored Lontara | Hypothesis |
|---|---|---|
| `lêñroñg` | ᨒᨙᨋᨚ | ê is the sign e; ñr is the prenasalized NRA; final ñg is not written |
| `bôene` | ᨅᨘᨊᨙ | "oe" is u |
| `wårroeñg` | ᨓᨛᨑᨘ | å is the sign ae; rr is written once; final ñg is not written |
| `râppå` | ᨑᨄᨛ | â is the inherent a; pp is written once |
| `gåttåñg` | ᨁᨛᨈᨛ | geminate tt written once; final ñg dropped |

The Latin character inventory of the lexicon (counted from `lexicon.jsonl`) includes: a o â l g n t e r p s å ê k j d m b ô ñ î w i ó á é í y ī ï ē ë ō ě ā ȧ ă è ĕ à ĭ ò ŏ ã õ ń ä ė and combining marks (tilde U+0303, double tilde U+0360, ring U+030A, acute U+0301, macron U+0304, double-breve U+0361, and others), plus rare symbols and likely extraction noise. Task 2 produces the mapping table with counts. Symbols below a support threshold or with no stable Lontara alignment get status `flagged` or are left unmapped (which yields `out_of_scope`, never a guess).

Status policy (owner decision):

- A row is `proven` only if (a) the Unicode character name of its Lontara component matches the romanization in `letters.csv`, and (b) at least one lexicon reading with `lontara_status = agree` supports it. Both facts are stored as columns (`unicode_name_match`, `agree_support`) and the status is computed from them by a script, never set by hand.
- Only plain consonants (not prenasalized) with a, i, u, o can qualify. The e and ae rows, prenasalized letters, and the final and section marks are `flagged`.
- Every Matthes spelling rule derived from data is `flagged` with the note "flagged: derived from data, not reviewed by a Lontara reader". The docs and UI never say or imply that the table was reviewed. A later review by a Lontara reader is recorded as a per-rule update (reviewer, date).
- The owner checks samples of the generated table and records a dated note. A sample check does not change a status.
- Consequence: a word in Matthes spelling is `flagged`. `proven` is reachable only for plain letter-level syllables whose rows qualify. This is stated in the UI.

### 2.3 Syllable model

Lontara is an abugida. A letter (23 consonants including prenasalized MPA, NGKA, NRA, NYCA) carries an inherent a. Vowel signs i, u, e, o, ae replace it. The standalone letter A carries vowels the same way. Final consonants and gemination are not written.

Forward encode (Latin to Lontara):

1. NFC normalize and fold case.
2. Tokenize using the Mapping table by longest match.
3. Parse into units: onset (consonant or prenasalized cluster), vowel, optional coda.
4. Emit letter plus vowel sign per syllable. Drop codas. For a geminate (coda equals next onset) write the onset once.
5. Record dropped codas and geminations in `omitted`.
6. Result tier from the rows used.

Reverse decode (Lontara to candidates):

1. Parse into syllables (letter plus optional vowel sign). Reject characters outside the table.
2. Beam search over boundaries. At each boundary choose `none` or a coda from the allowed set. A coda equal to the next onset means gemination. The allowed coda set comes from the Mapping table (derived from lexicon evidence), not from my assumption.
3. Render Latin per syllable using the Mapping table. Where several Latin spellings map to one vowel sign (for example e and acute e), render the canonical spelling and keep alternates in `variants`.
4. Verify every candidate with forward encode equal to input.
5. Rank (section 2.4), cap at N, set `truncated`.

### 2.4 Ranking (deterministic, not a probability)

Sort key, in order: (a) evidence present, (b) evidence strength, (c) fewer inserted codas, (d) Latin string ascending (bytewise).

Evidence strength rule (fixed, documented in code): count of distinct supporting entries whose reading has `latin_confidence = high` and `lontara_status` in `agree`, `resolved`; readings with `low`, `unresolved`, `one_model`, or `resolved_by_latin` count less. The exact weights are a constant table with a test. The score is never shown as a percentage.

### 2.5 Honesty tiers in types

```rust
pub enum Tier { Proven, Flagged, OutOfScope }

pub struct WordResult {
    pub input: String,
    pub consistency: Tier,           // orthography only
    pub candidates: Vec<Candidate>,  // empty when OutOfScope
    pub truncated: bool,
    pub reason: Option<OutOfScopeReason>,
}

pub struct Candidate {
    pub latin: String,
    pub consistency: Tier,           // Proven only if all rows proven
    pub inserted_codas: u8,
    pub evidence: Vec<EvidenceRef>,  // each EvidenceRef has tier = Flagged, always
    pub variants: Vec<String>,
}
```

`Proven` is reachable only through `proven` mapping rows and a passed re-encode check. `EvidenceRef.tier` is a constant `Flagged` and has no setter path to `Proven`. Out of scope reasons are an enum: `UnmappedSymbol(char)`, `TooLong`, `NoSegmentation`, `EmptyInput`.

## 3. Correctness properties (property-based tests with `proptest`)

Generators build valid Matthes-normalized Latin words from the Mapping table's `proven` and `flagged` units (syllables of onset, vowel, optional coda), with bounded length. Default candidate cap in tests is larger than the generator's maximum branching so truncation does not interfere, unless the property says otherwise.

| ID | Property | Validates |
|---|---|---|
| P1 | Round trip: for any generated Latin word `w`, `decode(encode(w))` contains the canonical form of `w`, when `truncated` is false. | R3, R4 |
| P2 | Soundness: for every candidate `c` returned by `decode(L)`, `encode(c) == L`. | R4.3 |
| P3 | Determinism: calling `encode` and `decode` twice, and in a different thread, gives identical output including order. | R3.5 |
| P4 | Output alphabet: every `encode` output char is in U+1A00 to U+1A1F or a space. | R3.1 |
| P5 | Normalization is idempotent, and NFC and NFD forms of any input give the same result. | R2.5 |
| P6 | Ordering and uniqueness: candidates have no duplicates, size is at most the cap, and the order is non-increasing under the documented sort key. | R4.5, R5.2 |
| P7 | Information loss is exactly final consonants and geminates: deleting a coda from `w`, or collapsing a geminate in `w`, gives `w'` with `encode(w') == encode(w)`, and `w'` appears in `decode(encode(w))`. | R4.2 |
| P8 | Tier monotonicity: a result using any `flagged` row is never `Proven`. Adding evidence never changes `consistency`. No `EvidenceRef` has tier `Proven`. | R6 |
| P9 | Totality: for arbitrary Unicode strings (including lone combining marks and very long input) `encode` and `decode` never panic, and always return a result or an `OutOfScope` reason. | R3.6, R4.6, R4.7 |
| P10 | Unmapped symbol: inserting a symbol not in the Mapping table into a valid word yields `OutOfScope` naming that symbol, with no candidates. | R2.4 |
| P11 | Word independence: results for `a + " " + b` equal the results of `a` and `b` computed separately. | R4.8 |
| P12 | Cap honesty: if the full candidate set (computed with a very high cap) is larger than N, then `truncated` is true, and the returned list is a prefix of the full ranked list. | R4.4 |

Example-based tests also cover the five sample rows in section 2.2 (once the Mapping table is reviewed), and a fixture check that old reference numbers are reproduced (rule 73).

**Lexicon comparison (a measurement, not a gate):** `encode(latin_norm)` versus the stored Lontara for readings with `lontara_status = agree`. The report lists the count of exact matches and every mismatch grouped by cause. It is printed by a script and stored in `docs/`. The numbers are reported as found.

## 4. PostgreSQL schema

Created by versioned SQL migrations in `codes/backend/migrations/`, embedded with `sqlx::migrate!` (does not need a database at build time).

```sql
-- 0001_app_meta.sql  (Task 1: used by /api/health)
CREATE TABLE app_meta (
  key   text PRIMARY KEY,
  value text NOT NULL
);
INSERT INTO app_meta (key, value) VALUES ('schema_version', '1')
  ON CONFLICT (key) DO NOTHING;

-- 0002_lexicon.sql
CREATE TABLE lexicon_entries (
  id             text PRIMARY KEY,          -- e.g. kb_0002_L_001
  printed_page   integer NOT NULL,
  headword_nl    text NOT NULL,
  note           text,                       -- Dutch note, may be null
  gloss_en       text,                       -- null when absent, never invented
  gloss_id       text,
  gloss_unsure   boolean NOT NULL,
  final_status   text NOT NULL,              -- agree | resolved | unresolved
  flags          text[] NOT NULL DEFAULT '{}',
  reading_count  integer NOT NULL
);

CREATE TABLE lexicon_readings (
  entry_id             text NOT NULL REFERENCES lexicon_entries(id) ON DELETE CASCADE,
  ordinal              integer NOT NULL,      -- position inside the entry in file order
  variant              integer,
  latin_raw            text NOT NULL,         -- exactly as stored in the file
  latin_norm           text,                  -- Engine-normalized; null if unmapped
  latin_confidence     text NOT NULL,         -- high | low
  latin_alternatives   text[] NOT NULL DEFAULT '{}',
  lontara              text,                  -- stored reading from the file, null if missing
  lontara_status       text NOT NULL,         -- agree | resolved | resolved_by_latin | unresolved | one_model | missing
  lontara_confidence   text,
  lontara_alternatives text[] NOT NULL DEFAULT '{}',
  lontara_engine       text,                  -- Engine encode(latin_norm), null if out of scope
  engine_matches_stored boolean,              -- null when either side is null
  PRIMARY KEY (entry_id, ordinal)
);

CREATE INDEX lexicon_readings_lontara_engine_idx ON lexicon_readings (lontara_engine);
CREATE INDEX lexicon_readings_latin_norm_idx     ON lexicon_readings (latin_norm);
CREATE INDEX lexicon_entries_headword_idx        ON lexicon_entries (lower(headword_nl));

CREATE TABLE lexicon_import_runs (
  id            bigserial PRIMARY KEY,
  file_sha256   text NOT NULL,
  engine_version text NOT NULL,
  entries       integer NOT NULL,
  readings      integer NOT NULL,
  mismatches    integer NOT NULL,
  finished_at   timestamptz NOT NULL DEFAULT now()
);
```

Notes:

- Field names follow the JSONL file: `id`, `printed_page`, `headword_nl`, `note`, `gloss_en`, `gloss_id`, `gloss_unsure`, `final_status`, `flags` (array of strings), and per reading `latin`, `latin_confidence`, `latin_alternatives`, `variant`, `lontara`, `lontara_status`, `lontara_confidence`, `lontara_alternatives`. The file has 7 entries without `readings` and 82 without gloss. Both are stored as they are.
- `lontara_engine` is a column so that the Backend can find evidence by `WHERE lontara_engine = $1` with an index. `engine_matches_stored` makes disagreement visible (Requirement 6.7).
- Re-run safety (migrations): each migration uses `IF NOT EXISTS` where possible and sqlx tracks applied versions. A migration is never edited after release. A new file is added instead.

## 5. Lexicon import (safe to re-run)

A Rust binary `codes/backend/src/bin/import_lexicon.rs`, using the Engine (so no second implementation of normalization exists).

Steps:

1. Take a session advisory lock (`pg_try_advisory_lock`) so two imports never overlap. Exit with a clear message if the lock is held.
2. Compute SHA-256 of `lexicon.jsonl`. If the latest `lexicon_import_runs` row has the same hash and engine version, and live counts equal the file counts, print "unchanged" and exit 0. `--force` skips this check.
3. Parse every line with `serde`. Collect all invalid lines (line number and reason). If any, print them all and exit non-zero without touching the database (all-or-nothing).
4. Open one transaction. Upsert entries (`INSERT ... ON CONFLICT (id) DO UPDATE`). For each entry, replace its readings (delete by `entry_id`, insert in file order). Delete entries whose id is not in the file. Insert in batches with bound parameters (for example `UNNEST` arrays). No string-built SQL.
5. Compute `latin_norm`, `lontara_engine`, `engine_matches_stored` with the Engine for each reading.
6. Before commit, read back `count(*)` for entries and readings in the same transaction and compare with the file. If different, roll back and fail (rule 22).
7. Insert a `lexicon_import_runs` row. Commit. Print entries, readings, mismatches, and the file hash.

Where it runs:

- Local: `docker compose run --rm import`.
- Production: the Backend image contains the lexicon file at `/app/data/lexicon.jsonl` (about 4 MB). When `LEXICON_AUTO_IMPORT=true` is set in Dokploy, the Backend entrypoint runs migrations and then the import (step 2 makes a restart a no-op). The Backend then starts. `DATABASE_URL` is read only from the environment.

## 6. HTTP API

All routes are under `/api`. JSON in and out. Errors: `{ "error": { "code": "...", "message_key": "..." } }`, with codes, not prose, so the Frontend can translate.

| Route | Purpose |
|---|---|
| `GET /api/health` | `{ status, service_version, build_id, schema_version, db: "ok" }`. Reads `app_meta` from PostgreSQL. Returns 503 `db_unavailable` if the query fails. Later also returns lexicon counts. |
| `POST /api/encode` | `{ text }` returns per-word `{ lontara, omitted, consistency, reason? }` |
| `POST /api/decode` | `{ text }` returns per-word candidates with evidence, tiers, `truncated` |

Limits: body at most 4 KB, at most 32 words, at most 64 characters per word. Violations return 400 `input_too_large` or `input_invalid`.

`build_id` comes from the `BUILD_ID` environment variable (set from the commit in the Dockerfile build argument). It is how deployment is proven (Requirement 1.6).

## 7. Frontend

- React Router framework mode, server rendered, Node LTS image.
- Routes: `/` (redirect), `/:lang` (home), `/:lang/translate` (Task: translator), later `/:lang/manuscript/...` (spec 2). `:lang` is validated to `en` or `id`, else 404.
- `/` redirect reads cookie `lang`, then `Accept-Language`, else `en`. Language switch sets cookie `lang` (browser memory) and navigates to the same path with the other prefix, keeping the query string.
- Translations: `app/i18n/en.json` and `app/i18n/id.json`, flat dotted keys, `{name}` placeholders. A tiny typed `t(lang, key, params)` helper. No i18n library, to keep the dependency list short.
- Gloss selection is one function `pickGloss(entry, lang)` returning `{ text, language, fallback, unsure }`. One component `GlossView` uses it everywhere (rule 47).
- Components with one job each: `LanguageSwitch`, `TierBadge`, `InfoTip` (the (i) tooltip), `Breadcrumbs`, `Skeleton*` (shape-matched), `CandidateList`, `EvidenceCard`, `LimitsPanel`.
- No `alert`, `confirm`, or native dialogs. No left borders on boxes. Loading shows skeletons that match the final layout.
- Tests (vitest): translation parity (keys, non-empty, placeholders, no em dash), `pickGloss` cases, language redirect logic, switch keeps query string. ESLint `react/jsx-no-literals` guards literal UI text.
- The `/api/*` proxy is a resource route that streams to `BACKEND_URL`. It forwards only method, path, query, and JSON body. It does not forward cookies or auth headers.

## 8. Docker, Compose, and Dokploy

### 8.1 Dockerfiles (multi-stage, dependency caching)

`codes/backend/Dockerfile` (context: repo root):

1. `chef` stage: Rust official image plus `cargo-chef` (version verified in Task 1).
2. `planner`: `cargo chef prepare` produces `recipe.json` from `codes/engine` and `codes/backend`.
3. `builder`: `cargo chef cook --release` (this layer is cached until dependencies change), then copy sources and `cargo build --release`. No database is needed. Runtime queries only.
4. `test` stage (target used by compose): `cargo test` for the workspace.
5. `runtime`: small Debian slim image (or distroless), non-root user, copies the binary, migrations are embedded, copies `resources/lexicon/lexicon.jsonl` to `/app/data/`. `HEALTHCHECK` calls the health endpoint.

`codes/frontend/Dockerfile` (context: repo root or `codes/frontend`):

1. `deps`: Node LTS image, copy only `package.json` and the lock file, `npm ci` (cached layer).
2. `build`: copy sources, run the build.
3. `test` stage: runs vitest and lint.
4. `runtime`: Node LTS slim image, production dependencies only, non-root, runs the server.

A root `.dockerignore` excludes `.env`, `.env.*`, `credentials/`, `.git`, `node_modules`, `target`, images and audio not needed by a service. `resources/` is excluded except `resources/lexicon/lexicon.jsonl` and `resources/lontara-letters/letters.csv` (needed by engine tests), using ignore exceptions.

### 8.2 Local Docker Compose

`docker-compose.yml` at the repo root, with `.env.example` committed and `.env` ignored:

- `db`: official PostgreSQL image (pinned), volume for data, healthcheck with `pg_isready`. Local only. Never `dbpg`.
- `backend`: builds the backend `runtime` target, `DATABASE_URL` assembled from `.env` values, depends on `db` being healthy, `LEXICON_AUTO_IMPORT` configurable.
- `frontend`: builds the frontend runtime target, `BACKEND_URL=http://backend:<port>`, publishes one host port.
- Tool services (compose profile `tools`):
  - `engine-test`: `docker compose --profile tools run --rm engine-test` runs `cargo test` for the engine (including property tests).
  - `backend-test`: runs backend tests against the local `db`.
  - `frontend-test`: runs vitest and lint.
  - `import`: runs the lexicon import.
- Short commands are wrapped in `scripts/test.ps1` (all tests) and listed in the README.

`.env.example` lists variable names with safe placeholders (for example `POSTGRES_USER`, `POSTGRES_PASSWORD=change-me-local-only`, `POSTGRES_DB`, `BACKEND_PORT`, `FRONTEND_PORT`, `LEXICON_AUTO_IMPORT`). Local values are throwaway and have nothing to do with production.

### 8.3 Dokploy (project "lagaligo")

Dokploy builds from `github.com/ziaac/lagaligo` (public). Build type is Dockerfile, which has the fields Dockerfile Path, Docker Context Path, and Docker Build Stage (Dokploy docs, build types page). Three services:

| Service | Type | Dockerfile path | Context | Stage | Public domain |
|---|---|---|---|---|---|
| `dbpg` | Dokploy PostgreSQL database | none | none | none | none |
| `backrust` | Application, Git provider, Dockerfile build | `codes/backend/Dockerfile` | `.` | `runtime` | none (internal only) |
| `frontrouter` | Application, Git provider, Dockerfile build | `codes/frontend/Dockerfile` | `.` | `runtime` | `lagaligo.zia.ac`, HTTPS with Let's Encrypt, container port of the Node server |

Environment variables set in the Dokploy UI (names only here):

- `backrust`: `DATABASE_URL` (built from the `dbpg` internal connection details, entered by the owner in Dokploy, never in the repo), `LEXICON_AUTO_IMPORT=true`, `BUILD_ID`, `PORT`.
- `frontrouter`: `BACKEND_URL` (the internal address of `backrust` on the Dokploy network), `PORT`.

Facts to verify in Task 1 before relying on them: the internal hostname that Dokploy gives an application, and how `BUILD_ID` can be supplied (Dockerfile build argument) from the commit. Dokploy's note that build arguments are not for secrets applies: `BUILD_ID` is not a secret, and no secret is ever a build argument.

Deployment proof (rules 9 to 11): after each deploy, request `https://lagaligo.zia.ac/api/health` through the Frontend proxy and check `build_id` equals the commit; fetch the served page and find a new string in the bundle; check both services.

### 8.4 Build time database rule

Nothing in a Dockerfile connects to a database. The Rust code uses `sqlx::query` and `sqlx::query_as` with `.bind(...)`. The macros `query!` and `query_as!` are banned (CI grep check in `scripts/`). `sqlx::migrate!` only embeds files.

## 9. Error handling and logging

- The Engine returns `Result`-free total functions with explicit `OutOfScope` reasons. It does not panic on user input (P9).
- The Backend maps database errors to 503 or 500, logs the cause with `tracing`, and returns only a code to the client. No retries except for transient connection errors at start-up (bounded, each pause logged).
- The import names every invalid line and never drops one silently.

## 10. Security

- Input size and shape are validated at the Backend boundary. Frontend proxy does not forward cookies.
- Containers run as non-root. The Backend has no public route.
- No secret in the repo, in build arguments, in images, or in logs. The Backend logs the names of environment variables it needs, never the values.

## 11. Decisions recorded and remaining check

Decided by the owner:

1. Status policy as in section 2.2. Nothing is `proven` by decision alone, and the support count is stored in the data.
2. No Lontara reader is available before the deadline. The whole derived table is `flagged`, and no document says it was reviewed.
3. The allowed final-consonant set is derived from data first (Task 2), then the owner confirms it. Unclear symbols are reported as out of scope, not guessed.

Remaining: the owner checks a sample of the generated table and the final-consonant set (Task 3).
