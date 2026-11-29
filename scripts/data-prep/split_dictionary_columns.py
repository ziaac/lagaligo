#!/usr/bin/env python3
"""Cut every dictionary page image into a header strip and two column images.

A page has two text columns separated by a long vertical rule. The rule is found as
the longest continuous dark vertical run near the page centre. Its top and bottom
give the vertical extent of the text body, and its x position splits the columns.
The right column is cut with the same width as the left one, so the dark scan
border that some pages have along the right edge is left out.

Input : <src>/dictionary/master/kb_XXXX.webp   (made by convert_pdfs.py)
Output: <src>/dictionary/columns/kb_XXXX_L.webp, _R.webp, _hdr.webp   (lossless gray)
        <src>/manifest/dictionary_columns.jsonl   one row per page

A page with no rule (a title page, a blank page) is not guessed at. It is recorded
with status "no_rule" and nothing is cut for it.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

import numpy as np
from PIL import Image

DARK = 140          # gray level below which a pixel counts as ink
RULE_DARK = 190     # the rule is thin and gray, so a looser level is used for it
RULE_GAP = 80       # the rule is dashed: gaps shorter than this (px at 300 dpi) do not break it
MIN_RULE_FRAC = 0.40  # a rule spanning this share of the page height is accepted on length alone
# A rule broken into dashes is accepted when it is distinct, not too short, and near the centre.
MIN_STRENGTH, MIN_SPAN, MIN_X_FRAC, MAX_X_FRAC = 0.35, 0.15, 0.38, 0.58


def longest_run(col: np.ndarray, gap: int) -> tuple[int, int, int]:
    """Longest run of True in a 1-D bool array, bridging gaps shorter than `gap`."""
    if not col.any():
        return 0, 0, 0
    idx = np.flatnonzero(col)
    breaks = np.flatnonzero(np.diff(idx) > gap)
    starts = np.concatenate(([idx[0]], idx[breaks + 1]))
    ends = np.concatenate((idx[breaks], [idx[-1]]))
    k = int(np.argmax(ends - starts))
    return int(ends[k] - starts[k] + 1), int(starts[k]), int(ends[k] + 1)


def analyze(a: np.ndarray, manual: dict | None = None) -> dict:
    """manual (optional): {"rule_x": int, "right_x1": int} set by hand for a page the
    detector cannot handle. It replaces the detected rule position and says so."""
    h, w = a.shape
    dark = a < DARK
    # 1. The rule is a thin dashed line, so look for a narrow band that is much darker
    #    than the strips just beside it, over the page body.
    x0, x1 = int(0.30 * w), int(0.70 * w)
    body = (a[int(0.12 * h): int(0.92 * h), :] < RULE_DARK).sum(axis=0).astype(float)
    s5 = np.convolve(body, np.ones(5), mode="same")
    prom = np.full(w, -1e9)
    for x in range(x0, x1):
        left = s5[x - 40: x - 12].mean()
        right = s5[x + 12: x + 40].mean()
        prom[x] = s5[x] - max(left, right)
    rule_x = int(manual["rule_x"]) if manual and "rule_x" in manual else int(np.argmax(prom))
    # 2. Its vertical extent: rows with ink inside the 7 px band, bridging large gaps.
    band = (a[:, max(rule_x - 3, 0): rule_x + 4] < RULE_DARK).any(axis=1)
    best, _, _ = longest_run(band, RULE_GAP)
    # How much darker the rule is than its surroundings, relative to the page's densest
    # column. A real rule scores well above 1 on most pages; a page with no rule scores low.
    strength = float(prom[rule_x] / max(body.max(), 1.0))
    span = best / h
    long_rule = span >= MIN_RULE_FRAC
    dashed_rule = (strength >= MIN_STRENGTH and span >= MIN_SPAN
                   and MIN_X_FRAC <= rule_x / w <= MAX_X_FRAC)
    if not (long_rule or dashed_rule or manual):
        return {"status": "no_rule", "strength": round(strength, 3),
                "note": f"rule candidate at x={rule_x}: span {span:.2f}, strength {strength:.2f}, position {rule_x / w:.2f}"}
    # The rule is often broken near the top, so its ends are not used for the vertical
    # extent. The columns are cut from a fixed band instead, and the model that reads
    # them ignores the page header and any ornament.
    top, bottom = int(0.045 * h), int(0.975 * h)

    body = dark[int(0.15 * h): int(0.92 * h), : max(rule_x - 15, 1)]
    proj = body.sum(axis=0)
    ink = np.flatnonzero(proj >= 3)
    if not len(ink):
        return {"status": "no_text", "note": "no ink left of the rule"}
    left = int(ink[0])
    width = rule_x - left
    note = []
    if left < 0.03 * w:
        note.append("left margin very small, check for a scan border")
    weak = bool(manual) or (not long_rule) or strength < 0.9
    if manual:
        note.append("rule position set by hand")
    elif weak:
        note.append(f"weak rule (strength {strength:.2f}, span {span:.2f}), check the split in the review sheet")
    gap = 10
    r0 = min(rule_x + gap, w - 1)
    r1 = min(int(manual["right_x1"]), w) if manual and "right_x1" in manual else min(r0 + width, w)
    return {"status": "ok", "rule_x": rule_x, "strength": round(strength, 3), "span": round(span, 3),
            "weak": weak, "top": top, "bottom": bottom,
            "left_col": [left, rule_x - gap, top, bottom], "right_col": [r0, r1, top, bottom],
            "header": [int(0.25 * w), int(0.75 * w), int(0.03 * h), int(0.16 * h)],
            "note": "; ".join(note)}


def save_lossless(img: Image.Image, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    img.save(tmp, "WEBP", lossless=True, quality=100, method=4)
    os.replace(tmp, path)


def parse_pages(spec: str, total: int) -> list[int]:
    pages: set[int] = set()
    for chunk in spec.split(","):
        if "-" in chunk:
            a, b = chunk.split("-", 1)
            pages.update(range(int(a), int(b) + 1))
        elif chunk.strip():
            pages.add(int(chunk))
    return sorted(p for p in pages if 1 <= p <= total)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--pages", default="2-208",
                    help="default: the two-column Dutch to Bugis wordlist. Page 1 is the title page, 209 onward are "
                         "plate explanations (partly full width), an index, and corrections")
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--review", action="store_true",
                    help="write dictionary/columns_review.jpg: thumbnails of weak splits with the cut lines drawn")
    a = ap.parse_args()
    src = Path(a.src)
    mdir = src / "dictionary" / "master"
    if not mdir.is_dir():
        raise SystemExit(f"no dictionary masters at {mdir}; run convert_pdfs.py first")

    manual_file = Path(__file__).with_name("dictionary_manual_rules.json")
    manual_rules = json.loads(manual_file.read_text(encoding="utf-8")) if manual_file.is_file() else {}
    rows, missing = [], []
    for p in parse_pages(a.pages, 268):
        pid = f"kb_{p:04d}"
        m = mdir / f"{pid}.webp"
        if not m.is_file():
            missing.append(pid)
            continue
        outs = {s: src / "dictionary" / "columns" / f"{pid}_{s}.webp" for s in ("L", "R", "hdr")}
        img = Image.open(m).convert("L")
        res = analyze(np.asarray(img), manual_rules.get(str(p)))
        row = {"id": pid, "page": p, **res}
        if res["status"] == "ok":
            for side, key in (("L", "left_col"), ("R", "right_col")):
                x0, x1, y0, y1 = res[key]
                if a.force or not outs[side].is_file():
                    save_lossless(img.crop((x0, y0, x1, y1)), outs[side])
            x0, x1, y0, y1 = res["header"]
            if a.force or not outs["hdr"].is_file():
                save_lossless(img.crop((x0, y0, x1, y1)), outs["hdr"])
            row["files"] = {s: o.relative_to(src).as_posix() for s, o in outs.items()}
        rows.append(row)

    if a.review:
        weak_rows = [r for r in rows if r["status"] == "ok" and r.get("weak")]
        cols, tw = 10, 220
        if weak_rows:
            th = int(tw * 1.41)
            sheet = Image.new("RGB", (cols * tw, -(-len(weak_rows) // cols) * th), (255, 255, 255))
            from PIL import ImageDraw
            for i, r in enumerate(weak_rows):
                im = Image.open(mdir / f"{r['id']}.webp").convert("RGB")
                k = tw / im.width
                t = im.resize((tw, int(im.height * k)))
                d = ImageDraw.Draw(t)
                for (x0, x1, y0, y1), colr in ((r["left_col"], (220, 40, 40)), (r["right_col"], (40, 90, 220))):
                    d.rectangle([x0 * k, y0 * k, x1 * k, y1 * k], outline=colr, width=2)
                d.text((4, 2), str(r["page"]), fill=(0, 140, 0))
                sheet.paste(t, ((i % cols) * tw, (i // cols) * th))
            p = src / "dictionary" / "columns_review.jpg"
            sheet.save(p, quality=80)
            print(f"review sheet with {len(weak_rows)} weak pages: {p}")

    mpath = src / "manifest" / "dictionary_columns.jsonl"
    mpath.parent.mkdir(parents=True, exist_ok=True)
    # Merge with an earlier manifest so a partial run never erases other pages.
    merged = {}
    if mpath.is_file():
        for line in mpath.read_text(encoding="utf-8").splitlines():
            if line.strip():
                r = json.loads(line)
                merged[r["id"]] = r
    for r in rows:
        merged[r["id"]] = r
    ordered = [merged[k] for k in sorted(merged)]
    tmp = mpath.with_name(mpath.name + ".tmp")
    tmp.write_text("\n".join(json.dumps(r) for r in ordered) + "\n", encoding="utf-8")
    os.replace(tmp, mpath)

    ok = [r for r in rows if r["status"] == "ok"]
    bad = [r for r in rows if r["status"] != "ok"]
    flagged = [r["id"] for r in ok if r.get("note")]
    print(f"pages {len(rows)}: ok {len(ok)}, not cut {len(bad)}, missing masters {len(missing)}")
    for r in bad:
        print(f"  {r['id']}: {r['status']} ({r['note']})")
    if flagged:
        print(f"  with notes: {', '.join(flagged)}")
    if missing:
        print(f"  missing: {', '.join(missing[:10])}{' ...' if len(missing) > 10 else ''}")
    return 1 if (bad or missing) else 0


if __name__ == "__main__":
    sys.exit(main())
