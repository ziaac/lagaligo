"""Shared helpers for the Matthes mapping study (Task 2). Read only: nothing here writes to resources/."""
import csv
import json
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LEXICON = ROOT / "resources" / "lexicon" / "lexicon.jsonl"
LETTERS = ROOT / "resources" / "lontara-letters" / "letters.csv"

# Unicode Buginese block
CONSONANT_LETTERS = {  # code point -> Unicode name suffix
    0x1A00: "KA", 0x1A01: "GA", 0x1A02: "NGA", 0x1A03: "NGKA", 0x1A04: "PA", 0x1A05: "BA",
    0x1A06: "MA", 0x1A07: "MPA", 0x1A08: "TA", 0x1A09: "DA", 0x1A0A: "NA", 0x1A0B: "NRA",
    0x1A0C: "CA", 0x1A0D: "JA", 0x1A0E: "NYA", 0x1A0F: "NYCA", 0x1A10: "YA", 0x1A11: "RA",
    0x1A12: "LA", 0x1A13: "VA", 0x1A14: "SA", 0x1A15: "A", 0x1A16: "HA",
}
VOWEL_SIGNS = {0x1A17: "i", 0x1A18: "u", 0x1A19: "e", 0x1A1A: "o", 0x1A1B: "ae"}
MARKS = {0x1A1E, 0x1A1F}


def load_entries():
    with open(LEXICON, encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            yield number, json.loads(line)


def load_letters():
    with open(LETTERS, encoding="utf-8-sig", newline="") as handle:
        return list(csv.DictReader(handle))


def lontara_syllables(text):
    """Split a Lontara string into (letter_name, vowel) pairs. Returns None if a character is unknown.
    The vowel is 'a' when no sign follows (the inherent vowel)."""
    out = []
    for ch in text:
        cp = ord(ch)
        if cp in CONSONANT_LETTERS:
            out.append([CONSONANT_LETTERS[cp], "a"])
        elif cp in VOWEL_SIGNS and out and out[-1][1] == "a":
            out[-1][1] = VOWEL_SIGNS[cp]
        else:
            return None
    return [tuple(pair) for pair in out]


def nfd(text):
    return unicodedata.normalize("NFD", text)


def explain(text):
    return " ".join(f"U+{ord(c):04X}" for c in text)
