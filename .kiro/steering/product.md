# Product: La Galigo Reborn

Hackathon: Kiroween 2026, category Resurrection. Deadline: 4 December 2026, 14:00 Pacific Time. No extensions.

## What it is

A web app for learning to read Lontara (the Bugis script) using one real page of the Leiden manuscript NBG-Boeg 188.

The core is a deterministic, two-way orthography engine:

- Latin to Lontara: one input gives one Lontara string.
- Lontara to Latin: one input gives several ranked reading candidates. Lontara does not write final consonants or geminated consonants, so one Lontara string has many possible readings.

Candidates are backed by evidence from the Matthes 1874 lexicon. Every result carries an honesty tier (see below). The model never decides a reading. Only code decides.

## Honesty tiers (shown on every result, in both languages)

- Proven: a fact the code checks itself. Example: re-encoding a candidate with the engine gives exactly the input Lontara.
- Flagged: supported by something that has not been audited, or depends on a mapping that is not validated. Lexicon evidence is always flagged. Anything that depends on the vowel signs e or ae (the letters.csv rows with a "to confirm" romanization) is flagged.
- Out of scope: the method cannot say. Example: characters outside the table, word segmentation of unspaced text, meaning of whole sentences.

Status policy for the mapping table: a row is proven only when the Unicode character name matches the romanization in letters.csv and at least one lexicon reading with status "agree" supports it, with the support count stored in the data. Status is never set by decision alone. Plain consonant letters with a, i, u, o can qualify. The e and ae rows, prenasalized letters, marks, and every Matthes spelling rule derived from data are flagged ("derived from data, not reviewed by a Lontara reader"). No document or UI text may say or imply that a Lontara reader reviewed the table.

Never show "flagged" content as proven. Never hide what is out of scope. State the limits in a visible place in the UI, not only in a document.

## Known limits that the product must carry

- In `resources/lontara-letters/letters.csv`, every row has `validated=no`. The e and acute-e vowel signs and the name "Tappu" are explicitly unconfirmed by a reader of Lontara.
- Lexicon accuracy has not been audited by a person. Agreement between models is not accuracy.
- Lexicon Latin spelling is Matthes's own (circumflex, tilde, acute, "oe" for u, and so on). It is not modern Bugis spelling. The mapping must be an explicit, tested table.
- Glosses (`gloss_en`, `gloss_id`) are machine translations of the Dutch headword. They are not definitions of the Bugis word. Say so in both languages.
- Third-party books and dictionaries are not app data.
- The app does not claim to read arbitrary manuscripts. It teaches reading with one verified-for-demo page.

## Scope (time is short)

Exactly two specs: the orthography engine, and the manuscript viewer. Everything else is cut. Do not add features outside these two specs without asking.

## Languages

The UI ships in English (default) and Indonesian. Language lives in the URL (`/en`, `/id`) and is remembered in the browser. A language switch is visible on every page. See `rules.md` for the i18n rules.

## Audience

Heritage learners and curious readers who cannot read Lontara yet. The demo must show the full loop end to end: look at the manuscript line, read candidates, see evidence and tier, hear the syllable audio, and write the word back in Lontara.
