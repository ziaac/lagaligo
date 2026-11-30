# Design: UI polish

## 1. Findings before the design (read on 2026-11-30)

- The header shows the site name "La Galigo Reborn" as text on every page (`routes/lang-layout.tsx`). There is no logo in the header today.
- The home page has a title, one button to the translator, and `HealthPanel` (the status card).
- The logo files are `assets/logo/la-galigo-logo.svg` (with the name) and `la-galigo-mark.svg` (the mark only), each with a PNG export. The frontend image copies only `codes/frontend/`, so the logo is not served today.
- The translator page and its components have 15 (i) icons in the source (`CandidateRow` 2, `DecodeResultView` 3, `EncodeResultView` 2, `EvidenceCard` 1, `GlossView` 2, `OmittedList` 1, `TierBadge` 1, `TranslatorForm` 1, `HealthPanel` 1, plus `FeedbackForm` 3 which is not on this page). A decoded word with evidence shows a tier badge on the card head, on every syllable cell, on every candidate and on every evidence card.
- Thick lines: `border-top` of 2 or 3 px on `.panel`, `.translator-form`, `.result-card`, `.candidate`, `.evidence-card`, `.notice` (with green, yellow or red per kind) and on later pages. The `.tier` badge has a 1 px border in the tier color.
- The bug "le (to confirm)": `letters.csv` has `roman_draft` values such as `ke (to confirm)` for the 48 rows with the vowel signs e and ae. `scripts/mapping/gen_letters.py` copies them into `codes/engine/src/letters_data.rs`, `decode` puts `roman_draft` into each syllable, the API returns it as `roman_draft`, and `DecodeResultView` prints it as it is. The text is a note of the data in English, so it leaks into the Indonesian page as well. It is not a translation key, so the parity test cannot see it.
- The claim on the home page. UNESCO's Memory of the World page for La Galigo (https://www.unesco.org/en/memory-world/la-galigo) states that the whole work is an estimated 6000 folio pages and may be considered the most voluminous literary work in the world (paraphrased; the exact passage is copied into `docs/disclaimer-sources.md` in Task 1). The words "the longest" are not used, because the source says "most voluminous" and "may be considered".

## 2. Home page

```
 header:                                   [English] [Bahasa Indonesia]
                       (logo, la-galigo-logo.svg)
   UNESCO's Memory of the World describes La Galigo, about 6,000 folio pages,
   as possibly the most voluminous literary work in the world.
   Its script and language are worth learning.
           [ Translate ]   [ Learn from the manuscript ]
 footer:  Disclaimer and limits   Privacy   Reader feedback   Status
```

- The layout prop `bareHeader` of `lang-layout` (set by the home route through a route `handle`) hides the site name. The language switch stays.
- The logo is copied to `codes/frontend/public/logo/la-galigo-logo.svg`. A test compares its SHA-256 with `assets/logo/la-galigo-logo.svg` (mounted read only into the test container), so the served copy cannot drift.
- Text (keys `home.claim`, `home.claim_source`, `home.learn`): the sentence names its source in a small muted line under it ("Source: UNESCO Memory of the World"). Indonesian: "Register Memory of the World UNESCO menyebut La Galigo, sekitar 6.000 halaman folio, mungkin karya sastra paling besar di dunia. Aksara dan bahasanya layak dipelajari." The number 6000 is checked by the number test against `docs/disclaimer-sources.md`.
- The old keys `home.title` and `home.cta` are removed if unused, the parity test still passes.

## 3. Status dialog

- `HealthPanel` stays as the one component that shows the health facts. It moves into a new `StatusDialog`, built like `ReadingMenu`: `role="dialog"`, `aria-modal`, focus trap, Escape and a close button, focus back to the opener. It fetches `/api/health` only when opened.
- `SiteFooter` gets a fourth item, a button "Status" (a button, because it opens a dialog and goes nowhere). The footer test changes from three links to three links and one button.

## 4. Lines and surfaces

New tokens in `app.css`:

| Token | Use | Value (to be measured) |
|---|---|---|
| `--hairline` | 1 px separator | `#2a2335` (close to `--bg #14111a` and `--panel #1f1a29`) |
| `--surface-1`, `--surface-2` | card and inner card background | the existing `--panel` and `--panel-2` |

- Every `border-top: 2px|3px solid ...` of the translator page and its components becomes either nothing (spacing and background) or `1px solid var(--hairline)`.
- The color meaning of a notice moves into a small leading dot (`.notice::before`, 0.5 rem, in the old color) plus the text. The dot is decoration: the text already says it (for example "Order: fixed rule").
- The other pages (Disclaimer, Privacy, Feedback, viewer) keep their lines in this spec, except where they use a shared component that changes (`.notice`). A later review can align them.

