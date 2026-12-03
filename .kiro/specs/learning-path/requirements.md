# Requirements: Learning path

## Introduction

The app was called a "translator", and that name makes people expect the meaning of a sentence, as Google Translate gives. A Dutch dictionary of 1874 cannot give that. The real purpose is to learn to read the Lontara script through the original La Galigo page. This spec turns the app into a learning path with three steps (letters and sounds, reading rules, reading the manuscript) and a free tool (the Lontara reader). It also adds the meaning of lines from the edition of 2017, and a rule-based finder of prefixes, suffixes and clitics.

This spec replaces the unfinished revision of the translator view. The finished work stays: the line summary, the limit of 3 readings, the meaning and reference lines, the CSS without uppercase, and the modern spelling table.

## Glossary

- **Reader**: the page that was called "Translator". New name: "Words and sentences" (EN), "Kata dan kalimat" (ID). Route `/:lang/read`.
- **Reading**: one way to write a Lontara word in Latin. Lontara has many readings for one word, because it does not write final or doubled consonants.
- **Stem**: the word without its affixes. **Affix**: a prefix, a suffix or a clitic. **Carrier letter**: the letter A (ᨕ) that holds a vowel when no consonant is written before it.
- **Verse**: one verse (bait) of the edition: the Bugis text and its Indonesian translation, as in `resources/manuscript/page-001.verses.json`.
- **Edition**: La Galigo menurut naskah NBG 188, jilid 1, ed. 2, 2017 (CC BY-NC 4.0 as stated by oxis.org).
- **Honesty tiers**: proven, flagged, out of scope. `cap_tier` in `marker.rs` stays the only place that decides a marker tier.

## Requirement 1: Name and honesty of the Reader

1. THE page called "Translator" SHALL be renamed "Words and sentences" (EN) and "Kata dan kalimat" (ID) (first "Lontara reader" and "Pembaca Lontara", renamed again by the owner on 2026-12-02) everywhere a person reads it: navigation, breadcrumb, page title, home page, buttons, footer, feedback context and the README. The route SHALL be `/:lang/read`.
2. THE old route `/:lang/translate` SHALL redirect (permanent) to `/:lang/read` and keep the query (`mode`, `text`). Shared links SHALL keep working. A test SHALL cover the redirect with a query.
3. THE words "translator", "penerjemah" and "terjemahan" SHALL NOT name the tool anywhere in the UI. "Terjemahan" and "translation" remain correct where they name the Indonesian translation of the edition.
4. THE Reader SHALL say in a visible place (not only in a document), in both languages, what it does: it shows how a Lontara text can be read, with the evidence for each reading. It does not give the meaning of a sentence. The dictionary meaning of a word appears only when lexicon evidence supports a reading.
5. THE main result of the Reader SHALL be the way to read: the reading, the modern spelling in bold and the Matthes spelling small and muted beside it. Meanings and references stay under a reading, only when evidence exists.
6. THE feedback kinds, the manuscript menu link "All readings in the translator" and every internal link SHALL point to the new route and use the new name.

## Requirement 2: Home page as a learning path

1. THE home page SHALL show the logo (with the name) in the centre, then the UNESCO sentence as now, then three steps as cards or buttons in this order:
   1. "Letters and sounds" ("Huruf dan suara")
   2. "Reading rules" ("Aturan membaca")
   3. "Read the La Galigo manuscript" ("Baca naskah La Galigo")
2. EACH step SHALL show its number, a short title and one short line. The three SHALL be visibly a sequence (numbers, and the same order on every width). At 390 px they SHALL stack.
3. A small link "Words and sentences" ("Kata dan kalimat") SHALL be below the steps as a free tool, not as a fourth step.
4. THE status SHALL stay in the dialog opened from the footer. The home page SHALL NOT show a status card.
5. WHILE the page "Letters and sounds" is not built, step 1 SHALL be shown but not linked, with the label "Coming soon" ("Segera hadir"). It SHALL NOT link to a page that does not exist.
6. NO uppercase and no letter spacing. All texts in EN and ID.

## Requirement 3: Letters and sounds (page `/:lang/letters`)

THIS requirement is specified now and built only after the owner has reviewed the audio.

