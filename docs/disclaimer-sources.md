# Sources of the Disclaimer page

Each statement of `/:lang/disclaimer` (keys `disclaimer.*` in `codes/frontend/app/i18n/en.json`) and the passage of its source. The passage is quoted exactly. The check `scripts/check-disclaimer-sources.ps1` fails when a passage is not found in its file. Numbers are also checked by the frontend test `app/lib/docs.test.ts`. The tested vision models are not named on the page on purpose.

| Key | Source | Passage |
|---|---|---|
| `disclaimer.app.purpose` | `.kiro/steering/product.md` | A web app for learning to read Lontara (the Bugis script) using one real page of the Leiden manuscript NBG-Boeg 188. |
| `disclaimer.app.engine` | `.kiro/steering/product.md` | The model never decides a reading. Only code decides. |
| `disclaimer.data.image` | `resources/manuscript/page-001.json` | "rights": "public domain as stated by the holder at download" |
| `disclaimer.data.text` | `resources/manuscript/page-001.json` | "licence": "CC BY-NC 4.0 as stated by oxis.org" |
| `disclaimer.data.produced` | `resources/manuscript/page-001.json` | "produced_by": "scripts/manuscript/edition_page.py and build_page_json.py" |
| `disclaimer.data.method` | `resources/README.md` | cut into lines in proportion to the ink width of each line. Lontara is derived from that Latin by rule (one letter per syllable, final consonants and gemination not written, é = sign E, e = sign AE) |
| `disclaimer.data.boxes` | `resources/README.md` | Word boxes are shares of the line, not measured. Line boundaries can be off by a few syllables. |
| `disclaimer.data.models` | `resources/README.md` | They did not agree with each other (mean similarity 0.09 to 0.25), so no model reading is used. |
| `disclaimer.data.lexicon` | `resources/README.md` | 8,598 entries, 18,760 readings |
| `disclaimer.data.lexicon` | `resources/README.md` | two models read each entry independently; a third model settled disagreements by majority |
| `disclaimer.data.lexicon` | `resources/README.md` | Lontara: read in a separate pass by two models. |
| `disclaimer.data.letters` | `resources/README.md` | Built from the Unicode block U+1A00 to U+1A1F. |
| `disclaimer.data.letters` | `resources/README.md` | These are font shapes, not the shapes of the printed or handwritten originals. |
| `disclaimer.data.audio` | `resources/README.md` | Recorded by the project author |
| `disclaimer.data.prepared` | `README.md` | were prepared before the app was built, outside Kiro, with another coding assistant. |
| `disclaimer.unvalidated.audit` | `resources/README.md` | Agreement between models is not accuracy. Two models can be wrong in the same place. **No human audit has measured accuracy yet.** |
| `disclaimer.unvalidated.page` | `resources/README.md` | Not checked by a reader of Lontara. |
| `disclaimer.unvalidated.letters` | `resources/README.md` | `validated=no` for the e and acute-e vowel signs and for the name "Tappu"; they have not been checked by a reader of Lontara. |
| `disclaimer.unvalidated.va` | `.kiro/steering/product.md` | The letter VA stays flagged: its Unicode name is VA, while `letters.csv` and the lexicon read it as "w". Large data support does not change this, because support shows consistency of the model readings, not correctness. |
| `disclaimer.unvalidated.table` | `docs/engine-known-limits.md` | It shows consistency with the data, not accuracy on unseen words. |
| `disclaimer.unvalidated.table` | `.kiro/steering/product.md` | every Matthes spelling rule derived from data are flagged ("derived from data, not reviewed by a Lontara reader") |
| `disclaimer.unvalidated.glyphs` | `resources/README.md` | Whether the models read the glyph shapes or derived them from the visible Latin has not been proven. |
| `disclaimer.unvalidated.thresholds` | `docs/mapping-study.md` | (the values 3, 10 and 90 are the constants of `codes/frontend/app/lib/limits.ts`, approved by the owner as changeable choices, see the engine spec Task 2) |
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
| `disclaimer.markers.proven` | `.kiro/steering/product.md` | Proven: a fact the code checks itself. |
| `disclaimer.markers.flagged` | `.kiro/steering/product.md` | Flagged: supported by something that has not been audited, or depends on a mapping that is not validated. |
| `disclaimer.markers.out_of_scope` | `.kiro/steering/product.md` | Out of scope: the method cannot say. |
| `disclaimer.markers.cap` | `.kiro/specs/manuscript-viewer/requirements.md` | A Word with legibility `uncertain`, and each fragment of a Split word (whatever the Engine says about the joined word), SHALL have at most `flagged`. |
| `disclaimer.markers.box` | `.kiro/specs/manuscript-viewer/design.md` | The box is drawn with a dashed outline, and the legend has a key for it. |

## Check result

Line by line against the sources on 2026-11-30: every passage above is found in its file (see the script). One statement has no document passage: the thresholds 3, 10 and 90 are constants in the code, carried over unchanged from the translator page of the engine spec.
