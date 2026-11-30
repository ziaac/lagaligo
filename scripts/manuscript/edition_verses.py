#!/usr/bin/env python3
"""Verses of one manuscript page with the edition's Indonesian translation, mapped to manuscript lines.

Source: La Galigo menurut naskah NBG 188, edition 2 (2017), volume 1 (obtained from oxis.org,
CC BY-NC 4.0 as stated by that site). The edition prints the Bugis text (even book pages) and the
Indonesian translation (odd book pages) verse by verse with the same verse order, so verse k of
the translation belongs to verse k of the Bugis text.

Each manuscript line gets the verses whose syllables fall on it, using the same syllable stream as
edition_page.py (so the same caveat holds: boundaries can be off by a few syllables).

Usage
  python -I edition_verses.py --volume 1 --ms-page 1 --page-id lg01_0009 --out-name page-001
Output: resources/manuscript/<out-name>.verses.json
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

import pymupdf

sys.path.insert(0, str(Path(__file__).resolve().parent))
from edition_page import BOOKS, page_text, syllables  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
PROC = Path(r"E:\pre-project\lagaligo-processed")


def translation(volume: int, ms_page: int) -> tuple[str, list[str]]:
    """Title and verses of the Indonesian translation between [n] and [n+1]."""
    doc = pymupdf.open(BOOKS[volume])
    bugis_start = next(i for i in range(len(doc)) if f"[{ms_page}]" in doc[i].get_text())
    text = ""
    for i in range(bugis_start + 1, min(bugis_start + 13, len(doc)), 2):  # translation pages
        t = doc[i].get_text()
        text += t + "\n"
        if f"[{ms_page + 1}]" in t:
            break
    a, b = text.index(f"[{ms_page}]"), text.index(f"[{ms_page + 1}]")
    head = [h.strip() for h in text[:a].splitlines() if h.strip()]
    title = [h for h in head if h.isupper() and len(h) > 10 and h != "LA GALIGO"][-1]
    verses = []
    for l in text[a + len(f"[{ms_page}]"):b].splitlines():
        s = l.strip()
        if not s or re.fullmatch(r"\d+", s) or s.startswith("La Galigo I") or re.match(r"\d+/\d+/\d{4}", s) \
                or s == "LA GALIGO" or s.isupper():
            continue
        verses.append(s)
    return title, verses


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--volume", type=int, required=True)
    ap.add_argument("--ms-page", type=int, required=True)
    ap.add_argument("--page-id", required=True)
    ap.add_argument("--out-name", default="page-001")
    a = ap.parse_args()

    bugis = page_text(a.volume, a.ms_page)
    b_title, b_verses = bugis[0], bugis[1:]
    t_title, t_verses = translation(a.volume, a.ms_page)
    if len(b_verses) != len(t_verses):
        raise SystemExit(f"verse counts differ: Bugis {len(b_verses)}, translation {len(t_verses)}")

    # syllable count per verse, in the same stream order as edition_page.py
    per_verse = []
    for v in b_verses:
        n = 0
        for w in re.findall(r"[A-Za-zÀ-ÿ'-]+", v):
            for part in w.split("-"):
                n += len(syllables(part))
        per_verse.append(n)

    al = json.loads((PROC / "manuscript-draft" / a.page_id / "edition_align.json").read_text(encoding="utf-8"))
    body = [r for r in al["rows"] if r["role"] == "body"]
    if sum(per_verse) != sum(r["syllables"] for r in body):
        raise SystemExit("syllable totals differ from edition_align.json; rerun edition_page.py")

    # verse k covers syllables [start_k, end_k); line covers [cut_j, cut_j+1)
    starts, acc = [], 0
    for n in per_verse:
        starts.append((acc, acc + n))
        acc += n
    line_ranges, acc = {}, 0
    for r in body:
        line_ranges[r["line"]] = (acc, acc + r["syllables"])
        acc += r["syllables"]

    verses = []
    for k, (bv, tv) in enumerate(zip(b_verses, t_verses), 1):
        s0, s1 = starts[k - 1]
        lines = [ln for ln, (l0, l1) in line_ranges.items() if s0 < l1 and l0 < s1]
        verses.append({"n": k, "bugis": bv, "id": tv, "lines": lines})

    out = {
        "format_version": 1,
        "page_id": "nbg188-part1-p001",
        "title": {"line": 1, "bugis": b_title, "id": t_title},
        "verses": verses,
        "method": "Verse k of the Indonesian translation pairs with verse k of the Bugis text (same order in the "
                  "edition). Verses are placed on manuscript lines by the syllable stream used for the line text, "
                  "so a verse at a line boundary can be listed on both lines.",
        "text_source": {
            "citation": "La Galigo menurut naskah NBG 188, jilid 1, ed. 2. Transcription draft and translation "
                        "Muhammad Salim, editor Fachruddin Ambo Enre. Jakarta: Yayasan Pustaka Obor Indonesia, "
                        "KITLV-Jakarta, 2017, pp. 62-65",
            "url": "https://oxis.org/",
            "licence": "CC BY-NC 4.0 as stated by oxis.org",
        },
    }
    path = ROOT / "resources" / "manuscript" / f"{a.out_name}.verses.json"
    path.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(verses)} verses, title '{t_title}', lines covered {sorted({l for v in verses for l in v['lines']})}")
    print(path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