1. THE page SHALL show a table of the 23 letters by the 6 vowels (a, i, u, e, o, ae): 138 syllables, from `resources/lontara-letters/letters.csv` (145 rows: 138 syllables, 5 vowel signs, 2 marks).
2. EVERY cell SHALL show the Lontara syllable and its romanization, and SHALL be a button. A click or tap SHALL play the clip `audio/<key>.wav` of that syllable (138 clips, `audio_manifest.csv`). A syllable without a clip SHALL be shown as without sound, never silent without a reason.
3. THE tier of every cell SHALL be the tier that the engine gives for that syllable, shown as an icon. The vowel signs e and ae (letters.csv rows with "to confirm"), and the name "Tappu", SHALL carry the flagged icon, because `validated` is `no` for every row of letters.csv. The unconfirmed romanization SHALL NOT appear as text "(to confirm)", but in the explanation of the icon, as now.
4. THE page SHALL say where the sound comes from, from `audio_manifest.csv`: recorded by one speaker (`speaker_code` A, `audio_source` human), and that the speaker listened to all 138 clips. It SHALL say that no second reader has confirmed the pronunciation.
5. THE audio SHALL be served by the backend from a fixed list of keys that is read from `audio_manifest.csv` at start. A key outside the list SHALL answer 404. The request SHALL never build a file path from user input. A test SHALL cover keys with `..`, slashes and unknown keys.
6. NO audio SHALL start by itself. A new clip SHALL stop the one that plays. The control SHALL work with a keyboard (Enter and Space) and have an accessible name with the syllable and its romanization. The table SHALL not scroll sideways at 390 px (the table may scroll inside its own box, with the first column fixed, or switch to a grid of cards).

## Requirement 4: Reading rules (page `/:lang/rules`)

1. THE page SHALL be short and teach three core rules of Lontara, each with one explanation of at most three sentences and examples:
   1. final consonants are not written;
   2. doubled consonants are not written;
   3. prenasalized letters (ngka, mpa, nra, nca) are single letters.
2. EVERY example SHALL be a clickable word that opens the Words and sentences page with that word (`/:lang/read?mode=lontara&text=...`).
3. THE examples SHALL be words of the demo page `page-001.json`, so that the list of readings is understood as a lesson and not as a failure. Example: the word pammulanna of the first line, whose Lontara has 16 readings, SHALL be used to show that one Lontara word has many readings and that the evidence of the lexicon and the line of the manuscript help to choose.
4. A test SHALL check for every example: its Lontara is a word of `page-001.json`; the fact that the rule claims is true in the engine output (for example that some reading of the word has an omitted final or doubled consonant of the kind named). A test SHALL fail when an example no longer shows its rule.
5. FOR rule 3, THE page SHALL be honest about the limit: a word that begins with a prenasalized letter has no reading in the Reader yet (out of scope). THE page SHALL show one such word from the demo page as an example of what "out of scope" looks like, and one word with a prenasalized letter inside the word that the Reader does read.
6. EVERY statement about pronunciation or spelling that the data cannot prove SHALL carry the flagged icon. The page SHALL NOT claim that a reader of Lontara reviewed it.

## Requirement 5: Prefix, suffix and clitic finder

A rule-based finder in the engine. Draft, flagged. It does not decide a reading and it does not read a model.

1. THE engine SHALL contain a table of affixes (data file, like `modern_map.csv`), each rule with: id, kind (prefix, suffix, clitic), the Lontara form, the Latin form (Matthes spelling), the meaning in EN and ID, the source (`convention`), and status `flagged`. THE initial rules:
   - prefixes: ma-, me-, maq-/mak-, pa-, ri-, ta-, si-, ka-, na- (he, she), u- (I), mu- (you);
   - suffixes: -i, -eng, -ang;
   - clitics: -ka and -kaq (I), -ko (you), -i (he, she, it), -ki (you, polite), -ni, -na (his, her, "-nya"), -mu, -ku, -ta, -é (the definite marker).
   The meaning of -ni, and every other meaning that the materials do not state, SHALL be shown as "meaning not stated" until the owner gives it. No meaning SHALL be invented.