## 5. Tier icon, once per card

- `TierIcon` is the one component: the icon of `WordMarker` plus a button wrapper so that it can take focus and a tap, and a tooltip with the tier name and its explanation (`tier.*.tip`). Its `aria-label` is "Flagged: <explanation>". On the manuscript page `WordMarker` stays inside `WordButton` (the word is the button there). Both share the CSS of the shape.
- Tap on a touch screen: the icon is a `button`. A tap toggles the tooltip (state in the component), a tap elsewhere or Escape closes it. Hover and focus show it with CSS as `InfoTip` does today. On a narrow screen the tooltip is the bottom sheet that `InfoTip` already uses.
- Once per card: a pure function `inheritedTier(cardTier, itemTier)` returns `undefined` when the item has the card's tier, and the item's tier otherwise. Items render `TierIcon` only when the function returns a tier. Cards: decode result (items: syllable cells, candidates), candidate (items: evidence cards), encode result (items: syllable rows). Test: for every combination of card tier and item tier, an item with another tier keeps its icon, and the card always has one.
- `TierBadge` (icon plus name) stays for the places where the name must be read without a hover: the legend of the manuscript page and the reading menu. On the translator page it is replaced by `TierIcon`.

## 6. Fewer (i)

Plan per component (each removed text goes to the section (i) or is already on the Disclaimer page; the table goes into the report with the final key names):

| Component | Today | After |
|---|---|---|
| `DecodeResultView` | (i) on "Letter by letter", "Possible readings", "Skipped" | one (i) on the card head that explains the three parts; "Skipped" text moves into it |
| `CandidateRow` | (i) on the strength chip and on "Not written in Lontara" | none; strength is explained in the card (i), "not written" in the (i) of `OmittedList` merged into the card (i) |
| `EvidenceCard` | (i) on "How it was read" | none; text merged into the card (i) |
| `GlossView` | 2 | 1 (the machine translation note) |
| `EncodeResultView` | 2 | 1 on the card head |
| `TranslatorForm` | 1 on the text field | stays |
| `TierBadge` | 1 | replaced by `TierIcon` on this page |

A test renders one decoded word with evidence (fixture from the API tests) and counts the (i) icons before (recorded once from the current code) and after.

## 7. Type classes

| Class | Kind | Style |
|---|---|---|
| `.t-lontara` | Lontara | Noto Sans Buginese, 2 rem on a card head, 1.6 rem in a cell |
| `.t-latin` | Latin reading | 600 weight, monospace kept for candidate readings so diacritics align |
| `.t-gloss` | gloss | italic |
| `.t-detail` | headword, page, strength, how read | 0.85 rem, `--muted` |
| `.t-label` | section label | 0.8 rem, `--muted`, sentence case (revised 2026-11-30: no uppercase, no letter spacing) |

Components switch to these classes. The old classes (`.lontara-large`, `.candidate-latin`, `.latin-chip`, `.field-label`, `.block-title`) are kept only where another page still uses them, and their rules point to the same values, so there is one source per kind.

Contrast test: a small function computes the WCAG relative luminance contrast for each pair (text token, background token) from `app.css` (parsed in the test, so a token change is checked). Required: `--ink` and `--muted` on `--bg`, `--panel`, `--panel-2`, and the tier colors used as text, at least 4.5. Today `--muted #a99fb8` on `--panel-2 #271f35` is the lowest pair and is measured first. A line token is not checked.

## 8. The romanization note

- Engine (`letters.rs`): add `roman` (the text of `roman_draft` before " (") and `roman_unconfirmed: bool` (the note "(to confirm)" was there). `roman_draft` stays as stored, so the CSV equality test is unchanged. A test over all 145 rows: `roman` has no "(" and no space, and `roman_unconfirmed` is true exactly for the 48 rows whose `roman_draft` ends with "(to confirm)".
- Decode result and API: each syllable gets `roman` and `roman_unconfirmed` next to `roman_draft` (kept for the API, not shown). A backend API test checks that no syllable `roman` contains "(".
- Frontend: the strip shows `roman`. When `roman_unconfirmed` is true, the explanation of the tier icon of that cell adds one short sentence from i18n: "The romanization of this vowel sign is not confirmed by a reader of Lontara." / "Romanisasi tanda vokal ini belum dikonfirmasi pembaca Lontara." A frontend test renders a decode fixture with `ke (to confirm)` and checks that the output has no "(to confirm)" and has the i18n sentence in the selected language.
- KA + E and KA + AE both give `ke`. The cell shows the glyph above the romanization, and the explanation names the sign (from the existing `sign` field), so the two stay apart.

