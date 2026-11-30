# Requirements: UI polish

Spec 3. Design review of the owner (2026-11-30) for the home page and the translator page, and one bug. It changes how things look, not what the engine decides. `cap_tier` (backend `marker.rs`) stays the only place that decides a marker tier, and the engine stays the only producer of readings and tiers.

Out of scope here, on purpose: syllable audio (no audio in the app yet) and the manuscript page. The owner sends separate reviews for those.

## Glossary

- **Home page**: `/:lang` (route `routes/home.tsx`).
- **Translator page**: `/:lang/translate`.
- **Tier icon**: the small mark of a tier (shape and color) without its name, as already used on the manuscript page (`WordMarker`).
- **Status dialog**: the dialog that shows the health result, opened from the footer.
- **Hairline**: a 1 px line in a color close to the background.
- **Romanization note**: a note that is part of a data value, such as "(to confirm)" in `roman_draft` of `letters.csv`.

## Requirement 1: Home page layout

1. THE header of the home page SHALL show no site name and no logo. THE language switch SHALL stay visible. THE header of every other page SHALL stay as it is.
2. THE home page SHALL show, centred on the screen: the project logo from `assets/logo`, one short sentence below it, and two buttons side by side.
3. THE sentence SHALL say that La Galigo may be the most voluminous literary work in the world, and that its script and language are worth learning. Its wording SHALL follow the source it cites (Requirement 2) and SHALL NOT claim more than the source.
4. THE two buttons SHALL be "Translate" / "Terjemahan" (to `/:lang/translate`) and "Learn from the manuscript" / "Belajar dari Naskah" (to `/:lang/manuscript`).
5. AT 390 px the logo, the sentence and the buttons SHALL fit the width without sideways scroll. THE buttons MAY wrap to two rows.
6. THE logo SHALL have a text alternative in the selected language.

## Requirement 2: Source of the claim on the home page

1. THE claim SHALL cite a source that states it. THE source, its exact passage, its URL and the date it was read SHALL be recorded in `docs/disclaimer-sources.md`.
2. EVERY number in the sentence (for example the number of folio pages) SHALL appear in that passage. THE frontend number test SHALL cover the home keys as it covers the Disclaimer keys.
3. THE Disclaimer page SHALL name the source of the sentence in its section "Where the data comes from".

## Requirement 3: Status dialog instead of the status card

1. THE status card SHALL be removed from the home page.
2. THE footer of every page SHALL have a small link "Status" / "Status" that opens the status dialog. THE dialog SHALL show the same facts as the old card (service, engine, build, schema, database, lexicon counts, manuscript page), with a skeleton while loading and a clear message when the backend does not answer.
3. THE dialog SHALL close with Escape and with a close button. ON close, THE focus SHALL return to the link. WHILE open, THE focus SHALL stay inside the dialog. THE dialog SHALL use no browser-native dialog or alert.
4. THE dialog SHALL fit the screen at 390 px.

## Requirement 4: Lines on the translator page

1. THE thick accent lines (green, orange and yellow `border-top` of 2 and 3 px on cards, notices, evidence cards and the form) SHALL be removed from the translator page and from every component it uses.
2. BOXES SHALL be separated by spacing and the card background, or by a hairline. A hairline SHALL be 1 px in a color close to the background.
3. THE meaning that a colored line carried (for example "order by lexicon evidence" in green, "fixed rule" in yellow) SHALL stay visible in another form: the tier icon, a small colored dot next to the text, or the text itself. No information SHALL be lost.
4. No box SHALL get a left border.

## Requirement 5: Tier as an icon, once per card

1. ON the translator page, THE tier SHALL be shown with the tier icon instead of a badge with its name.
2. THE icon SHALL show the tier name and its explanation on hover, on keyboard focus, and on a tap on a touch screen. THE icon SHALL have an accessible name with the tier name and its explanation in the selected language.
3. WHEN every item inside a card has the same tier as the card, THE tier SHALL be shown once, on the card head. WHEN an item has another tier, THAT item SHALL show its own icon. A test SHALL prove that no item with a different tier loses its icon.
4. THE tier shown SHALL be the tier received from the API. THE frontend SHALL NOT compute or raise a tier.
5. THE manuscript page SHALL keep its current markers (out of scope for this spec), and THE same icon component SHALL be used on both pages.

## Requirement 6: Fewer (i) icons

1. ON the translator page, a section SHALL have at most one (i). Explanations of the small headings inside a section SHALL be merged into the (i) of the section heading, or removed when the same text is on the Disclaimer page.
2. No explanation text SHALL be lost: every text of a removed (i) SHALL be in the merged (i) or on the Disclaimer page. A test SHALL list the removed keys and check where each one went.
3. THE number of (i) icons on the result of one decoded word SHALL be counted before and after and reported.

## Requirement 7: Type hierarchy

1. THE translator page SHALL use these text kinds, each with one style used everywhere:
   - Lontara: large, the focus of a card;
   - Latin reading: bold;
   - gloss: italic;
   - details (Dutch headword, printed page, evidence strength, how it was read): small and muted;
   - section labels: small, muted, small caps or letter spaced.
2. THE styles SHALL be defined once in CSS as named classes and reused. No component SHALL set its own font size for these kinds.
3. TEXT contrast SHALL meet WCAG 2.2 AA (4.5:1 for normal text, 3:1 for large text) against its background, also for muted text. Lines MAY have low contrast, text SHALL NOT. A test SHALL compute the contrast of every text color token against every background token it is used on.
4. Screenshots before and after SHALL be taken of the same pages in both languages, at 1100 px and 390 px, and shown to the owner.

## Requirement 8: No internal note in the UI

1. THE translator page SHALL NOT show a romanization note such as "(to confirm)". The letter-by-letter strip SHALL show the romanization without the note.
2. THE fact that the note carries (the romanization of the vowel signs e and ae is not confirmed by a reader of Lontara) SHALL stay visible: by the tier of the syllable (already flagged) and by one short text in the selected language in the explanation of the tier icon.
3. THE file `resources/lontara-letters/letters.csv` SHALL NOT be changed. THE engine SHALL keep `roman_draft` as stored (the CSV equality test stays), and SHALL give the romanization without the note and a flag that the note was there, as separate fields.
4. A test SHALL check that no text the API gives for display in the UI contains a parenthesised English note, for all 145 letter rows, and a frontend test SHALL check that the letter strip renders no "(" from data.
5. WHEN two signs have the same romanization after the note is removed (for example `ke` for both KA + E and KA + AE), THE strip SHALL still let the reader tell them apart (the Lontara glyph is shown above, and the sign name is in the explanation).

## Requirement 9: Rules that stay

1. EVERY new text SHALL be in `en.json` and `id.json` with the same keys. THE parity test SHALL pass.
2. No page SHALL scroll sideways at 390 px. THE real-browser checks (`shoot.ps1`, `viewer-check.ps1`, `check-menus.ps1`, `privacy-check.ps1`) SHALL pass, locally and on production.
3. ALL existing tests SHALL stay green. Tests that check removed elements SHALL be changed only to check the new form of the same information, and each such change SHALL be named in the report.
4. No em dash. No literal UI text in components (lint rule). No browser-native dialog.
5. THE deploy SHALL be proven as before: a new string in the served bundle, the real pages checked on production.
