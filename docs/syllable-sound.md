# Sound of the syllables

Status: built, flagged. The sound is a recording of one speaker (speaker A) of each of the 138 syllables, joined one after the other. Nobody who reads Lontara has confirmed the pronunciation.

Code: `codes/frontend/app/lib/syllables.ts` (cut and sequence), `lib/audio-player.ts` (the one player), `lib/letters-index.ts` (the letter table, loaded once), `components/SoundControl.tsx` (the button), `components/SoundingText.tsx` (the lit text). Clips: `GET /api/letters/audio/{key}` (task 5). Tests: `lib/syllables.test.ts`, `lib/audio-player.test.ts`, `lib/letters.test.ts`. Browser check: `scripts/shots/sound-check.ps1`.

## What the sound is

The Lontara text is cut into syllables like the engine does (`parse_word`): a letter and the vowel sign that follows it. The letters and the signs come from the letter table of the backend, not from code points in the code. One clip sounds for each syllable, one after the other, with a pause of 120 ms inside a word, 400 ms after a word and 500 ms for a syllable that has no clip. A row of the letter table has 250 ms between its cells.

It is the sound of the letters as written. Final consonants and doubled consonants are not written in Lontara, so they are not sounded. It is not the pronunciation of a speaker of the language. One sentence says so, once on a page, near the first play button (`sound.note`, English and Indonesian).

## Where it can be played

- Words and sentences: every Lontara word has a small play button (tooltip "Listen letter by letter"): the word in Lontara to Bugis, the Lontara that Bugis to Lontara writes, and every result of the search by meaning.
- Letters and sounds: every cell plays alone, and every row has a button that plays its six cells in order.
- Manuscript page: the menu of a word, a phrase or a line has a play button. A line plays its words one after the other. The syllable that sounds is lit in the text of the menu and in the text on the page, and the box of the word is lit.

A click on a word of the manuscript opens its menu, as before. It does not play by itself: nothing in the app plays before a press (a test reads the sources for this).

## Rules

- One clip at a time. There is one audio element for the whole app. A new press stops the sequence that plays, and the same button is a stop button while it plays.
- A clip is asked for when its turn comes. The browser keeps a clip that it has heard before.
- A syllable that has no clip (the table does not know it, or its clip is missing or does not match the manifest) is skipped with a pause, named in a small line under the button ("No recording for ... It is skipped."), marked with a dashed line in the text, and logged. A clip that cannot be loaded or played is said the same way and the sequence goes on.
- Whitespace and the Lontara marks U+1A1E and U+1A1F are not sounded and are not reported. Any other character is reported.

## Measured on the demo page

`lib/syllables.test.ts` cuts every word of `page-001.json` (run with `--nocapture`): 218 words, 532 syllables, 89 different clips, and 0 syllables without a clip. All 138 syllables of the table have a clip (`audio_manifest.csv`). A syllable without a clip is therefore a case that the code handles and the tests cover with an artificial gap, not one that the page has today.
