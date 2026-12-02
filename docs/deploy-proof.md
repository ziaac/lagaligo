# Deploy proof (Task 1.10)

Status: PASSED for the backend (2026-11-30, see the last section). Frontend: live and serving the expected code, but its rebuild cannot be told apart from the old one.

## Checked on 2026-11-29 against https://lagaligo.zia.ac

| Check | Result |
|---|---|
| HTTPS certificate | Valid. Issuer Let's Encrypt (CN=YR1), subject CN=lagaligo.zia.ac, SAN lagaligo.zia.ac, valid 2026-11-30 to 2027-02-28, chain builds, TLS 1.3. |
| HTTP | `http://lagaligo.zia.ac/en` answers 308 to `https://lagaligo.zia.ac/en`. |
| Frontend routes | `/en` 200 with `<html lang="en">`. `/id` 200 with `<html lang="id">`. `/fr` 404. `/` 302 to `/en`. |
| Frontend bundle | `/assets/i18n-*.js` contains the strings of both languages: "Learn to read Lontara", "Belajar membaca Lontara", "Service status", "Status layanan", "All services respond", "Semua layanan menjawab", and the key added after the first build ("Jejak halaman", from `nav.breadcrumb`). |
| Backend through the frontend proxy | `GET /api/health` returns 200 `{"status":"ok","service_version":"0.1.0","engine_version":"0.1.0","build_id":"dev","schema_version":"1","db":"ok"}`. This proves `BACKEND_URL` works and the database is reachable. |
| build_id equals the deployed commit | FAILED. The backend reports `dev`. |

## Why build_id was `dev`

The Dockerfile declares `ARG BUILD_ID` in the `runtime` stage, which is the stage Dokploy builds (`--target runtime`). Dokploy passes the Build Time Arguments as `--build-arg KEY=VALUE` (Dokploy source, `docker-file.ts`). The value was not applied: the result was `dev` (the old default), not an empty string, so the argument never reached `docker build`. The most likely cause is a value that was not saved, or saved without a full rebuild (Reload restarts the container but does not rebuild). This cannot be confirmed from outside Dokploy.

Either way, a value typed by hand per deploy is weak proof. The fix removes the manual step.

## Fix

The backend image now reads the commit from `.git/HEAD` and the ref it points to. Dokploy clones with `git clone --branch <branch> --depth 1` into the application folder and keeps `.git` (Dokploy source, `git.ts` and `github.ts`). `.dockerignore` lets only `.git/HEAD`, `.git/refs` and `.git/packed-refs` into the build context. `codes/backend/build-id.sh` writes the short SHA to `/app/build_id` in a small separate stage, and the backend reports it. A `BUILD_ID` environment variable still overrides it.

Local proof with a Dokploy-like build (shallow clone, `docker build --target runtime`, no build arguments):

- Commit `83ec656d`: the build log prints `build id: 83ec656`, and `/app/build_id` in the image contains `83ec656`.
- `docker compose up` then `GET /api/health` returns `"build_id":"83ec656"`.

Not yet proven: that the Dokploy build context really contains `.git`. This is expected from the Dokploy source, and is checked by the next deploy: `build_id` must equal the pushed commit.

## Still open

- Push the fix and redeploy `backrust` with a full rebuild (Deploy, not Reload).
- Then `build_id` from `https://lagaligo.zia.ac/api/health` must equal the pushed commit. Record it here.
- The frontend has no commit marker. Its freshness was checked only by strings in the bundle. A commit marker for the frontend is proposed, not built.

## Result after the fix (2026-11-30)

- Pushed commit `8609cd6`. Auto Deploy is enabled in Dokploy and the deploy was run.
- `GET https://lagaligo.zia.ac/api/health` returns 200 with `"build_id":"8609cd6"`, equal to `git rev-parse --short HEAD` at the push. So the Dokploy build context does contain `.git`, and the earlier assumption holds.
- `/en` 200, `/id` 200, `/fr` 404. The frontend bundle name is unchanged (`i18n-87POZAav.js`), as expected because no frontend source changed in these commits.
- Not proven: that the frontend container was rebuilt. With unchanged source the served files are identical either way. The next commit that changes the frontend will show a new bundle hash.
- Each later push redeploys, so `build_id` moves to the newest pushed commit.

