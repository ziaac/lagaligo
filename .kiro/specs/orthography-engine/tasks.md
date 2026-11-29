# Tasks: Orthography Engine

Order matters. Task 1 is an empty skeleton that runs locally and on Dokploy. No feature work starts before Task 1 is verified on `https://lagaligo.zia.ac`.

Commit rules: one change per commit, message explains the reason, no em dash, no AI co-author line.

- [x] 1. Skeleton: frontend, backend with one health endpoint reading PostgreSQL, local Compose, Dokploy deploy
  - [x] 1.1 Verify versions from official sources (Rust toolchain image, Node LTS image, PostgreSQL image, `axum`, `tokio`, `sqlx`, `react-router`, `cargo-chef`, `vitest`). Pin exact versions. Write them with source and date in `docs/versions.md`. _Requirements: 1, 11_
  - [x] 1.2 Create `codes/engine` as an empty library crate with one test, and `codes/backend` with a Cargo workspace at the repo root. _Requirements: 1.1_
  - [x] 1.3 Backend: `GET /api/health`. Migration `0001_app_meta.sql` (table `app_meta`, row `schema_version`). Health reads that row from PostgreSQL and returns `status`, `service_version`, `build_id`, `schema_version`, `db`. Return 503 `db_unavailable` and log the cause when the query fails. Use runtime queries only. _Requirements: 1.2, 1.3, 7.8_
  - [x] 1.4 Frontend: React Router app with `/` redirect to `/en`, a bare home page, `/api/*` proxy resource route, and a block that shows the health result using a skeleton while loading. English and Indonesian files exist with the same few keys and a visible language switch (the full i18n comes in Task 9, but the switch and the parity test start here). _Requirements: 1.4, 9_
  - [x] 1.5 Dockerfiles: `codes/backend/Dockerfile` (chef, planner, builder, test, runtime) and `codes/frontend/Dockerfile` (deps, build, test, runtime). Root `.dockerignore`. Add a CI-style grep script `scripts/check-no-query-macros.ps1`. _Requirements: 1.1, 7.8_
  - [x] 1.6 `docker-compose.yml`, `.env.example` (committed), confirm `.env` is ignored by git and by `.dockerignore`. Tool services: `engine-test`, `backend-test`, `frontend-test`. Add `scripts/test.ps1`. _Requirements: 1.1, 1.7_
  - [x] 1.7 Local proof: `docker compose up --build`, open the frontend, see the health result from the local PostgreSQL. Run `docker compose --profile tools run --rm engine-test` and the other tests. Show real output. Stop and remove old processes and ports before each re-run. _Requirements: 1.1, 1.2_
  - [x] 1.8 `git ls-files` review and secret-pattern search. Check `git log --format='%an %ae'` shows the no-reply identity. Push. _Requirements: 1.7_
  - [x] 1.9 Dokploy (the owner does the clicks, the agent supplies the exact settings from design section 8.3): create `dbpg`, `backrust`, `frontrouter` in project "lagaligo", set environment variables in the Dokploy UI (the agent never asks for the values), add domain `lagaligo.zia.ac` with HTTPS and Let's Encrypt to `frontrouter`, deploy. Verify first the internal hostname of `backrust` and how `BUILD_ID` is passed. _Requirements: 1.4, 1.7_
  - [x] 1.10 Deploy proof: `https://lagaligo.zia.ac` loads over valid HTTPS, shows the health result, `build_id` equals the pushed commit, a new string is present in the served frontend bundle, and both services were checked. Record the evidence in `docs/deploy-proof.md`. _Requirements: 1.4, 1.5, 1.6_
  - **Gate: stop and report to the owner before Task 2.**

- [x] 2. Mapping study (derive the Matthes mapping table from evidence)
  - [x] 2.1 Write a read-only analysis script in `scripts/` that aligns Latin symbols to Lontara components using readings with `lontara_status = agree`, and counts support per symbol and per sequence. It must not change `resources/`. _Requirements: 2.1, 2.2_
  - [x] 2.2 Produce `codes/engine/data/matthes_map.csv` with `symbol`, `unit`, `lontara_component`, `status`, `support`, `note`. Store `unicode_name_match` and `agree_support` per row. Compute `status`: `proven` only for plain consonant plus a, i, u, o rows with a name match and support of at least 1, `flagged` for everything else (e, ae, prenasalized, marks, and all derived Matthes rules, with the note "flagged: derived from data, not reviewed by a Lontara reader"). List unmapped symbols and rare symbols (likely extraction noise) separately. Do not guess. _Requirements: 2.2, 2.3, 2.4_
  - [x] 2.3 Derive the allowed final-consonant set from the data and list it with counts. _Requirements: 4.2_

