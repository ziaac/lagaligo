#!/usr/bin/env python3
"""Build the Lontara (Buginese) letter inventory from the Unicode standard only.

No third-party website content is used. Names and code points come from the
`unicodedata` module of this Python install, so the table is reproducible.

Output (under --out):
  letters.csv        one row per syllable or sign (145 rows expected)
  glyphs/            empty, for glyph images the project renders itself
  audio/             empty, for recordings the project makes itself

File naming for glyphs and audio: {key}.png / {key}.wav, where key is
{consonant}_{vowel}, for example ka_a, ka_i, ka_u, ka_e, ka_o, ka_ae.
The vowel key follows the Unicode name of the vowel sign, so it never
depends on how a vowel is spelled in Latin. The Latin reading of each
vowel sign is a draft that a Lontara reader must confirm.
"""
from __future__ import annotations

import argparse
import csv
import sys
import unicodedata
from pathlib import Path

CONSONANT_CPS = range(0x1A00, 0x1A17)  # KA .. HA, 23 letters
VOWEL_SIGNS = [  # (key, code point)
    ("i", 0x1A17), ("u", 0x1A18), ("e", 0x1A19), ("o", 0x1A1A), ("ae", 0x1A1B),
]
MARKS = [("pallawa", 0x1A1E), ("section_end", 0x1A1F)]

# Draft Latin value of each consonant. Unicode names are authoritative; this is
# only a convenience and is flagged unvalidated in the output.
ROMAN_DRAFT = {
    "KA": "k", "GA": "g", "NGA": "ng", "NGKA": "ngk", "PA": "p", "BA": "b",
    "MA": "m", "MPA": "mp", "TA": "t", "DA": "d", "NA": "n", "NRA": "nr",
    "CA": "c", "JA": "j", "NYA": "ny", "NYCA": "nc", "YA": "y", "RA": "r",
    "LA": "l", "VA": "w", "SA": "s", "A": "", "HA": "h",
}
VOWEL_DRAFT = {"a": "a", "i": "i", "u": "u", "e": "e (to confirm)", "o": "o", "ae": "e (to confirm)"}

FIELDS = ["key", "kind", "text", "codepoints", "unicode_names", "consonant", "vowel_key",
          "roman_draft", "validated", "glyph_file", "audio_file"]


def short_name(cp: int) -> str:
    return unicodedata.name(chr(cp)).replace("BUGINESE LETTER ", "")


def build_rows() -> list[dict]:
    rows = []
    for cp in CONSONANT_CPS:
        name = short_name(cp)
        base = chr(cp)
        key_c = name.lower()
        variants = [("a", base, [cp])] + [(k, base + chr(v), [cp, v]) for k, v in VOWEL_SIGNS]
        for vkey, text, cps in variants:
            key = f"{key_c}_{vkey}"
            rows.append({
                "key": key, "kind": "syllable", "text": text,
                "codepoints": " ".join(f"U+{c:04X}" for c in cps),
                "unicode_names": " + ".join(unicodedata.name(chr(c)) for c in cps),
                "consonant": name, "vowel_key": vkey,
                "roman_draft": ROMAN_DRAFT[name] + VOWEL_DRAFT[vkey],
                "validated": "no", "glyph_file": f"glyphs/{key}.png", "audio_file": f"audio/{key}.wav",
            })
    for vkey, cp in VOWEL_SIGNS:
        key = f"sign_{vkey}"
        rows.append({
            "key": key, "kind": "vowel_sign", "text": chr(cp),
            "codepoints": f"U+{cp:04X}", "unicode_names": unicodedata.name(chr(cp)),
            "consonant": "", "vowel_key": vkey, "roman_draft": VOWEL_DRAFT[vkey],
            "validated": "no", "glyph_file": f"glyphs/{key}.png", "audio_file": "",
        })
    for key, cp in MARKS:
        rows.append({
            "key": key, "kind": "mark", "text": chr(cp),
            "codepoints": f"U+{cp:04X}", "unicode_names": unicodedata.name(chr(cp)),
            "consonant": "", "vowel_key": "", "roman_draft": "",
            "validated": "no", "glyph_file": f"glyphs/{key}.png", "audio_file": "",
        })
    return rows


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", default=str(Path(__file__).resolve().parents[2] / "resources" / "lontara-letters"))
    a = ap.parse_args()
    out = Path(a.out)

    rows = build_rows()
    keys = [r["key"] for r in rows]
    assert len(keys) == len(set(keys)), "duplicate keys"
    assert len(rows) == 23 * 6 + 5 + 2, f"unexpected row count {len(rows)}"
    for r in rows:
        assert all(0x1A00 <= ord(ch) <= 0x1A1F for ch in r["text"]), f"{r['key']} leaves the Buginese block"

    (out / "glyphs").mkdir(parents=True, exist_ok=True)
    (out / "audio").mkdir(parents=True, exist_ok=True)
    path = out / "letters.csv"
    with path.open("w", encoding="utf-8-sig", newline="") as f:
        w = csv.DictWriter(f, fieldnames=FIELDS)
        w.writeheader()
        w.writerows(rows)
    print(f"wrote {len(rows)} rows to {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
