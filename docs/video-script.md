# Demo video: scenario and narration

Target length: about 3 minutes (check the current limit in the Devpost rules before recording). Recorded on https://lagaligo.zia.ac in English, desktop browser at 1100 to 1280 px wide, sound on. Each scene lists what must be on screen and what is said. Spoken text is about 400 words, which is about 2 minutes 50 seconds at a calm pace.

Rules for the recording:
- Every scene that shows the edition text or the Indonesian translation also shows the credit line (scene 9 and the end card): edition 2017, oxis.org, CC BY-NC 4.0.
- Show only this app, its repository and Kiro. No other third-party material.
- Keep the honesty markers visible; do not cut the triangle icons out of the frame.

## Scene 1. Title (0:00 to 0:12)

On screen: the home page with the logo and the sentence from UNESCO Memory of the World. The three buttons: Letters and sounds, Words and sentences, Learn from the manuscript.

Narration: "La Galigo is a Bugis epic, possibly the longest literary work in the world. It is written in Lontara, a script that few people can read today. La Galigo Reborn teaches you to read it, on the real manuscript."

## Scene 2. Letters and sounds (0:12 to 0:35)

On screen: `/en/letters`. Press the syllable ka, then the play button of the row KA (six syllables light up in turn). Hover the triangle on an e or ae cell to show its tooltip.

Narration: "Start with the letters. Twenty-three letters, six vowel signs, one hundred thirty-eight syllables, each recorded by one speaker. The triangle means flagged: the vowel signs e and ae have not been confirmed by a reader of Lontara, and the app says so."

## Scene 3. Lontara to Bugis (0:35 to 1:05)

On screen: `/en/read`, mode "Lontara to Bugis (Latin letters)", example ᨆᨋᨙ. Show the readings with meaning, the Dutch headword and page of the Matthes dictionary. Press the play button: ma, then nre.

Narration: "Lontara does not write final or doubled consonants, so one word has many readings. The engine lists them all and checks each one by writing it back. Readings with evidence in the Matthes dictionary of 1874 come first, with the Dutch headword and the page. The meaning is a machine translation of that headword, and the app says that too. Press play, and you hear the letters as written: ma, nre."

## Scene 4. Bugis to Lontara (1:05 to 1:20)

On screen: mode "Bugis (Latin letters) to Lontara", example `meloka manre`. Show the Lontara, and the cut `ma-` + `anre` with its meaning.

Narration: "Type Bugis in Latin letters, and get Lontara. The app also finds the stem: manre is ma plus anre, food."

## Scene 5. Search by meaning (1:20 to 1:35)

On screen: mode "Search from English", example `want food`. Two groups, the note above them, lô first for want.

Narration: "Or start from your own language. Want finds lô. This is a word search in the dictionary, not a translation of sentences."

## Scene 6. The manuscript (1:35 to 2:05)

On screen: `/en/manuscript/1`. The scan with markers. Zoom in, drag the page. Press "Show text". Click a word: the menu with Lontara, the Latin of the edition, the readings and the translation of the verse.

Narration: "Now the manuscript. All one hundred eighty-four pages of volume one, from Leiden. Every word has a marker. Click a word, and you see its Lontara, the Latin of the 2017 edition, the readings of the engine, and the Indonesian translation of the verse."

## Scene 7. Hear a line (2:05 to 2:25)

On screen: click line number 2, press play in the menu. The lit box moves along the words on the scan, the lit syllable moves in the text. Press stop.

Narration: "Choose a line and press play. The app joins the syllable recordings, one at a time, and lights the syllable you hear on the page."

## Scene 8. More pages (2:25 to 2:35)

On screen: Next page, then type 47. Page 47 shows its scan with "The text of this page is not available yet" and the reason.

Narration: "Turn the pages. Where the edition text could not be paired with a page, the app shows the scan and tells you why."

## Scene 9. Honesty and limits (2:35 to 2:50)

On screen: the footer link Disclaimer and limits. Scroll past the sources (scans of Leiden University Libraries, edition text from oxis.org, CC BY-NC 4.0) and "What the app does not claim".

Narration: "Every result is proven, flagged, or out of scope. No model decides a reading; only the code does. The limits and every source are written on this page, in English and Indonesian."

## Scene 10. Built with Kiro (2:50 to 3:00)

On screen: the repository on GitHub, the folder `.kiro/specs` and `.kiro/steering`, then a tasks.md with checked tasks.

Narration: "Built with Kiro: four specs, four steering files, property-based tests, and a check after every deploy."

## End card

On screen, as text:
La Galigo Reborn, https://lagaligo.zia.ac
Manuscript scans: NBG-Boeg 188, Leiden University Libraries, public domain as stated by the holder.
Edition text and translation: La Galigo menurut naskah NBG 188, jilid 1, ed. 2, Yayasan Pustaka Obor Indonesia, KITLV-Jakarta, 2017, via oxis.org, CC BY-NC 4.0.
Dictionary: B. F. Matthes, 1874. Syllable audio: recorded by the project author.

## Check before recording

- Production health shows the latest build, and the pages, sounds and examples above work (`scripts/shots/volume-check.ps1`, `sound-check.ps1` with `BASE=https://lagaligo.zia.ac`).
- The browser plays sound (the first press starts it; nothing plays by itself).
- Close other tabs and notifications.