2. A SPLIT SHALL have at most one prefix and at most two suffixes or clitics.
3. IN Lontara a prefix that meets a stem that begins with a vowel takes that vowel: ma + anre is written ᨆᨋᨙ. THEREFORE, after a prefix is removed, THE finder SHALL try the rest as written and also with the carrier letter ᨕ put in front of it.
4. THE finder SHALL work on the Lontara syllables (the engine already parses them) and SHALL NOT strip a piece that is not a whole syllable or a rule form.
5. THE order of what is shown SHALL be: the readings of the whole word with evidence first; then the splits, with the fewest pieces first, then by the strength of the evidence of the stem. The Reader SHALL show at most 3 splits, with the others behind a button.
6. A split SHALL be offered only when its stem has lexicon evidence. A stem of one syllable SHALL be accepted only when its evidence has weight 3 or more (two models agreed, or a third model decided), because short stems match by chance. This threshold is a fixed number in the table file with the reason beside it.
7. SPLITS SHALL be offered only for a word whose whole-word readings have no evidence. A word that has whole-word evidence SHALL show only that. (Decision of this spec, to be confirmed by the owner in the report.)
8. THE display SHALL be: "found through the stem: lo (to want) + -ka (I)" ("ditemukan lewat kata dasar: lo (mau) + -ka (saya)"), with the stem in the modern spelling and the Matthes spelling small beside it, the meaning of the stem from the evidence, and the affix meaning from the table. EVERY split SHALL carry the flagged icon, and the explanation SHALL say that the splitting is by rule and was not reviewed by a reader of Lontara. The tier of a split SHALL never be higher than the tier of its stem reading. IN the line summary, a word without whole-word evidence that has a split SHALL show the meaning of the stem marked "via stem", never as if it were the meaning of the whole word.
9. THE engine SHALL stay pure. It SHALL propose the stems and take the evidence of a stem as data, like `decode_text` does. The backend SHALL read the evidence of all stems of a word in one query and SHALL limit the number of stems per word (the limit is a constant, with a test).
10. THE test words SHALL be: ᨆᨙᨒᨚᨀ (meloka) SHALL find the stem ᨒᨚ (ló, "to want") with the evidence entry Willen, p. 1110, and the clitic -ka; ᨆᨋᨙ (manre) SHALL find the stem ᨕᨋᨙ (ânre, "food") with the evidence entry Spijs, p. 1061, through the carrier letter, and the prefix ma-.
11. THE finder SHALL be measured on the 218 words of the demo page, in a test that prints the numbers and never hides a miss (like `modern_edition.rs`):
    - how many words without whole-word evidence now find a stem;
    - of those stems, how many are contained in `edition_latin` (the stem is converted with the modern spelling table, compared in lower case, with q ignored);
    - the wrong findings, listed, with the cause (a rule is wrong, the stem matched by chance, the stem is in the lexicon but is another word).
    THE rules SHALL NOT be changed only to raise a number. Every change of a rule SHALL be explained in `docs/affix-rules.md`.
12. THE rules, their sources, the test results and the limits SHALL be written in `docs/affix-rules.md` in the format of `docs/modern-spelling.md`. THE result SHALL be sent to the owner before the finder is shown in the UI (the same gate as the modern spelling).
13. THE Disclaimer SHALL state the finder, its status and the measured numbers, and the numbers SHALL be checked against `docs/affix-rules.md` by the number check.

## Requirement 6: Meaning of lines from the edition (manuscript page)

The owner supplies `resources/manuscript/page-001.verses.json`: 43 verses in Bugis and in Indonesian translation (edition 2017), each verse with the manuscript lines that it falls on, and the title.

1. THE file SHALL be validated by the same validator as the Page file, in `validate-manuscript.ps1` and at the start of the backend (a problem is reported, as for the Page file). THE rules: `format_version` is 1; `page_id` equals the Page file; verses are numbered 1 to N without a gap; every verse has a non-empty `bugis` and `id` and at least one line; every line number exists in the Page file; the title line exists; `text_source` is present and equals the one of the Page file in citation and licence. A broken file SHALL turn the verses off and say so (the page still works), and SHALL never be shown half.
2. THE backend SHALL serve the verses read-only (`GET /api/manuscript/pages/{id}/verses`), with the translation as stored. It SHALL NOT translate or change the text.
3. WHEN a line is selected on the manuscript page, THE menu SHALL show the verses of that line: the Bugis text of the edition, and under it the Indonesian translation in italics. The title SHALL be shown for line 1.
4. IN the English UI the translation SHALL stay Indonesian, with the label "Indonesian translation (2017 edition)". It SHALL NOT be translated by a machine or by hand. In the Indonesian UI the label is "Terjemahan Indonesia (edisi 2017)". (Amended 2026-12-03 at the request of the owner: a page MAY have an English file, `codes/backend/data/verses-en/<page_id>.verses.en.json`, made before with a coding assistant from the Indonesian, never at run time. Each verse stores the Indonesian it was made from, and the backend uses a file only when that Indonesian equals the served verses. In the English UI the English is shown flagged, labelled as a machine translation of the Indonesian, with the Indonesian under each verse of the verse box; a page without the file keeps the Indonesian with its label. The Disclaimer states the method and that no person has checked it.)
5. A verse that falls on two lines SHALL appear on both lines, with a small note ("continues on line N", "begins on line N") so that the reader sees that it is one verse.
6. THE translation is per verse, not per word. THE page SHALL say so (in the (i) of the label), and SHALL say that the edition text is not compared with the Matthes spelling or with the readings of the Reader (`requirements` of the manuscript viewer stay).
7. THE Disclaimer SHALL carry the citation and the licence of the edition (CC BY-NC 4.0 as stated by oxis.org; the licence of the code stays MIT and covers code only), in both languages, with the statement of the sources checked by `scripts/check-disclaimer-sources.ps1`.
8. THE files of the owner (`resources/manuscript/page-001.verses.json`, `scripts/manuscript/edition_verses.py`, `resources/README.md`) SHALL be committed by themselves, in one commit, with explicit `git add`, before any code that uses them.

