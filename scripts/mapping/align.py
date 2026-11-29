"""Aligns agree readings: one Latin nucleus per Lontara syllable. Readings whose counts differ are
returned separately as unaligned. Nothing is guessed."""
from common import load_entries, lontara_syllables
from segment import segment


def aligned_readings():
    aligned, unaligned = [], []
    for _, entry in load_entries():
        for index, r in enumerate(entry.get("readings", [])):
            if r["lontara_status"] != "agree" or not r.get("lontara"):
                continue
            clusters, nuclei = segment(r["latin"])
            syl = lontara_syllables(r["lontara"])
            item = {"entry": entry["id"], "ordinal": index, "latin": r["latin"], "lontara": r["lontara"],
                    "clusters": clusters, "nuclei": nuclei, "syl": syl,
                    "latin_confidence": r["latin_confidence"]}
            (aligned if syl is not None and len(nuclei) == len(syl) else unaligned).append(item)
    return aligned, unaligned