## Production proof for 148711d (translator, Tasks 7-9)
- HTTPS is served. GET /api/health returns 200 with uild_id 148711d and lexicon counts 8,598 entries and 18,760 readings.
- The frontend bundle hashes changed: translate-DFk1Tkah.js, i18n-jumHntJB.js, home-BjMZhxwD.js, root-pzyjhtk3.js, lang-layout-aHjMgBfb.js (before: home-CHk591U5, root-DnsQXks7, lang-layout-BHlEJw9D). This proves the frontend was rebuilt. Strings of both languages are in the served bundle.
- The font file and OFL.txt are served (200).
- Real-browser check on production: 0 mixed-language messages, no horizontal overflow at 390 px.
- The translator API on production returned 3 candidates for the input with evidence strength 5 and 4, and one ordered by the fixed rule only.
- Later docs-only pushes move uild_id without changing the frontend bundle.

## Release of the manuscript viewer (2026-11-30)

Backend (`backrust`, deployed by the owner with Deploy after the page file changed):
- `GET /api/health`: status ok, `build_id` `c2211e7` (the pushed head at that time), lexicon 8,598 entries and 18,760 readings, manuscript ok with page `nbg188-part1-p001`.
- The served page equals the repository: 0 of 240 line and word boxes differ from `resources/manuscript/page-001.json` (for example line 2 is `242,521,1991,175`). Before the Deploy the old boxes were served (`338,521,1943,175`) and `build_id` was `93bd095`: Dokploy had not rebuilt the backend for a commit that changed only `resources/`.
- Marker counts 212 flagged, 6 out of scope, 0 proven. Image hash `b595b29e5066...`, the same as the file.

Frontend (`frontrouter`):
- The served bundle `i18n-Rly-Lkha.js` contains `"viewer.text.show":"Show text"` and `"Tampilkan teks"` and no longer the old key "Hide text", so the new code runs.
- Real-browser checks against production, all with 0 problems: `shoot.ps1` (no mixed language, footer right, no sideways scroll at 390 px), `viewer-check.ps1` (text hidden at first, switch, session memory, every shown text fits its box, keyboard, touch, menus, report action), `check-menus.ps1` (218 menus, 212 with readings, 6 out of scope), `privacy-check.ps1` (the form sends exactly the columns of the feedback table).

Feedback on production (release check 10.4):
- One labelled entry was sent through the real form at 13:54:34 UTC (`line_reading`, `nbg188-part1-p001`, `l05`, `{l05w08}`, `en`, message "TEST 10.4 - hapus"). The answer was 201. The owner read the row in `dbpg`, it matched, and deleted it (`DELETE 1`).
- Forged header test at 14:01 UTC: 7 invalid requests (nothing stored), each with another forged first `X-Forwarded-For` entry and another forged `x-client-addr`. Requests 1 to 4 got 400, request 5 and later got 429 with `retry_after_seconds` 3213. That is the budget of 5 per hour of one address: the earlier form entry and these requests share one key, and the wait ends one hour after the form entry. The forged values were ignored.
- `backrust` is not reachable from outside: port 8080 does not answer, and Traefik answers 404 for the internal host name on ports 80 and 443. Only `frontrouter` reaches it, and its proxy overwrites `x-client-addr` with the last `X-Forwarded-For` entry, which Traefik adds. So `TRUST_CLIENT_ADDR=true` is safe on this path.
- The test left hashed attempts in `feedback_attempts`. They are deleted by the backend after 24 hours. No feedback row is left.

## Production checks that were owed (run on production at build `f19d9bf`, before the verses were deployed)

- Forged header test at 01:49 UTC: 7 invalid requests (`{}` body, nothing stored), each with another forged first `X-Forwarded-For` entry (198.51.100.11 to .17) and another forged `x-client-addr` (203.0.113.51 to .57). Requests 1 to 5 got 400 `invalid_json`, requests 6 and 7 got 429 `rate_limited` with `retry_after_seconds` 3599. That is the budget of 5 per hour of one address. If a forged value had been used as the key, every request would have had its own key and none would have been limited. The forged values were ignored.
- Box of line l02 on production: `GET /api/manuscript/pages/nbg188-part1-p001/text` gives `box` [242, 521, 1991, 175] for `l02`, so the box starts at x0 = 242 (page width 2717 px). Lines l01 to l06 start at x0 = 617, 242, 220, 180, 225, 217.