## Requirement 7: Edition translation in the Reader

1. WHEN the text in the Reader equals a line of the demo page (Lontara words, or `edition_latin` in Latin mode, as now), THE line match box SHALL also show the edition translation of that line, with the same component as the manuscript page (the verses of the line, the Bugis of the edition and the Indonesian translation in italics, the label and the note for a verse on two lines), and the link to the line on the manuscript page.
2. THE box SHALL NOT claim that the typed words are translated word by word. It SHALL say that the translation is of the verse of the edition.
3. A text that is only part of a line SHALL NOT match, as now.

## Requirement 9: Meaning of a typed Latin word (added 2026-12-01)

A Latin input is given a meaning, not only a Lontara.

1. THE Reader SHALL look up every typed Latin word in the lexicon in four steps, and the first step that finds something wins: the dictionary spelling as it stands; the normalized form of the engine; the modern spelling of the dictionary reading (the approved table), q ignored; the same with marks removed and e and é taken as the same. THE level that matched SHALL be said in the result, in both languages.
2. A typed Matthes spelling such as `lêñroñg`, `bôene`, `wårroeñg` and `gâm̃på` SHALL find its entry (mandatory test).
3. WHEN the whole word has no entry, THE finder of Requirement 5 SHALL cut the word in its Latin form (at most one prefix and two suffixes or clitics; after a prefix that ends in a, also the stem with that vowel put back). "manre" SHALL find ânre (Spijs, p. 1061) through ma- + anre, and "meloka manre" SHALL find ló (Willen, p. 1110) and ânre (mandatory tests).
4. THE display SHALL be the same as for a Lontara input: the meaning of the stem, the affixes with the label "convention", everything flagged, references small and muted below. A word without an entry SHALL say so.
5. q SHALL be ignored when matching, because Matthes does not mark it. THE number of words that match only because of that SHALL be reported.
6. THE examples of the Latin direction SHALL be words as people type them today, each with a meaning in the lexicon. The Matthes spelling SHALL show small and muted in the result, not in an example.
7. THE rules, the results of the 218 words and the limits SHALL be in `docs/affix-rules.md`, and the Disclaimer SHALL state them with numbers that the number check compares with that document.
## Requirement 8: Rules that stay

1. ALL texts in EN and ID with the same keys. No literal UI text in components. THE parity test SHALL pass.
2. NO page SHALL scroll sideways at 390 px. THE real-browser checks SHALL pass locally and on production.
3. ALL existing tests SHALL stay green. A test that checks a removed or renamed element SHALL change only to check the new form of the same information, and each such change SHALL be named in the report.
4. NO uppercase and no letter spacing in the CSS (the CSS test stays). NO em dash. NO browser dialog. Loading uses skeletons.
5. `cap_tier` stays the only decider of a marker tier. Nothing in this spec raises a tier. Lexicon evidence, the modern spelling, the splits and the audio are flagged or carry their own stated status.
6. THE steering file `product.md` SHALL be updated for the new scope (the name, the learning path, the two new pages, the finder, the verses) and the README SHALL use the new name and say what the Reader does not do. The Devpost and video texts are not part of this spec.
7. THE order of work SHALL be: Requirement 6, then Requirements 1, 7 and 5, then Requirements 2 and 4, and Requirement 3 only after the owner has reviewed the audio.