## 9. Proof

- Before and after screenshots: `scripts/shots/shoot.ps1` gets a `SHOTS_TAG` value (`before` or `after`) that goes into the file names. The `before` set is taken from the current production before any change, the `after` set from the local build and then from production. Pages: home, translator decode (`ᨒᨙᨋᨚ`, the first example, both languages), translator encode, at 1100 and 390 px.
- Report: the (i) count before and after, the contrast table, the screenshots, and the list of tests that were changed (Requirement 9.3).

## 10. Open questions for the owner

1. The sentence follows UNESCO ("may be considered the most voluminous"), not "one of the longest". Is that wording acceptable, and is UNESCO the source you want, or do you have another one?
2. The logo with the name (`la-galigo-logo.svg`) or the mark only (`la-galigo-mark.svg`) in the centre?
3. Section labels: the owner first chose uppercase with letter spacing. On 2026-11-30 the owner revised this: sentence case, small and muted (see section 12).

## 12. Revision of 2026-11-30: readings as dictionary entries

Layout of one decoded word (EN, the example ᨒᨙᨋᨚ):

```
 Word 1   ᨒᨙᨋᨚ  (icon)
 Letter by letter (i)
   ᨒᨙ le (icon) · ᨋᨚ nro
 Possible readings (i)
 ─────────────────────────────────────────────
 1. lênrông (icon)  eel; kinds of fish
    final ng not written · lexicon evidence 5
    Matthes 1874: Aal, p. 914 · Soorten van visch, p. 1094
 ─────────────────────────────────────────────
 2. lônrông (icon)  young
    The Lontara you entered is one of several outcomes of this spelling, not the best-supported one.
    final ng not written · lexicon evidence 4
    Matthes 1874: Jong, p. 983
 ─────────────────────────────────────────────
 3. lênrô (icon)
    fixed rule, no evidence
```

- One card per word (`.result-card`). A reading is a list item (`li.reading`) with a 1 px `--hairline` top line and no background. `EvidenceCard` is no longer shown. The component file stays only if the viewer needs it; otherwise it is deleted.
- Glosses: from the entries of the evidence, in the selected language (`pickGloss`), distinct, joined by "; ". A gloss in the other language gets its label in brackets, an uncertain gloss gets "(uncertain)". When no entry has a gloss, the muted italic text "No gloss in the lexicon" stays, so that nothing looks missing. The note that a gloss is a machine translation of the Dutch headword is in the (i) of "Possible readings" and on the Disclaimer page.
- Line 2: `omitted` of the candidate as text with a new key per kind ("final {text} not written", "doubled {text} not written", "nasal {text} not written", "{text} not written", with "before syllable {n}" appended when the omission has a place), then the strength ("lexicon evidence {n}" or "fixed rule, no evidence"). Segments are joined by " · ".
- Reference line: `Matthes 1874:` then, for each evidence entry, "headword, p. page". When the spelling of the lexicon (`latin_raw`) differs from the reading, it follows the headword in brackets. When the stored Lontara differs from the text of the user, it follows after a comma. A Dutch note of the entry follows in brackets.
- Tooltip of the tier icon of a reading: the tier name and explanation, then one sentence per group of entries with the same status, confidence and weight ("2 entries: two models agreed, Latin confidence high, weight 4."), then "Read by models from the scan. Not audited by a person."
- The tooltip of the (i) on "Possible readings": the order paragraph (fixed rule or evidence first), the explanation of the readings, the note on glosses, the explanation of strength, and the note on omitted consonants.
- "Letter by letter": `ul.letters-line` of inline items, each `LontaraText` plus a `.t-detail` Latin, separated by " · ", with `TierIcon` only when `inheritedTier` gives a tier or the romanization is unconfirmed.
- Tooltips: `.info-tip-body` and `.tier-icon-body` get `max-width: min(24rem, 80vw)`, normal case, normal letter spacing. On a narrow screen they stay the bottom sheet.
- CSS: the rules `.candidate`, `.candidate-head`, `.candidate-rank`, `.evidence-*`, `.gloss*` and `.reason-dot` are removed and replaced by `.reading*`. A test reads `app.css` and fails when it has `text-transform` or `letter-spacing`.
- The viewer menu uses the same `CandidateRow`, so it gets the same entries.