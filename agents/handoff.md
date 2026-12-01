# Handoff for a new session (written 2026-12-01, updated 2026-12-02)

## Update 2026-12-02 (read this first)
- Pushed and live at `2b933f5`: search by meaning (`/api/search`, third mode of the reader), the engine accepts a typed `u`, a stem of one vowel is not offered, thin scroll indicator, letters and sounds page (`/:lang/letters`, `GET /api/letters`, `GET /api/letters/audio/{key}`).
- Committed locally, NOT pushed (the owner reviews first): the menu of a word no longer blocks the page behind it (`e8f9e36`), the page is renamed "Words and sentences" / "Kata dan kalimat", the home order is letters, words, manuscript, and the logo says "Reborn" (`f4a5bc0`). Then the sound of the syllables (see `docs/syllable-sound.md`): its commit comes after these.
- Reminder for the owner before the deploy that carries the letters page: add `resources/lontara-letters/**` to the Dokploy Watch Paths of backrust (the Dockerfile copies the 138 clips).
- Helpers: `agents/edit-helpers.ps1` (exact edits that stop on a mismatch). In PowerShell `R`, `Rp` and `Sc` are aliases of cmdlets: never name a function with them. `Start-Process` chains die when the tool call ends: use `run_in_background` for a chain of Docker commands.
- Still not done: task 3 (Lontara side of the affix finder, waits for the owner to review `docs/affix-rules.md`), task 4 (home page with three steps, rules page), task 6, the spec "submission".
- The header has no menu. The three ways in are the buttons of the home page.

(Older text follows. Where it says "Lontara reader", the page is now called "Words and sentences".)

Read this first, then `.kiro/steering/*.md` (product, rules, tech, structure) and `.kiro/specs/learning-path/`.
Reply to the owner in Indonesian (rule). Specs, steering, code, docs, commit messages: English. No em dash anywhere. UI text EN and ID.

## Project
"La Galigo Reborn", Kiroween 2026 (Resurrection), deadline 4 December 2026 14:00 PT. Repo `d:\HACKATHON\KIROWEEN`, public `github.com/ziaac/lagaligo`, production `https://lagaligo.zia.ac` (Dokploy, services `frontrouter` and `backrust`, db `dbpg`). Git identity is the GitHub no-reply of `ziaac`. No Co-Authored-By. Explicit `git add`, one change one commit.

## The new direction (owner, 2026-12-01)
The app is no longer a "translator". It is a learning path to read Lontara through the original La Galigo page. Spec: `.kiro/specs/learning-path/` (approved). Order of work set by the owner: 6 verses (done), 4+5 Reader and finder (in progress), 1+3 home and rules page, 2 letters and sounds (BLOCKED until the owner has reviewed the audio).