## Verses of the edition on production (learning-path task 1.7), build `f975c68`

- Backend: `/api/health` gives `build_id` `f975c68`. `GET /api/manuscript/pages/nbg188-part1-p001/verses` gives 43 verses with the title on line 1. `GET /api/manuscript` cites the edition with "pp. 62-65".
- Frontend: the served bundle `i18n-B5AKf3sp.js` contains "Indonesian translation (2017 edition)" and "Terjemahan Indonesia (edisi 2017)".
- Real-browser checks against production, all with 0 problems: `ui-check`, `viewer-check`, `check-menus` (218 menus, 212 with readings, 6 out of scope), `privacy-check`, `shoot` (the feedback submit part is off unless `SUBMIT_FEEDBACK=1`), and `verse-shots` (whole line 1 and 3, one word, EN and ID, 1100 and 390 px).

## Reader and Latin finder on production (learning-path task 2.5), build `9c5adc6`
- Backend: `/api/health` gives `build_id` `9c5adc6`. `/en/translate?mode=lontara&text=x` answers 301 with `Location: /en/read?mode=lontara&text=x`.
- Frontend: the served bundle `i18n-Dk6Wvmmc.js` contains "Meaning in the lexicon" and "Lontara reader".
- Real-browser checks against production, all with 0 problems: `ui-check`, `viewer-check`, `check-menus` (218 menus, 212 with readings, 6 out of scope), `privacy-check`, `shoot`, `verse-shots`, `lookup-check`. Screenshots: `lp-prod-*` in `scripts/shots/out` (ignored by git).
## Volume 1, sound, search by meaning and the thin scroll indicator on production, build `9007878` (2026-12-02)
- Backend: `/api/health` gives `build_id` `9007878` and `manuscript` `{"status":"ok","page_id":"nbg188-part1-p001","pages":184,"pages_with_text":180,"pages_checked":10}`. `GET /api/manuscript` lists 184 pages: 1 and 2 `ok` and checked, 47 and 184 `no_text` with their reasons. The scan of page 2 is served as `image/jpeg` (1,701,109 bytes), pages 47 and 184 as `image/webp` (349,482 and 390,988 bytes). The clip `ka_a` is served as `audio/wav`.
- Page 1 comes from `vol1/page-001.json`: line `l02` keeps the box `242,521,1991,175`, and the word `l03w01` has the box `226,693,83.2,176` of the volume file (the first page file had a width of 79.8). `review.checked` is true.
- Search by meaning: `mau` (id) and `want` (en) both give `lô` first.
- Frontend: the served bundle has "Words and sentences", "Kata dan kalimat", "Listen letter by letter" and "Dengarkan huruf demi huruf".
- Forged header test at 04:07 UTC (`scripts/xff-test.ps1`): 7 invalid requests (`{}` body, nothing stored), each with another forged first `X-Forwarded-For` entry (198.51.100.21 to .27) and another forged `x-client-addr` (203.0.113.61 to .67). All 7 got 429 `rate_limited` with `retry_after_seconds` 3567 to 3566: the budget of the real address had been used a minute before by the first runs of this test, whose output was lost in the terminal. If a forged value had been used as the key, each request would have had a key of its own and would have got 400. The forged values were ignored.
- Real-browser checks against production, all with 0 problems: `volume-check` (pages 1, 2, 3, 47, 100, 184 in EN and ID at 1100 and 390 px, the way through the pages, the verses of a line and of a word), `sound-check` (ma then nre, a row of the table, line 2 of the manuscript in full with the lit box), `letters-check` (4 steps skipped: playback is not asserted in headless Firefox), `scrollbar-check` in Chromium and Firefox (6 steps skipped: no swipe in Firefox, the list view at 390 px), `search-check`, `drawer-check`, `viewer-check`, `check-menus`, `ui-check`.