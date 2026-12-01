# Page file format of the manuscript viewer

This file describes a Page file of `resources/manuscript/vol1/` (for example `page-001.json`) and its image. The pages of the volume are listed in `index.json` (see `codes/backend/src/volume.rs`); a folder without an index holds one Page file, as the fixtures of the tests do. The validator in `codes/backend/src/manuscript.rs` is the authority. The rules below are the same ones, numbered as in `.kiro/specs/manuscript-viewer/design.md` section 2.5.

Check a file before handing it over: `powershell -File scripts/validate-manuscript.ps1`. It prints every problem and warning, and exits with 1 when there is an error.

## Files

```
resources/manuscript/
  page-001.json     UTF-8, no byte order mark
  page-001.jpg      JPEG, PNG or WebP, at most 8 MB, named in the JSON
```

A folder without `index.json` must hold exactly one `.json` Page file. A volume folder lists its pages in `index.json`: every page with its number (1, 2, 3 without a gap), its id, its status (`ok` or `no_text` with a reason), whether it was checked, and its files. An optional `review` field of a Page file says whether a person compared the lines with the scan (`checked`) and what that means (`meaning`).

## Coordinates

Pixels of the Page image, origin at the top left. A box is `[x, y, width, height]`. Numbers may have decimals. Width and height are above 0, and the box lies inside the image.

## Version 1

| Field | Required | Meaning |
|---|---|---|
| `format_version` | yes | `1` or `2` |
| `page_id` | yes | 1 to 40 characters, `a-z`, `0-9`, `-` |
| `source.manuscript`, `holder`, `folio`, `url`, `rights`, `retrieved_on` | yes | Where the scan comes from. `url` starts with `https://`. `retrieved_on` is `YYYY-MM-DD`. |
| `image.file` | yes | File name in the same folder, no path |
| `image.width`, `image.height` | yes | Must equal the real file |
| `image.alt.en`, `image.alt.id` | yes | Short description per language |
| `transcription.status` | yes | `model_draft` or `reader_reviewed` |
| `transcription.produced_by`, `produced_on` | yes | Who or what made the text, and when |
| `transcription.reviewed_by`, `reviewed_on` | yes | `null`, unless the status is `reader_reviewed`, then both are set |
| `lines[].id` | yes | Unique, 1 to 20 characters, `a-z`, `0-9`, `-` |
| `lines[].number` | yes | Unique whole number above 0 |
| `lines[].box` | yes | Box of the line |
| `lines[].words[]` | yes | Words in reading order, at least one |
| `words[].id` | yes | Unique in the file, 1 to 24 characters, `a-z`, `0-9`, `-` |
| `words[].kind` | no | `word` (default) or `mark` |
| `words[].lontara` | yes | A word: U+1A00 to U+1A1D only, at most 64 characters. A mark: U+1A1E or U+1A1F only. `null` exactly when `legibility` is `unreadable`. |
| `words[].box` | yes | Box of the word |
| `words[].legibility` | yes | `clear`, `uncertain`, or `unreadable`. A mark is `clear`. |
| `words[].note` | no | At most 120 characters, no control characters |

## Version 2 adds

| Field | Required | Meaning |
|---|---|---|
| `transcription.status` | yes | Also `edition_aligned` |
| `transcription.method` | for `edition_aligned` | Short text, at most 300 characters |
| `text_source.citation`, `url`, `licence` | for `edition_aligned`, otherwise not allowed | The edition. Citation at most 500 characters, `url` starts with `https://`, licence as the source states it, at most 120 characters. |
| `words[].edition_latin` | for `edition_aligned` words of kind `word`, otherwise not allowed | The word as printed in the edition, 1 to 64 characters |
| `words[].split` | no | `start` or `end`. Only for `edition_aligned`. |
| `words[].box_approximate` | no (default `false`) | `true` when the word box is an estimate |

## Split words

A word of the edition that continues on the next line is stored as two words:

- the `start` word is the last word of its line,
- the `end` word is the first word of the next line (next by `number`),
- both have the same `edition_latin`, both have legibility `uncertain`, and both are of kind `word`,
- the two `lontara` texts joined (start, then end) are at most 64 characters.

The viewer decodes the joined word and shows its candidates on both fragments.

## What the file must not contain

A Latin reading made by a model, candidates, a tier, a probability, a translation. Any field that is not in the tables is an error, so nothing is dropped silently. `edition_latin` is the printed edition word. It is never sent to the engine.

## Limits

At most 60 lines and 400 words. A word box outside its line box (more than 0.5 px) is a warning, not an error.

## Problem codes

`unknown_field`, `missing_field`, `field_not_allowed_in_version`, `field_not_allowed_for_status`, `field_not_allowed_for_mark`, `status_not_allowed_in_version`, `unsupported_version`, `invalid_id`, `duplicate_id`, `invalid_number`, `duplicate_number`, `invalid_status`, `reviewer_required`, `reviewer_not_allowed`, `invalid_date`, `url_not_https`, `empty_string`, `too_long`, `control_character`, `wrong_type`, `invalid_box`, `box_outside_image`, `invalid_kind`, `invalid_legibility`, `invalid_lontara`, `lontara_required`, `lontara_not_allowed`, `mark_must_be_clear`, `invalid_split`, `split_pair_invalid`, `split_must_be_uncertain`, `split_joined_too_long`, `too_many_lines`, `too_many_words`, `empty_list`, `image_file_missing`, `invalid_image_file`, `image_too_large`, `image_unreadable`, `image_type_not_supported`, `image_size_mismatch`, `invalid_image_size`, `invalid_json`, `invalid_utf8`, `utf8_bom`, `more_than_one_page`, `unreadable_file`, `internal_mismatch` (the validator accepted a file that the typed reader rejects, which is a bug to report). The warning code is `word_box_outside_line_box`.