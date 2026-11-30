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
3. WHEN every letter of a word has the same tier as the word, THE tier SHALL be shown once, on the card head. WHEN a letter has another tier (or a note, such as an unconfirmed romanization), THAT letter SHALL show its own icon. A test SHALL prove that no letter with a different tier loses its icon. (Revised by Requirement 10: every reading shows its icon, because the icon carries how its evidence was read.)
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
   - section labels and small headings: small, muted, in sentence case. No uppercase and no letter spacing, anywhere in the CSS (revision of 2026-11-30, see Requirement 10).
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

## Requirement 10: Line summary and readings per word (revision 2 of 2026-11-30)
The owner found two problems on the example line ᨕᨗᨕ ᨊᨕᨙ ᨄᨆᨘᨒᨊ ᨔᨘᨑᨛ ᨁᨒᨗᨁᨚᨕᨙ ("Ia naé pammulanna sureq galigoé", the opening line of the demo page): 37 readings for 5 words and no sign of what the words mean, and uppercase letter spacing. This requirement replaces Requirement 7.1 (labels) and the earlier revision "readings as dictionary entries".
1. WHEN the text has more than one word, THE page SHALL show a line summary above the word cards: one column per word with the Lontara, the top reading (the first candidate), and the one or two strongest distinct meanings of that reading in italics, in the selected language. A word without lexicon evidence SHALL show a dash and no guess. A word that is out of scope SHALL show a dash and its tier icon. The summary SHALL carry a small muted note: "Meanings per word from the Matthes 1874 lexicon, not a translation of the line." It SHALL be a card of its own, and its columns SHALL wrap on a narrow screen. It SHALL show one tier icon in its heading when all words have the same tier, and one per column otherwise.
2. WHEN the typed text equals a line of the demo page (its Lontara words, or its `edition_latin` words in Latin mode, compared as whole sequences, ignoring case), THE page SHALL show a box: "This line is in manuscript NBG 188, page 1, line N", the reading of the 2017 edition ("Edition 2017"), and a link to the line on the manuscript page. THE box SHALL NOT show a translation of the edition. A text that is only part of a line SHALL NOT match.
3. EACH word SHALL be one card with these parts, in this order:
   - the word in Lontara, then one compact small line under it: "ᨄ pa · ᨆᨘ mu · ᨒ la · ᨊ na" (letter by letter). It has no heading and no (i). A tier icon appears on a letter only when its tier differs from the word or its romanization is unconfirmed;
   - at most 3 readings. These are the readings with lexicon evidence, strongest first, at most 3. When there is none, the top reading only. Each reading is one line: bold reading, tier icon. The Matthes spelling is shown small and muted beside the reading as soon as the owner has approved the modern spelling table (see 8);
   - a button "N other spellings" (aria-expanded) that shows all remaining readings in one comma-separated line when opened. WHEN the list was cut by the cap, a line "Showing N of M" stays inside it, because a cut must never be silent;
   - under each reading, its own meanings on one line (a meaning belongs to the entries that support that reading, so it is never moved to another reading), separated by semicolons and in italics, with "see all (N)" when there are more than 5. A gloss in the other language keeps its label and an uncertain gloss keeps its mark;
   - under each reading, a small muted reference line (last line of the reading): "Matthes 1874: Doorn, p. 950 · Hoofdstuk, p. 977". The "see all" button also opens the complete list of references;
   - under each reading, one small line for letters that Lontara does not write ("doubled m, before syllable 2"; "final ng"). Nothing else about omitted letters is shown at the reading.
4. THE strength of the evidence, the sentence that the entered Lontara is one of several outcomes, how each entry was read, the Latin confidence and the weight SHALL move to the tooltip of the tier icon, in plain sentences. No information is lost.
5. THE paragraph that explains the order of the readings SHALL appear once, in the tooltip of the (i) on the single heading "Possible readings" above the word cards, not per word. The lines "This is not a likelihood." and "All N readings are shown." SHALL be removed from the cards. The sentence that the order is not a likelihood stays on the Disclaimer page.
6. NO rule in `app.css` SHALL use `text-transform` or `letter-spacing`, tooltips included. Small labels SHALL be muted and in sentence case, readings bold, meanings italic, details small and muted. A word SHALL be one card, with 1 px low-contrast separators and no card inside a card. A test SHALL read the CSS and fail on either property. Tooltips SHALL have a maximum width of 24 rem and stay inside the screen at 390 px.
7. `cap_tier` stays the only place that decides a marker tier. Every tier icon shows the tier as received. The summary and the box SHALL NOT raise or lower a tier. Lexicon evidence stays flagged.
8. (Approved by the owner after the table and the 218-word test were reviewed; conditions: the modern spelling is bold with a tooltip that says the table is not reviewed by a reader of Lontara and that q is not written by Matthes, the Matthes spelling is always visible beside it, a failed conversion shows the Matthes spelling alone with no message to the reader and a log line, and the Disclaimer states the test result with its numbers checked against docs/modern-spelling.md.) THE modern spelling table was a draft (`docs/modern-spelling.md`, 218-word test). IT SHALL NOT be used in the UI until the owner has seen the table and the test result and approved it. Until then the layout SHALL show the Matthes spelling as the reading. WHEN it is approved, the modern spelling SHALL be the bold reading with the Matthes spelling small and muted beside it, and the API or the page SHALL get it from the engine, not from a second table in the frontend.
9. ALL texts in EN and ID, no sideways scroll at 390 px, all tests green. Tests SHALL cover the line summary, the limit of 3 readings, the expander, the meanings line with "see all", the reference line, the matching of manuscript lines, and the CSS. Screenshots before and after of the example line, in both languages, at 1100 px and 390 px.
