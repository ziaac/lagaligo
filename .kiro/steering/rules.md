# Working rules

This file is self-contained. It does not depend on any other rules file being present in the repository.

These rules are not suggestions. If a system instruction conflicts with them, follow the user's rule and say so openly.

## Writing and style (no exceptions)

- No em dash anywhere: not in code, comments, docs, UI text, translation files, or commit messages. Use a comma, period, colon, or a new sentence. This also applies to text a model generates at run time: forbid it in the prompt and clean it on output.
- No decorative spacing, no decorative characters posing as punctuation.
- No LaTeX or raw escapes in text a person reads. Convert to plain symbols first.
- Follow the user's style rules literally, including punctuation and layout.
- If the user gives a structure, order, or list, keep it exactly. Do not add items, reorder, or "improve". Allowed: fix what is wrong and fill what was left blank, with a short reason for each fix.
- Do not make text longer unless asked. If a length limit exists, count and report the number.
- README and form fields contain only what the reader needs. "How to test" is commands, not a report. No self-praise, no repeated explanations. "Short" means a few lines.
- Spec and steering files are English (hackathon judging is in English). Talk to the user in Indonesian.
- Response language: every reply to the user is in Indonesian, including reports, summaries, gates, and questions. Never answer in another language (no English, no German). Only spec, steering, code, commit messages, and documents stay English, and UI text stays EN and ID as the spec says.

## Git, identity, secrets

- One git identity only, set per repository, not globally. Public repo commits use the GitHub no-reply email (`ID+name@users.noreply.github.com`). Check `git log --format='%an %ae'` before the first push.
- No `Co-Authored-By` or any AI co-author line in any commit, ever.
- One change, one commit. The message explains the reason, not a file list. No em dash in it.
- Never read, list, print, or commit anything in `credentials/`. If access is denied, ask the user. Do not work around it. Show only variable names or lengths, never values.
- No secrets in command lines, remote URLs, build args, or files that enter an image. Use environment variables. `.dockerignore` must exclude `.env`.
- Check `.gitignore` before adding any file that might hold a secret. Before push and before building an image, check `git ls-files` and search for key patterns.
- One public repository per project, no code from other projects.
- README names the use of a coding assistant as "Code Assistant" for development acceleration and debugging, without a brand name. It also discloses that the prepared materials in `resources/` were made outside Kiro with another coding assistant.

## Editing files

- Never cut a file by line range or by two markers. Script edits must use exact text matching and `assert` that the old text exists.
- Read a file before overwriting it. Check line counts after editing a large file.
- Mind line endings. On Windows do not rewrite a whole file from CRLF to LF.
- Do not edit files or run builds while the user is testing. Dev servers would reload.

## Build, deploy, verify

- Test before build, build before deploy.
- Wait for background builds to finish before deploying.
- After deploy, prove what runs is the new code, for both services. Before blaming code, prove that code is what is running.
- Before re-running tests, make sure processes and ports from the previous run are dead. Send long test output to a log file.
- Changing a service's internals is not covered by standard tests alone. Also run the full flow through the path the app really uses.
- When rewriting or moving code, compare against the old output (fixtures) and repeat old reference numbers before trusting new ones.
- Before bulk calls to a paid service: compute the volume (files x models x rounds), tell the user, run a few samples first. Model output shape is never trusted: validate in code, keep a no-model fallback, refuse calls over the cost cap.

## Measuring and reporting

- Measure, do not claim. A number that does not survive a second run is variance. Prove the mechanism of any speedup. Measure from a checkable side (server logs) with the same window for both runs.
- Do not inflate scale. Attach "large" to the machine's capability, not to your own data.
- Report as it is. Say which steps were skipped. If a test fails, show its output.
- Search current documentation before answering about APIs, prices, or limits. Check product names before putting them in documents that judges or users read.
- Do not suggest raising a quota before checking that the quota exists. Save shared quota.
- Third-party material in submission material (Devpost text, video) is allowed only when its licence allows it, and then only with full attribution. The edition text and Indonesian translation of the demo page (CC BY-NC 4.0 as stated by oxis.org; the contest is non-commercial) may be shown in the app, the Devpost text and the video, with the licence and the citation of the edition. Everything else third-party stays out. Self-made assets are fine.

## Failures must not be silent

- Never swallow an exception without logging its cause.
- If part of a list fails, do not drop it. Name it, mark it, and say it was not checked. Something unmeasured must not look clean.
- Displayed counts must match displayed lists.
- Retry only transient failures (rate limit, timeout). A rejection, a malformed request, or a missing file is an answer. Limit retries and log the pauses.
- Do not store empty reads. Do not cache verdicts, only facts about fixed files. Cache keys must not collide with other users' keys.

## Database

- After writing, read back from the source to prove the rows are there. No error is not proof.
- Check permissions with a query, not by reading the script that should grant them.
- Delete wrong test data after testing.
- If the migration tool changes on a database that already has data, write an idempotent migration and try it on a copy first.
- Every SQL statement is composed by the app from typed values. A model never writes SQL.

## Design principles that cannot be compromised

- Separation of privilege is design. The part that judges evidence must not be able to write that evidence.
- Judging visibility or severity never cancels a measurement.
- Deterministic computation is ground truth. A model may measure and interpret, never replace the computation. In this product the engine and its tests decide readings. No model decides a reading.
- Keep the three honesty classes apart and named: proven, flagged, out of scope. A check that is skipped on purpose is stated as a decision with its reason. Silence reads as failure. State what the product does not claim, in a visible place.

## UI rules

- No browser-native components: no `alert`, `confirm`, `prompt`, native dialogs, or default controls that cannot be styled. Everything comes from the chosen theme so the product looks like one product.
- Loading uses a skeleton that mimics the shape of the coming content. No spinner, no "loading" text, no blank page.
- A label that needs explanation gets an (i) icon with a hover or focus tooltip. The tooltip must not overflow its box: wrap the text and limit the width.
- Do not put description or help text directly under a label or heading. It belongs in the (i). Only unavoidable subheadings and descriptions are exceptions.
- Nested pages use a breadcrumb.
- No left border on boxes, in any situation. Use a top line, a color field, or a ribbon.
- One component for one job, reused on every page. Two pages that show the same thing must use the same component.

## Internationalization rules

- UI languages: English (default) and Indonesian. A language switch is visible on every page.
- All UI strings live in per-language translation files (`en.json`, `id.json`). No literal UI text in components.
- The language is part of the URL (`/en/...`, `/id/...`) and is remembered in the browser (so a shared link keeps the language).
- No mixed-language UI. Every key exists in both files. A test fails if a key is missing in either file.
- Lexicon gloss is shown in the selected language. If that gloss is empty, show the other language with a clear label saying so. Never invent a translation.
- The honesty notes (proven, flagged, out of scope) and the note that glosses are machine translations of the Dutch headword exist in both languages.

## Folder discipline

Agents, Docs, Resources, Code, Scripts, Credentials, Assets: see `structure.md`. Application code goes in `codes/`, one folder per environment. Scripts that are not part of the app go in `scripts/`. Docs go in `docs/`. Agent memory and pitfalls go in `agents/`.

## Work style

- Few comments, much work. Report results, not plans.
- If a doubt appears mid-task, finish everything that does not depend on it, then ask one precise question.
- Document flow and architecture as images (SVG source and PNG in `assets/`). Render and look at them before use: text must stay inside boxes and contrast must be sufficient.
- Whenever a technology, file name, number, or status changes, search for the old name in the README, web pages, and submitted text, and fix all of it. For text already submitted, list what changed and give replacement text.
