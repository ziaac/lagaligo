# Search by meaning (Indonesian or English to Bugis words)

Code: `codes/engine/src/gloss_search.rs`, `codes/backend/src/latin_lookup.rs` (`search_json`), `POST /api/search`. Tests: `codes/engine/tests/gloss_search.rs` (real lexicon), `codes/backend/tests/api.rs`, `codes/frontend/app/lib/search.test.ts`. Browser check: `scripts/shots/search-check.ps1`.

## How a word is matched

1. The word is matched as a whole word of the gloss (`gloss_id` on `/id`, `gloss_en` on `/en`). "makan" matches "memberi makan" and does not match "makanan".
2. Only when no gloss has the word as a whole word, the glosses with the word inside a longer word are used (at least 3 letters), and the answer says `partial`.
3. Case, marks and punctuation do not count.

## How the results are ordered

1. First the Bugis words of entries that have the word as a whole item of the gloss. An item is what stands between commas or semicolons: "mau" in "mau, ingin".
2. Then the Bugis words that have it only inside a phrase: "mau" in "tidak mau" (téya).
3. Inside each group: the strength of the evidence (sum over entries of the best weight of a reading), then the Matthes spelling in alphabetical order. No other rule orders a result. When several words have the same strength, the order between them is the alphabet, not evidence.

## What the page shows

A result is one line like a dictionary: the modern spelling in bold, the Matthes spelling small and muted, the Lontara written by the engine, the meanings of the entries in italics, and under it the Dutch headwords and printed pages in small muted text. Five results at first, the others behind "see all". Every result is flagged. The glosses are machine translations of the Dutch headword, and the page says so once above the results. It is a word search, not a sentence translation.

## Measured on the real lexicon (the tests print these)

| Search | Result |
|---|---|
| id `mau` | ló at 1, téya at 6 (5 exact words, then 1 phrase word) |
| en `want` | ló at 1 |
| id `makan` | ânre at 1 (6 exact words, then 14 phrase words) |
| en `eat` | ânre at 1 of 13 (no exact word) |
| en `food` | ânre at 1 of 9 (1 exact word) |

Everything here is flagged: the lexicon was read by models and no person has audited it.
