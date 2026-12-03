# Sources of the Disclaimer page

Each statement of `/:lang/disclaimer` (keys `disclaimer.*` in `codes/frontend/app/i18n/en.json`) and the passage of its source. The passage is quoted exactly. The check `scripts/check-disclaimer-sources.ps1` fails when a passage is not found in its file. Numbers are also checked by the frontend test `app/lib/docs.test.ts`. The tested vision models are not named on the page on purpose.

| Key | Source | Passage |
|---|---|---|
| `disclaimer.app.purpose` | `resources/README.md` | The 184 manuscript pages of volume 1 |
| `disclaimer.app.purpose` | `resources/README.md` | 180 pages with text |
| `disclaimer.app.engine` | `.kiro/steering/product.md` | The model never decides a reading. Only code decides. |
| `disclaimer.data.image` | `resources/manuscript/vol1/page-001.json` | "rights": "public domain as stated by the holder at download" |
| `disclaimer.data.text` | `resources/manuscript/vol1/page-001.json` | "licence": "CC BY-NC 4.0 as stated by oxis.org" |
| `disclaimer.data.produced` | `resources/manuscript/vol1/page-001.json` | "produced_by": "scripts/manuscript/build_pages.py" |
| `disclaimer.data.method` | `resources/README.md` | cut into lines in proportion to the ink width of each line. Lontara is derived from that Latin by rule (one letter per syllable, final consonants and gemination not written, é = sign E, e = sign AE) |
| `disclaimer.data.boxes` | `resources/README.md` | Word boxes are shares of the line, not measured. Line boundaries can be off by a few syllables. |
| `disclaimer.data.models` | `resources/README.md` | They did not agree with each other (mean similarity 0.09 to 0.25), so no model reading is used. |
| `disclaimer.data.home_claim` | `docs/disclaimer-sources.md` | (an estimated 6000 folio pages) and may be considered as the most voluminous literary work in the world |
| `disclaimer.data.lexicon` | `resources/README.md` | 8,598 entries, 18,760 readings |
| `disclaimer.data.lexicon` | `resources/README.md` | two models read each entry independently; a third model settled disagreements by majority |
| `disclaimer.data.lexicon` | `resources/README.md` | Lontara: read in a separate pass by two models. |
| `disclaimer.data.letters` | `resources/README.md` | Built from the Unicode block U+1A00 to U+1A1F. |
| `disclaimer.data.letters` | `resources/README.md` | These are font shapes, not the shapes of the printed or handwritten originals. |
| `disclaimer.data.audio` | `resources/README.md` | Recorded by the project author |
| `disclaimer.data.prepared` | `README.md` | were prepared outside Kiro, with another coding assistant. |
| `disclaimer.unvalidated.audit` | `resources/README.md` | Agreement between models is not accuracy. Two models can be wrong in the same place. **No human audit has measured accuracy yet.** |
| `disclaimer.unvalidated.page` | `resources/README.md` | Not checked by a reader of Lontara. |
| `disclaimer.unvalidated.letters` | `resources/README.md` | `validated=no` for the e and acute-e vowel signs and for the name "Tappu"; they have not been checked by a reader of Lontara. |
| `disclaimer.unvalidated.va` | `.kiro/steering/product.md` | The letter VA stays flagged: its Unicode name is VA, while `letters.csv` and the lexicon read it as "w". Large data support does not change this, because support shows consistency of the model readings, not correctness. |
| `disclaimer.unvalidated.table` | `docs/engine-known-limits.md` | It shows consistency with the data, not accuracy on unseen words. |
| `disclaimer.unvalidated.table` | `.kiro/steering/product.md` | every Matthes spelling rule derived from data are flagged ("derived from data, not reviewed by a Lontara reader") |
| `disclaimer.unvalidated.glyphs` | `resources/README.md` | Whether the models read the glyph shapes or derived them from the visible Latin has not been proven. |
| `disclaimer.unvalidated.thresholds` | `docs/mapping-owner-notes.md` | The thresholds are approved as choices that can be changed: at least 3 occurrences for a rule, low support below 10, variable below 90 percent. |
| `disclaimer.unvalidated.thresholds` | `scripts/mapping/derive.py` | LOW_SUPPORT = 10 |
| `disclaimer.unvalidated.thresholds` | `scripts/mapping/derive.py` | MIN_TOTAL = 3 |
| `disclaimer.unvalidated.thresholds` | `scripts/mapping/derive.py` | VARIABLE_SHARE = 0.9 |
| `disclaimer.unvalidated.thresholds` | `codes/frontend/app/lib/limits.ts` | export const THRESHOLDS = { min: 3, low: 10, share: 90 } as const; |
| `disclaimer.claims.scope` | `.kiro/steering/product.md` | The app does not claim to read arbitrary manuscripts. |
| `disclaimer.claims.scope` | `.kiro/steering/product.md` | word segmentation of unspaced text, meaning of whole sentences |
| `disclaimer.claims.gloss` | `resources/README.md` | Glosses (`gloss_en`, `gloss_id`) are machine translations of the Dutch headword. They are not definitions of the Bugis word. `gloss_unsure` marks 237 uncertain ones. |
| `disclaimer.claims.evidence` | `.kiro/steering/product.md` | Lexicon evidence is always flagged. |
| `disclaimer.claims.final` | `.kiro/steering/product.md` | That spelling may not mark the glottal stop, so a candidate with a glottal stop is out of scope, not wrong. |
| `disclaimer.claims.order` | `docs/engine-known-limits.md` | rank 1 holds for 54.1 percent of the comparable readings above, and rank 1 to 3 for 81.5 percent |
| `disclaimer.claims.order` | `docs/engine-measurements.md` | With leave-one-out evidence: 68.5 percent. |
| `disclaimer.claims.order` | `docs/engine-known-limits.md` | The order is never shown as a probability. |
| `disclaimer.claims.missed` | `docs/engine-known-limits.md` | When the stored Lontara needs two or more non-best choices together, it is neither the result nor one alternative. |
| `disclaimer.claims.missed` | `docs/engine-known-limits.md` | It appears only if the lexicon supplies it as evidence |
| `disclaimer.claims.missed` | `docs/engine-known-limits.md` | a Lontara word that begins with one of them is out of scope |
| `disclaimer.claims.spelling` | `resources/README.md` | The Latin spelling is Matthes's own (diacritics such as the circumflex, tilde and acute), not modern Bugis spelling. |
| `disclaimer.claims.spelling` | `.kiro/specs/manuscript-viewer/requirements.md` | THE Edition Latin SHALL NOT be compared with the Matthes spelling or with the candidates |
| `disclaimer.claims.modern` | `docs/modern-spelling.md` | Of the 111 words that have evidence and a whole Lontara word, 54 match exactly (49%) and 68 match when q is ignored (61%). |
| `disclaimer.claims.modern` | `docs/modern-spelling.md` | The Lontara of the page was derived from the edition's Latin by rule (`transcription.method`). A match is therefore a consistency check of the table against the edition, not an independent proof. |
| `disclaimer.claims.modern` | `docs/modern-spelling.md` | Every rule is flagged: derived from data and convention, not reviewed by a Lontara reader. |
| `disclaimer.claims.verses` | `resources/manuscript/vol1/page-001.json` | "citation": "La Galigo menurut naskah NBG 188, jilid 1, ed. 2. Transcription draft and translation Muhammad Salim, editor Fachruddin Ambo Enre. Jakarta: Yayasan Pustaka Obor Indonesia, KITLV-Jakarta, 2017, pp. 62-65" |
| `disclaimer.claims.verses` | `resources/manuscript/vol1/page-001.json` | "licence": "CC BY-NC 4.0 as stated by oxis.org" |
| `disclaimer.claims.verses` | `resources/README.md` | Text and translation: the 2017 edition (see below), pp. 62 to 65; verse k of the translation pairs with verse k of the Bugis text. |
| `disclaimer.claims.verses_en` | `codes/backend/data/verses-en/nbg188-part1-p001.verses.en.json` | "method": "Machine translation into English of the Indonesian translation of the 2017 edition, made with a coding assistant on 2026-12-03. Not checked by a person." |
| `disclaimer.claims.verses_en` | `codes/backend/src/verses_en.rs` | A file is used only when that Indonesian equals the verses that the |
| `disclaimer.claims.lookup` | `docs/affix-rules.md` | Of the 218 words, 101 are found as a whole word, 40 only through a stem, and 77 are not found. |
| `disclaimer.claims.lookup` | `docs/affix-rules.md` | 50 words of the page have a q in the edition spelling (35 different words; |
| `disclaimer.claims.lookup` | `docs/affix-rules.md` | 31 of them find an entry (20 as a whole word, 11 through a stem). |
| `disclaimer.claims.lookup` | `docs/affix-rules.md` | A match is not a meaning of the word in the manuscript. |
| `disclaimer.claims.lookup` | `docs/affix-rules.md` | Every rule is a convention: no reader of Lontara reviewed it. |
| `disclaimer.markers.proven` | `.kiro/steering/product.md` | Proven: a fact the code checks itself. |
| `disclaimer.markers.flagged` | `.kiro/steering/product.md` | Flagged: supported by something that has not been audited, or depends on a mapping that is not validated. |
| `disclaimer.markers.out_of_scope` | `.kiro/steering/product.md` | Out of scope: the method cannot say. |
| `disclaimer.markers.cap` | `.kiro/specs/manuscript-viewer/requirements.md` | A Word with legibility `uncertain`, and each fragment of a Split word (whatever the Engine says about the joined word), SHALL have at most `flagged`. |
| `disclaimer.markers.box` | `.kiro/specs/manuscript-viewer/design.md` | The box is drawn with a dashed outline, and the legend has a key for it. |

## Check result

Line by line against the sources on 2026-11-30: every passage above is found in its file (see the script).

## Where the thresholds 3, 10 and 90 come from

The statement `disclaimer.unvalidated.thresholds` puts the numbers in through placeholders, so the number test of the frontend does not see them. Their history:

1. They were chosen in the mapping study (engine spec Task 2) as the constants `MIN_TOTAL = 3`, `LOW_SUPPORT = 10` and `VARIABLE_SHARE = 0.9` in `scripts/mapping/derive.py`, lines 31 to 33. `docs/mapping-study.md` (section "Thresholds", line 19) explains them.
2. The owner approved them as changeable choices. This is recorded in `docs/mapping-owner-notes.md`, line 10.
3. The translator page showed them in the old limits panel: constant `THRESHOLDS` in `codes/frontend/app/components/LimitsPanel.tsx`, line 4, added in commit `0f9801d` (2026-11-30). The sentence was the key `limits.thresholds`.
4. Task 5 of the manuscript viewer spec removed the panel (commit `b5b90e1`). The constant moved unchanged to `codes/frontend/app/lib/limits.ts`, line 2, and the sentence moved unchanged to the key `disclaimer.unvalidated.thresholds`.

If a threshold changes in `derive.py`, the constant in `limits.ts` must change with it. The check script above fails when the two no longer show the same values in the passages of this table.

## External source of the home page sentence

The home page (keys `home.claim` and `home.claim_source`) cites one source outside the repository. The check script above reads only local files, so this source is recorded here with its exact passage.

| Key | Source | Passage |
|---|---|---|
| `home.claim` | UNESCO Memory of the World, register entry "La Galigo", https://www.unesco.org/en/memory-world/la-galigo, read on 2026-11-30 | The size of the whole work is enormous (an estimated 6000 folio pages) and may be considered as the most voluminous literary work in the world. |

- The sentence of the app follows this passage: "may be considered", "most voluminous", "an estimated 6000 folio pages". It does not say "the longest", because the source does not.
- Year of the inscription: 2011, as stated by the owner. The text of the UNESCO page that was read does not show the year, so the app does not show it either.