- [ ] 3. Sample check gate: owner checks samples of the Mapping table (3.1 and 3.2 are done; the owner's sample check itself is not recorded yet, see `docs/mapping-owner-notes.md`. No status depends on it)
  - [x] 3.1 Present a sample of the table with support counts, the unmapped list, and the final-consonant set. The owner confirms the set and records a dated sample check note. No status changes by decision. _Requirements: 2.8_
  - [x] 3.2 Record the owner's confirmation of the final-consonant set. Keep statuses as computed. _Requirements: 2.3, 2.5, 6.1_

- [x] 4. Engine: Latin to Lontara
  - [x] 4.1 Letter table constant and the CSV equality test. _Requirements: 2.7_
  - [x] 4.2 NFC and case normalization, longest-match tokenizer driven by the Mapping table, unmapped symbol handling. _Requirements: 2.4, 2.5_
  - [x] 4.3 Syllable parser and `encode`, with `omitted` (final consonants and geminates), prenasalized letters, and the 64 character limit. _Requirements: 3_
  - [x] 4.4 Tier assignment from the rows used. _Requirements: 6.1, 6.4_
  - [x] 4.5 Example tests for the five hypothesis rows from design section 2.2. Report which hold and which do not. _Requirements: 3_

- [x] 5. Engine: Lontara to ranked candidates
  - [x] 5.1 Lontara syllable parser and out-of-scope handling (unknown character, over 24 syllables, empty). _Requirements: 4.6, 4.7_
  - [x] 5.2 Beam search over coda choices with gemination, rendering through the Mapping table, forward verification of every candidate. _Requirements: 4.1 to 4.3_
  - [x] 5.3 Evidence input type and the fixed ranking rule with its weight table. Cap, `truncated`, deterministic order, multi-word handling. _Requirements: 4.4, 4.5, 4.8, 5.2, 5.3_
  - [x] 5.4 Types that make `Proven` unreachable for evidence (no setter path). _Requirements: 6.2, 6.3_

- [x] 6. Property-based tests (`proptest`), run in Docker
  - [x] 6.1 Generators for valid Latin words and for arbitrary Unicode strings. _Requirements: 11.1_
  - [x] 6.2 Implement P1 to P12 from design section 3. Save failing seeds as regression cases. _Requirements: 11.1_
  - [x] 6.3 If a property fails, show the output and fix the code or the stated property, and say which. _Requirements: 11.1_

- [x] 7. Lexicon schema and import
  - [x] 7.1 Migration `0002_lexicon.sql` (design section 4). _Requirements: 7.1_
  - [x] 7.2 `import_lexicon` binary: lock, hash check, strict parse with named invalid lines, one transaction, upserts with bound parameters, delete of absent entries, Engine-computed columns, read-back count check, run record. _Requirements: 7.2 to 7.9_
  - [x] 7.3 Tests against the local PostgreSQL: first import, second import is "unchanged", a changed copy of the file updates and removes rows, an invalid line aborts with no change, entries without readings and without gloss are kept. Delete test data afterwards. _Requirements: 7.3 to 7.7_
  - [x] 7.4 Real run on the local database. Print counts and compare with `resources/lexicon/summary.json` (8,598 entries, 18,760 readings). _Requirements: 7.6_

- [x] 8. Backend API
  - [x] 8.1 `POST /api/encode` and `POST /api/decode` with input limits and error codes. _Requirements: 8.1 to 8.3_
  - [x] 8.2 Evidence lookup by `lontara_engine`, passing plain data to the Engine, returning glosses in both languages and the readings' statuses. _Requirements: 5.1, 5.5, 8.4_
  - [x] 8.3 Backend tests including a full path through HTTP with the local database. _Requirements: 8_

- [x] 9. Frontend: language switching and translator
  - [x] 9.1 Complete i18n: `/:lang` routes, redirect from `/`, cookie memory, switch that keeps the page and the query. _Requirements: 9.1 to 9.6_
  - [x] 9.2 Parity test (keys, empty values, placeholders, no em dash) and ESLint `react/jsx-no-literals`. Prove the parity test by breaking a key on purpose, seeing it fail, then reverting. _Requirements: 9.7 to 9.9_
  - [x] 9.3 Translator page `/:lang/translate`: input, Latin to Lontara result with omitted consonants shown, Lontara to candidates with ranking, evidence cards, tier badges, skeletons, breadcrumb, (i) tooltips. Shareable via query string. _Requirements: 3, 4, 5, 6_
  - [x] 9.4 `GlossView` and `pickGloss` with fallback label, uncertain mark, and the machine-translation note in both languages. _Requirements: 10_
  - [x] 9.5 `LimitsPanel` with proven, flagged, and out-of-scope explanations, visible on the translator page, in both languages. It also states: the final consonant set is only what Matthes's spelling shows (`ng`), a glottal stop is out of scope and not wrong; the exact reason of `name_mismatch` rows (VA); and the thresholds 3, 10 and 90 percent as changeable choices. _Requirements: 4.10, 6.5, 6.6, 6.8, 6.9_
  - [x] 9.6 Check no mixed-language page in both languages. _Requirements: 9.10_

- [x] 10. Measurement report
  - [x] 10.1 Script that compares `encode(latin_norm)` with stored Lontara for `agree` readings and lists every mismatch by cause. Store the report in `docs/`. Report numbers as found. _Requirements: 11.3, 6.7_

- [x] 11. Release checks
  - [x] 11.1 Run all tests in Docker (engine, backend, frontend). Show output. _Requirements: 11.2_
  - [x] 11.2 Search the whole repo for em dash and fix. Check `git ls-files` and secret patterns. _Requirements: 11.5_
  - [x] 11.3 Deploy to Dokploy and repeat the deploy proof for both services. Check the translator on `lagaligo.zia.ac` in both languages. _Requirements: 1.6_
  - [x] 11.4 README: what the project is, how to run and test (commands only), what is not claimed, the disclosure that `resources/` were prepared outside Kiro with another coding assistant, and the use of a Code Assistant for development acceleration and debugging. Architecture diagram as SVG and PNG in `assets/`, rendered and checked. _Requirements: 11_
