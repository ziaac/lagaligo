#!/usr/bin/env python3
"""Build the viewer page file (format version 2) from the edition alignment.

Input : edition_align.json (from edition_page.py), the line boxes from manifest/lines.jsonl,
        the master JPEG of the page.
Output: resources/manuscript/page-001.json and page-001.jpg

Format version 2 = version 1 of .kiro/specs/manuscript-viewer/design.md plus:
  transcription.status "edition_aligned", transcription.method, text_source{citation,url,licence},
  words[].edition_latin (the word as printed in the edition), words[].split ("start"|"end"),
  words[].box_approximate (true: the word box is a share of the line, not measured).
Word boxes are cut from the ink extent of the line in proportion to syllables, so they are
approximate. The Lontara of each word is derived from the edition Latin by rule.
"""
from __future__ import annotations

import argparse
import json
import shutil
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
PROC = Path(r"E:\pre-project\lagaligo-processed")


def black_cols(img: Image.Image, box: list[int], min_px: int = 3) -> np.ndarray:
    """Columns (absolute x) holding the scribe's black ink. Matthes's red and purple marks and pencil
    notes are excluded: black ink is dark and has little colour."""
    a = np.asarray(img.crop(tuple(box)).convert("RGB"), dtype=np.int16)
    mx, mn = a.max(axis=2), a.min(axis=2)
    black = (mx < 120) & ((mx - mn) < 45)
    return box[0] + np.where(black.sum(axis=0) >= min_px)[0]


def ink_x(img: Image.Image, box: list[int]) -> tuple[int, int]:
    cols = black_cols(img, box)
    return (int(cols[0]), int(cols[-1])) if len(cols) else (box[0], box[2])


def fit_line(img: Image.Image, box: list[int], max_gap: int = 45, pad: int = 6) -> list[int]:
    """Move the left and right edges of a line box to the black ink of that line. The segmenter cut
    the first letters off every line; ink is followed outward while gaps stay under max_gap px."""
    x0, y0, x1, y1 = box
    # shrink the band a little so the neighbouring lines do not pull the edges
    h = y1 - y0
    band = [0, y0 + h // 6, img.width, y1 - h // 6]
    cols = set(black_cols(img, band).tolist())
    inside = sorted(c for c in cols if x0 <= c <= x1)
    if not inside:
        return box
    left, right = inside[0], inside[-1]
    while any(c in cols for c in range(left - max_gap, left)):
        left = max(c for c in range(left - max_gap, left) if c in cols)
    return [max(0, left - pad), y0, min(img.width, right + pad), y1]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--page-id", default="lg01_0009")
    ap.add_argument("--out-name", default="page-001")
    a = ap.parse_args()
    al = json.loads((PROC / "manuscript-draft" / a.page_id / "edition_align.json").read_text(encoding="utf-8"))
    boxes = {}
    for l in (PROC / "manifest" / "lines.jsonl").read_text(encoding="utf-8").splitlines():
        r = json.loads(l)
        if r.get("kind") == "line" and r["page_id"] == a.page_id:
            boxes[r["line_no"]] = r["box"]  # last run wins
    master = PROC / "manuscript" / "master" / ("part" + a.page_id[2:4]) / f"{a.page_id}.jpg"
    img = Image.open(master)
    W, H = img.size

    # rebuild the word pieces per line from the alignment text
    lines = []
    for row in al["rows"]:
        n = row["line"]
        x0, y0, x1, y1 = fit_line(img, boxes[n])
        ix0, ix1 = ink_x(img, [x0, y0, x1, y1])
        pieces = row["pieces"]
        total = sum(p["syllables"] for p in pieces) or 1
        cur = 0
        words = []
        for k, p in enumerate(pieces, 1):
            n_s = p["syllables"]
            wx0 = ix0 + (ix1 - ix0) * cur / total
            wx1 = ix0 + (ix1 - ix0) * (cur + n_s) / total
            cur += n_s
            lontara = p["lontara"]
            w = {"id": f"l{n:02d}w{k:02d}", "lontara": lontara or None,
                 "box": [round(wx0, 1), y0, round(max(1.0, wx1 - wx0), 1), y1 - y0],
                 "legibility": "uncertain" if p["split"] else "clear",
                 "edition_latin": p["word"], "box_approximate": True}
            if p["split"]:
                w["split"] = p["split"]
                w["note"] = "word split across lines; boundary estimated"
            if not lontara:
                w["legibility"] = "unreadable"
            words.append(w)
        lines.append({"id": f"l{n:02d}", "number": n, "box": [x0, y0, x1 - x0, y1 - y0], "words": words})

    out_dir = ROOT / "resources" / "manuscript"
    out_dir.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(master, out_dir / f"{a.out_name}.jpg")
    page = {
        "format_version": 2,
        "page_id": "nbg188-part1-p001",
        "source": {
            "manuscript": "NBG-Boeg 188",
            "holder": "Leiden University Libraries",
            "folio": "Vol. 1, scan 10 (pencil page number 1)",
            "url": "https://hdl.handle.net/1887.1/item:29355",
            "rights": "public domain as stated by the holder at download",
            "retrieved_on": "2026-11-25",
        },
        "image": {"file": f"{a.out_name}.jpg", "width": W, "height": H,
                  "alt": {"en": "Scan of the first page of La Galigo, NBG-Boeg 188, volume 1",
                          "id": "Pindaian halaman pertama La Galigo, NBG-Boeg 188, jilid 1"}},
        "transcription": {
            "status": "edition_aligned",
            "produced_by": "scripts/manuscript/edition_page.py and build_page_json.py",
            "produced_on": "2026-11-30",
            "reviewed_by": None, "reviewed_on": None,
            "method": "Edition Latin text of manuscript page [1] cut into lines in proportion to ink width; "
                      "Lontara derived from the Latin by rule; word boxes are shares of the line",
        },
        "text_source": {
            "citation": "La Galigo menurut naskah NBG 188, jilid 1, ed. 2. Transcription draft and translation "
                        "Muhammad Salim, editor Fachruddin Ambo Enre. Jakarta: Yayasan Pustaka Obor Indonesia, "
                        "KITLV-Jakarta, 2017, pp. 62-64",
            "url": "https://oxis.org/",
            "licence": "CC BY-NC 4.0 as stated by oxis.org",
        },
        "lines": lines,
    }
    (out_dir / f"{a.out_name}.json").write_text(json.dumps(page, ensure_ascii=False, indent=1) + "\n",
                                               encoding="utf-8", newline="\n")
    nw = sum(len(l["words"]) for l in lines)
    print(f"{len(lines)} lines, {nw} words, image {W}x{H}, {(out_dir / f'{a.out_name}.jpg').stat().st_size / 1e6:.2f} MB")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