## State of the work
Done and live on production at `f975c68`:
- Specs 1 (orthography engine), 2 (manuscript viewer), 3 (ui-polish, revision 2) finished.
- Modern spelling table (`codes/engine/data/modern_map.csv`, `modern.rs`, `docs/modern-spelling.md`), approved by the owner, shown in bold with the Matthes spelling small and muted (tooltip text fixed by the owner).
- Learning-path task 1: verses of the edition (`resources/manuscript/page-001.verses.json`, owner's file), validator `codes/backend/src/verses.rs`, `GET /api/manuscript/pages/{id}/verses`, `VerseBox` (whole line) and `VerseLine` (word or phrase: "Line n: translation"), Disclaimer claim, citation pp. 62-65 served by `/api/manuscript` when the verses are valid.
- The forged X-Forwarded-For test and the l02 box (x0 = 242) were recorded in `docs/deploy-proof.md`.

Pushed to `origin/main` at `9c5adc6` but NOT yet confirmed deployed (production still showed `f975c68` at the last check). Three commits:
1. `a1eb2e7` engine and backend: `lookup.rs` (four match levels, Latin affix cuts, `affix_map.csv`), `loose_key` in `modern.rs`, `latin_lookup.rs` (in-memory index built lazily from the DB, `OnceCell`, tokio feature `sync`), `/api/encode` now returns `lookup` per word, `docs/affix-rules.md`.
2. `9dac284` rename translator to "Lontara reader" (`/:lang/read`, 301 redirect from `/:lang/translate` keeping the query, keys `read.*`, `nav.reader`, visible note `read.note`), the line match box shows the verses, README and `assets/architecture.svg/png` updated.
3. `9c5adc6` `LookupView`, `SplitItem`, `lib/lookup.ts`, Latin examples `manre`, `meloka manre`, `mata`, `lalo`, Disclaimer claim `disclaimer.claims.lookup` (numbers checked against `docs/affix-rules.md`), `scripts/shots/lookup-check.*`.

All tests were green locally before the push (engine 86+9+1+1+1+14, backend 16+22+4+14+2+10+34+11+13, frontend 13 files). Local browser checks all 0 problems (`ui-check`, `viewer-check`, `check-menus`, `shoot`, `privacy-check`, `verse-shots`, `lookup-check`).

## Immediate next steps
1. Wait for Dokploy, then prove the deploy: `/api/health` `build_id` is `9c5adc6`; the served bundle (find it from `https://lagaligo.zia.ac/en/read`, use `Invoke-WebRequest`) contains "Meaning in the lexicon" and "Lontara reader"; `curl -I https://lagaligo.zia.ac/en/translate?mode=lontara&text=x` gives 301 to `/en/read?...`.
2. Run the checks on production: `$env:BASE='https://lagaligo.zia.ac'` then `scripts/shots/{ui-check,viewer-check,check-menus,privacy-check,shoot,verse-shots,lookup-check}.ps1` (each prints "problems: 0"). Screenshots: `TAG=lp-prod powershell -File scripts/shots/polish-shots.ps1` (the "before" set is `lp-before-*`, taken from production at `f975c68`). `lookup-check` also writes `latin-*` screenshots with `TAG`.
3. Mark tasks 2.5 (deploy proof) done in `.kiro/specs/learning-path/tasks.md`, add the proof to `docs/deploy-proof.md`, commit, then REPORT to the owner (gate of task 2 and the Latin finder) in Indonesian with before and after screenshots.
4. Report to the owner: the results of the Latin lookup (numbers in `docs/affix-rules.md`): 218 demo words typed as the edition spells them: 101 found as a whole word (22 Matthes, 36 folded, 38 modern, 5 loose), 42 only through a stem, 75 none; 51 words with q (35 different), 32 found only because q is ignored; mandatory tests pass (`lêñroñg`, `bôene`, `wårroeñg`, `gâm̃på`; `manre` finds ânre, Spijs h. 1061, through ma- + anre; `meloka` finds ló, Willen h. 1110). Doubtful findings listed in the doc (`mua`, `patigana`, `natuju`). Risk: the Matthes level wins before the modern level (a typed modern j vs Matthes j).
5. Ask the owner to review `docs/affix-rules.md` (the affix table and meanings are marked convention; the owner gave the meanings) before the finder is shown for LONTARA input (task 3.4 onward). The Latin side is already live.

## Pending tasks (see tasks.md)
- Task 3 Lontara side: `propose_splits` on Lontara syllables with the carrier letter ᨕ, backend batch query for stems, `splits` in `/api/decode`, `SplitList` in the word card, summary mark "via stem". Latin forms of the table and the measurement exist; Lontara forms in `affix_map.csv` are drafts (-eng ᨕᨛ, -ang ᨕ to check against the engine and report forms that cannot be used). Gate: owner reviews the table and result first.
- Task 4: home page with three steps (Letters and sounds, Reading rules, Read the manuscript) plus a small link "Lontara reader"; step 1 shows "Coming soon" without a link until `LETTERS_READY`; page `/:lang/rules` with three rules and clickable examples from page words (examples chosen by running the engine, tests required; initial prenasalized letters are out of scope in decode, show `mpunga` as an honest example).
- Task 5 BLOCKED: letters and sounds (138 syllables, `resources/lontara-letters`, audio 10.7 MB). Wait for the owner's audio review. REMIND the owner to add `resources/lontara-letters/**` to the Dokploy Watch Paths of backrust when this task is built. e, ae signs and the name "Tappu" carry the flagged icon.
- Task 6: update `product.md` and README for the new scope (README already uses "Lontara reader" in two places).
- The spec "submission" (README, `docs/kiro-usage.md`, `docs/devpost.md`, `docs/video-script.md`, a Kiro hook) was never written. Wait until the owner asks.
- The owner said they will review (a) syllable audio and (b) the manuscript page separately. Do not start the audio page before.

## Decisions to remember
- Third-party material: the owner decided that the edition text and Indonesian translation (CC BY-NC 4.0 as stated by oxis.org) may be shown in the app, Devpost and video with citation and licence. `rules.md` and `product.md` were changed. MIT covers code only.
- Affix finder: splits only for a word whose whole word has no entry; a stem with at most one vowel group needs a reading of weight 3 or more (data file setting); at most 1 prefix and 2 tails; after a prefix ending in a, also try "a" + rest; q is ignored (Matthes does not mark it); e and é are taken as the same in the loose level.
- Verses: the file maps verses to lines, not to words, so a selected word shows the translations of all verses of its line, each once. Whole-line selection shows the full verse box.
- Citations: Page file says pp. 62-64, verses file says pp. 62-65. Both stay as they are. The Disclaimer uses the verses citation (pp. 62-65).
- `cap_tier` in `codes/backend/src/marker.rs` stays the only place that decides a marker tier. Lexicon evidence, splits, modern spelling and audio are flagged.
- UI rules: no uppercase or letter-spacing (a CSS test enforces it), no left border on boxes, skeletons for loading, `(i)` tooltips max 24 rem, no literal UI text in components (eslint `react/jsx-no-literals`: use constants or computed strings outside JSX).

## Commands
- All tests: `powershell -File scripts/test.ps1` (about 5 minutes, run it in the background and poll the log; the tool cuts long foreground commands).
- One service: `docker compose --profile tools run --rm --build engine-test|backend-test|frontend-test`.
- Local stack: `docker compose up -d --build` (frontend on `http://localhost:3000`, API through `/api`). Run builds in the background and poll the log. A foreground command that times out is killed and so is its build.
- Browser checks: `scripts/shots/*.ps1` with `BASE` for production (unset for local) and `TAG` for screenshot names (output in `scripts/shots/out`, ignored by git).
- Spec checks: `scripts/check-disclaimer-sources.ps1` (56 passages), `scripts/validate-manuscript.ps1`.
- Measurements print with `--nocapture`: `modern_edition.rs`, `latin_lookup.rs`.

## Gotchas
- `git push` can hang at the Git Credential Manager. Kill `git-remote-https` and `git-credential-manager`, retry once, otherwise ask the owner to push. It worked on the last attempt.
- .NET file calls (`[IO.File]::ReadAllText`) resolve relative paths against the process directory, not the PowerShell location. Use absolute paths. Files in the repo are mixed LF and CRLF: match the file's ending when you insert text. `Set-Content -Encoding utf8` adds a BOM in Windows PowerShell: strip it.
- Large PowerShell here-strings with `@(,@(...))` arrays sometimes fail silently. Prefer `fs_write` for new files and small separate edits with exact-match asserts (`str_replace`-style helper).
- `git mv` stages renames immediately and a later `git add` of other files commits them. Check `git diff --cached --name-only` before every commit.
- The backend `manuscript::load` takes exactly one `*.json` Page file and now skips `*.verses.json`. `.dockerignore` and the backend `Dockerfile` must list each file of `resources/manuscript` that the image needs (the verses file is listed).
- The Matthes spelling is `canonical` in candidates; the evidence readings keep raw marks. `to_modern` is for Matthes input only (it turns j into y), never for typed modern text.
- Production `DATABASE_URL` and anything in `credentials/` must never be read or printed.
- Do not edit files or rebuild while the owner is testing.

## Files worth opening
`.kiro/specs/learning-path/{requirements,design,tasks}.md`, `docs/modern-spelling.md`, `docs/affix-rules.md`, `docs/deploy-proof.md`, `codes/engine/src/{modern,lookup}.rs`, `codes/backend/src/{verses,latin_lookup,api,viewer,manuscript}.rs`, `codes/frontend/app/{routes/read.tsx,components/{LookupView,VerseBox,ReadingList,CandidateRow,ReadingSpelling,LineSummary,DecodeResultView}.tsx,lib/{reading,lookup,verses,lineMatch}.ts}`.
