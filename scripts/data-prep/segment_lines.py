#!/usr/bin/env python3
"""Find the text lines on manuscript pages and cut one image per line.

The pages are regular and the lines run across the page, so a horizontal ink
profile is enough. The page is analysed at reduced size. Crops are cut from the
full-size JPEG master, so line images keep the original detail.

Method
  1. Find the paper area (bright pixels). The dark book border is left out.
  2. Count ink pixels per row inside the central text columns, smooth it, and
     take the rows above a fraction of a typical line as text.
  3. Rows of text separated by a clear gap are lines. A line has to be wide
     enough, so a pencil folio number or a stray mark is not taken as a line.
  4. Cut each line with padding and save it. Record the box in the manifest.

Nothing is guessed. A page whose line count is outside the expected range is
written to the manifest with status "check" and a reason, and crops are still
made so a person can look. An overlay picture with the boxes can be written for
pages you want to inspect.

Output under --out (default: <processed>/lines)
  lines/partNN/lgNN_PPPP_L01.webp ...     one image per line (lossless gray)
  overlay/lgNN_PPPP.jpg                   page with line boxes (--overlay)
  manifest/lines.jsonl                    one row per line, plus one row per page
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ANALYSIS_EDGE = 1600
EXPECTED_MIN, EXPECTED_MAX = 10, 24


def smooth(v: np.ndarray, k: int) -> np.ndarray:
    return np.convolve(v, np.ones(k) / k, mode="same")


def find_lines(gray: np.ndarray) -> dict:
    """gray: 2-D uint8 at analysis size. Returns line boxes in analysis pixels."""
    h, w = gray.shape
    bright = gray > 150
    cols = np.flatnonzero(bright.mean(axis=0) > 0.55)
    rows = np.flatnonzero(bright.mean(axis=1) > 0.55)
    if len(cols) < 0.3 * w or len(rows) < 0.3 * h:
        return {"status": "check", "note": "paper area not found", "boxes": []}
    px0, px1, py0, py1 = int(cols[0]), int(cols[-1]), int(rows[0]), int(rows[-1])
    pw, ph = px1 - px0, py1 - py0
    tx0, tx1 = px0 + int(0.15 * pw), px1 - int(0.05 * pw)
    ty0, ty1 = py0 + int(0.04 * ph), py1 - int(0.03 * ph)

    ink = gray[ty0:ty1, tx0:tx1] < 110
    prof = smooth(ink.sum(axis=1).astype(float), 7)
    ref = float(np.percentile(prof, 90))
    if ref < 5:
        return {"status": "check", "note": "no ink found, probably a blank or cover page", "boxes": []}
    on = prof > 0.15 * ref

    # group consecutive text rows, bridging tiny breaks
    idx = np.flatnonzero(on)
    if not len(idx):
        return {"status": "check", "note": "no text rows", "boxes": []}
    breaks = np.flatnonzero(np.diff(idx) > max(3, int(0.004 * ph)))
    starts = np.concatenate(([idx[0]], idx[breaks + 1]))
    ends = np.concatenate((idx[breaks], [idx[-1]]))
    boxes = []
    min_h = max(8, int(0.012 * ph))
    min_w = int(0.35 * (tx1 - tx0))
    for s, e in zip(starts, ends):
        if e - s + 1 < min_h:
            continue
        band = ink[s:e + 1]
        xs = np.flatnonzero(band.sum(axis=0) > 0)
        if not len(xs) or xs[-1] - xs[0] < min_w:
            continue
        boxes.append([tx0 + int(xs[0]), ty0 + int(s), tx0 + int(xs[-1]) + 1, ty0 + int(e) + 1])
    status, note = "ok", ""
    n = len(boxes)
    if n < EXPECTED_MIN or n > EXPECTED_MAX:
        status, note = "check", f"{n} lines found, expected {EXPECTED_MIN} to {EXPECTED_MAX}"
    elif n > 1:
        gaps = np.diff([b[1] for b in boxes])
        if gaps.max() > 1.8 * np.median(gaps):
            status, note = "check", "uneven line spacing, a line may be missing or merged"
    return {"status": status, "note": note, "boxes": boxes, "paper": [px0, py0, px1, py1]}


def process(master: Path, page_id: str, out: Path, overlay: bool) -> tuple[dict, list[dict]]:
    full = Image.open(master).convert("L")
    scale = ANALYSIS_EDGE / max(full.size)
    small = full.resize((round(full.width * scale), round(full.height * scale)), Image.Resampling.LANCZOS)
    res = find_lines(np.asarray(small))
    part = page_id[:4]
    rows = []
    pad = int(0.012 * full.height)
    for i, (x0, y0, x1, y1) in enumerate(res["boxes"], 1):
        bx0, by0, bx1, by1 = (int(v / scale) for v in (x0, y0, x1, y1))
        bx0, bx1 = max(0, bx0 - pad), min(full.width, bx1 + pad)
        by0, by1 = max(0, by0 - pad), min(full.height, by1 + pad)
        lid = f"{page_id}_L{i:02d}"
        path = out / "lines" / f"part{part[2:]}" / f"{lid}.webp"
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_name(path.name + ".tmp")
        full.crop((bx0, by0, bx1, by1)).save(tmp, "WEBP", lossless=True, quality=100, method=4)
        os.replace(tmp, path)
        rows.append({"kind": "line", "line_id": lid, "page_id": page_id, "line_no": i,
                     "box": [bx0, by0, bx1, by1], "file": path.relative_to(out).as_posix()})
    if overlay:
        rgb = full.convert("RGB")
        d = ImageDraw.Draw(rgb)
        for r in rows:
            d.rectangle(r["box"], outline=(220, 40, 40), width=6)
            d.text((r["box"][0] + 10, r["box"][1] + 4), str(r["line_no"]), fill=(220, 40, 40))
        rgb.thumbnail((1400, 2000))
        p = out / "overlay" / f"{page_id}.jpg"
        p.parent.mkdir(parents=True, exist_ok=True)
        rgb.save(p, quality=80)
    page = {"kind": "page", "page_id": page_id, "status": res["status"], "note": res["note"], "lines": len(rows)}
    return page, rows


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed", help="folder made by convert_pdfs.py")
    ap.add_argument("--parts", default="1-12")
    ap.add_argument("--pages", default="", help="e.g. 90-110 (page numbers inside each part). Default: all")
    ap.add_argument("--overlay", action="store_true", help="write a picture with the boxes for each page")
    a = ap.parse_args()
    src = Path(a.src)
    out = src

    def span(spec: str, lo: int, hi: int) -> list[int]:
        """'1-12', '2,5,7' or '90-110,150' to a sorted list; empty means lo..hi."""
        if not spec:
            return list(range(lo, hi + 1))
        out_: set[int] = set()
        for chunk in spec.split(","):
            s = chunk.strip().split("-")
            if s[0]:
                out_.update(range(int(s[0]), int(s[-1]) + 1))
        return sorted(out_)

    pages_out, lines_out, missing = [], [], 0
    for part in span(a.parts, 1, 12):
        d = src / "manuscript" / "master" / f"part{part:02d}"
        if not d.is_dir():
            print(f"missing folder {d}")
            missing += 1
            continue
        for m in sorted(d.glob("lg*_*.jpg")):
            num = int(m.stem.split("_")[1])
            if a.pages and num not in span(a.pages, 0, 10**6):
                continue
            page, rows = process(m, m.stem, out, a.overlay)
            pages_out.append(page)
            lines_out.extend(rows)

    mpath = src / "manifest" / "lines.jsonl"
    mpath.parent.mkdir(parents=True, exist_ok=True)
    prev = {}
    if mpath.is_file():
        for l in mpath.read_text(encoding="utf-8").splitlines():
            if l.strip():
                r = json.loads(l)
                prev[(r["kind"], r.get("line_id") or r["page_id"])] = r
    for r in pages_out:
        prev[("page", r["page_id"])] = r
    new_pages = {r["page_id"] for r in pages_out}
    for k in [k for k, v in prev.items() if k[0] == "line" and v["page_id"] in new_pages]:
        del prev[k]
    for r in lines_out:
        prev[("line", r["line_id"])] = r
    tmp = mpath.with_name(mpath.name + ".tmp")
    tmp.write_text("\n".join(json.dumps(r) for r in prev.values()) + "\n", encoding="utf-8")
    os.replace(tmp, mpath)

    counts = [p["lines"] for p in pages_out]
    check = [p for p in pages_out if p["status"] != "ok"]
    print(f"pages {len(pages_out)}, lines {len(lines_out)}; flagged {len(check)}")
    if counts:
        print(f"lines per page: min {min(counts)}, median {int(np.median(counts))}, max {max(counts)}")
    for p in check[:15]:
        print(f"  {p['page_id']}: {p['note']}")
    if len(check) > 15:
        print(f"  ... and {len(check) - 15} more in {mpath}")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
