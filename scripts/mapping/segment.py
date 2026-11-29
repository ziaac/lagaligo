"""Splits a Matthes Latin reading into consonant runs and vowel nuclei. No guessing about Lontara here.

A nucleus is one vowel base letter (a e i o u) with its combining marks, except that the pair
o + e (marks on either) is treated as one nucleus, because the data shows it standing for the
vowel sign u (for example "lôsoe" = LA-o SA-u). That rule is itself reported with its support.
A diaeresis (U+0308) never merges two vowels.
"""
import unicodedata

VOWELS = set("aeiou")
COMBINING = lambda ch: 0x300 <= ord(ch) < 0x370  # noqa: E731


def units(text):
    """NFD text into a list of (base, marks) tuples. Combining marks attach to the base before them."""
    out = []
    for ch in unicodedata.normalize("NFD", text):
        if COMBINING(ch) and out:
            out[-1] = (out[-1][0], out[-1][1] + ch)
        else:
            out.append((ch, ""))
    return out


def segment(text):
    """Returns (clusters, nuclei) where clusters has len(nuclei)+1 items.
    clusters[i] is the consonant run before nucleus i, clusters[-1] is the run after the last nucleus.
    Each cluster is a string in NFD (letters with their marks). Each nucleus is an NFD string."""
    us = units(text.lower())
    clusters, nuclei, current = [], [], ""
    i = 0
    while i < len(us):
        base, marks = us[i]
        if base in VOWELS:
            nucleus = base + marks
            # o followed by e: the u pair, unless a diaeresis separates them
            if base == "o" and i + 1 < len(us) and us[i + 1][0] == "e" and "\u0308" not in us[i + 1][1]:
                nucleus += us[i + 1][0] + us[i + 1][1]
                i += 1
            clusters.append(current)
            nuclei.append(nucleus)
            current = ""
        else:
            current += base + marks
        i += 1
    clusters.append(current)
    return clusters, nuclei
