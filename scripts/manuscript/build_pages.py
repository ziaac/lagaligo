#!/usr/bin/env python3
"""Build manuscript page files for many pages of one volume of NBG-Boeg 188.

For each manuscript page n of the volume this script does what edition_page.py, build_page_json.py and
edition_verses.py do for page 1, in one pass:
  1. the edition's Bugis text between the markers [n] and [n+1], and its Indonesian translation;
  2. the syllable stream of that text cut into the manuscript lines in proportion to the ink width of
     each line (line boxes from manifest/lines.jsonl, made by scripts/data-prep/segment_lines.py);
  3. resources/manuscript/vol<v>/page-NNN.json (format version 2), page-NNN.verses.json and the image.

Scan file for page n: lg<vv>_<n + offset>. For volume 1 the offset is 8: the pencil page numbers on
scans lg01_0012, 0109, 0159 and 0191 read 4, 101, 151 and 183.

Pages listed in --checked get the master JPEG and review.checked = true (a person compared the line
boxes and the line text with the scan). Other pages get the smaller web image (WebP, 2048 px high),
boxes scaled to it, and review.checked = false.

A page fails (and is written to index.json with the reason, without text) when the segmenter flagged
it, when the Bugis and translation verse counts differ, or when a marker is missing.

Usage
  python -I build_pages.py --volume 1 --pages 1-184 --checked 1-10
"""
from __future__ import annotations

import argparse
import json
import re
import shutil
import sys
from pathlib import Path

import numpy as np
import pymupdf
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from edition_page import BOOKS, LINES, syllables  # noqa: E402
from build_page_json import fit_line, ink_x  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
PROC = Path(r"E:\pre-project\lagaligo-processed")
OFFSET = {1: 8}
HANDLE = {1: "https://hdl.handle.net/1887.1/item:29355"}
CITATION = ("La Galigo menurut naskah NBG 188, jilid {v}, ed. 2. Transcription draft and translation Muhammad "
            "Salim, editor Fachruddin Ambo Enre. Jakarta: Yayasan Pustaka Obor Indonesia, KITLV-Jakarta, 2017, "
            "pp. {pp}")
TODAY = "2026-12-02"


class Fail(Exception):
    pass


def span(spec: str) -> list[int]:
    out: set[int] = set()
    for chunk in filter(None, spec.split(",")):
        s = chunk.strip().split("-")
        out.update(range(int(s[0]), int(s[-1]) + 1))
    return sorted(out)


def skip_line(s: str, vol_roman: str) -> bool:
    return (not s or re.fullmatch(r"\d+", s) is not None or s.startswith(f"La Galigo {vol_roman}")
            or re.match(r"\d+/\d+/\d{4}", s) is not None or s == "LA GALIGO" or s.isupper())


def between(doc, first: int, n: int) -> tuple[str, list[int]]:
    """Text of every second PDF page from `first` until the marker [n+1] appears; also the printed page
    numbers of the PDF pages used."""
    text, printed = "", []
    for i in range(first, min(first + 14, len(doc)), 2):
        t = doc[i].get_text()
        text += t + "\n"
        head = t.strip().splitlines()[0].strip() if t.strip() else ""
        if head.isdigit():
            printed.append(int(head))
        if f"[{n + 1}]" in t:
            return text, printed
    raise Fail(f"marker [{n + 1}] not found")


def verses_of(text: str, n: int, vol_roman: str) -> tuple[str | None, list[str]]:
    a, b = text.index(f"[{n}]"), text.index(f"[{n + 1}]")
    before = [h.strip() for h in text[:a].splitlines() if h.strip()]
    # a title belongs to this page only when it is the last line right before the marker
    title = before[-1] if before and before[-1].isupper() and len(before[-1]) > 10 \
        and before[-1] != "LA GALIGO" and not before[-1].startswith(f"La Galigo") else None
    verses = [l.strip() for l in text[a + len(f"[{n}]"):b].splitlines() if not skip_line(l.strip(), vol_roman)]
    return title, verses


def edition(volume: int, n: int) -> dict:
    doc = pymupdf.open(BOOKS[volume])
    roman = {1: "I", 2: "II"}[volume]
    pages = [i for i in range(len(doc)) if f"[{n}]" in doc[i].get_text()]
    if len(pages) < 2:
        raise Fail(f"marker [{n}] found on {len(pages)} PDF pages, expected 2 (Bugis and translation)")
    b_text, b_pp = between(doc, pages[0], n)
    t_text, t_pp = between(doc, pages[1], n)
    b_title, b_verses = verses_of(b_text, n, roman)
    t_title, t_verses = verses_of(t_text, n, roman)
    if abs(len(b_verses) - len(t_verses)) == 1:
        longer = b_verses if len(b_verses) > len(t_verses) else t_verses
        # a long verse that the book wrapped: no closing punctuation, next line starts in lower case
        cand = [i for i in range(1, len(longer)) if len(longer[i - 1]) >= 50
                and not re.search(r"[,.;:?!”\"]$", longer[i - 1]) and longer[i][:1].islower()]
        if len(cand) == 1:
            i = cand[0]
            longer[i - 1:i + 1] = [longer[i - 1] + " " + longer[i]]
    if len(b_verses) != len(t_verses):
        raise Fail(f"verse counts differ: Bugis {len(b_verses)}, translation {len(t_verses)}")
    if (b_title is None) != (t_title is None):
        raise Fail("title found on one side only")
    pp = sorted(set(b_pp + t_pp))
    return {"title": b_title, "title_id": t_title, "bugis": b_verses, "id": t_verses,
            "pp": f"{pp[0]}-{pp[-1]}" if pp else "?"}


def line_boxes(page_id: str) -> tuple[dict, list[list[int]]]:
    page, boxes = None, {}
    for l in (PROC / "manifest" / "lines.jsonl").read_text(encoding="utf-8").splitlines():
        r = json.loads(l)
        if r.get("page_id") != page_id:
            continue
        if r["kind"] == "page":
            page = r
        else:
            boxes[r["line_no"]] = r["box"]
    if page is None:
        raise Fail("page not segmented")
    if page["status"] != "ok" and "uneven" not in page["note"]:
        raise Fail(f"segmenter: {page['note']}")
    return page, [boxes[k] for k in sorted(boxes)]


def build(volume: int, n: int, checked: bool, out_dir: Path) -> dict:
    page_id = f"lg{volume:02d}_{n + OFFSET[volume]:04d}"
    ed = edition(volume, n)
    seg_page, raw = line_boxes(page_id)
    master = PROC / "manuscript" / "master" / f"part{volume:02d}" / f"{page_id}.jpg"
    img = Image.open(master)
    W, H = img.size
    fitted = [fit_line(img, b) for b in raw]
    # marginal notes in black ink can pull a box sideways: keep each edge near the page's median edge
    tol = int(0.025 * W)
    ml = int(np.median([b[0] for b in fitted]))
    mr = int(np.median([b[2] for b in fitted]))
    fitted = [[max(b[0], ml - tol), b[1], min(b[2], mr + tol), b[3]] for b in fitted]
    # a box much taller than a line holds two lines that the segmenter merged: split it evenly
    mh = float(np.median([b[3] - b[1] for b in fitted]))
    split = []
    for b in fitted:
        k = round((b[3] - b[1]) / mh)
        if (b[3] - b[1]) > 1.6 * mh and k >= 2:
            step = (b[3] - b[1]) / k
            split += [[b[0], round(b[1] + i * step), b[2], round(b[1] + (i + 1) * step)] for i in range(k)]
        else:
            split.append(b)
    fitted = split
    has_title = ed["title"] is not None
    title_box, body_boxes = (fitted[0], fitted[1:]) if has_title else (None, fitted)

    # syllable stream of the body verses
    stream, per_verse, wn = [], [], 0
    for v in ed["bugis"]:
        c = 0
        for w in re.findall(r"[A-Za-zÀ-ÿ'-]+", v):
            for part in w.split("-"):
                syl = syllables(part)
                for ls, lt in syl:
                    stream.append((wn, part, ls, lt, len(syl)))
                c += len(syl)
                wn += 1
        per_verse.append(c)
    widths = []
    for b in body_boxes:
        x0, x1 = ink_x(img, b)
        widths.append(max(1, x1 - x0))
    total_w = sum(widths)
    cuts, acc = [0], 0
    for w in widths:
        acc += w
        cuts.append(round(len(stream) * acc / total_w))

    def words_for(box, pieces, number):
        ix0, ix1 = ink_x(img, box)
        x0, y0, x1, y1 = box
        total = sum(p["syllables"] for p in pieces) or 1
        cur, words = 0, []
        for k, p in enumerate(pieces, 1):
            wx0 = ix0 + (ix1 - ix0) * cur / total
            wx1 = ix0 + (ix1 - ix0) * (cur + p["syllables"]) / total
            cur += p["syllables"]
            w = {"id": f"l{number:02d}w{k:02d}", "lontara": p["lontara"] or None,
                 "box": [round(wx0, 1), y0, round(max(1.0, wx1 - wx0), 1), y1 - y0],
                 "legibility": "uncertain" if p["split"] else "clear",
                 "edition_latin": p["word"], "box_approximate": True}
            if p["split"]:
                w["split"] = p["split"]
                w["note"] = "word split across lines; boundary estimated"
            if not p["lontara"]:
                w["legibility"] = "unreadable"
            words.append(w)
        return {"id": f"l{number:02d}", "number": number, "box": [x0, y0, x1 - x0, y1 - y0], "words": words}

    lines, line_ranges = [], {}
    number = 0
    if has_title:
        number = 1
        pieces = [{"word": t, "lontara": "".join(lt for _, lt in syllables(t)), "syllables": len(syllables(t)),
                   "split": None} for t in ed["title"].split()]
        lines.append(words_for(title_box, pieces, number))
    for k, box in enumerate(body_boxes):
        number += 1
        seg = stream[cuts[k]:cuts[k + 1]]
        line_ranges[number] = (cuts[k], cuts[k + 1])
        groups: dict[int, list] = {}
        first_n = seg[0][0] if seg else None
        for wnum, word, ls, lt, total in seg:
            g = groups.setdefault(wnum, [word, 0, total, ""])
            g[1] += 1
            g[3] += lt
        pieces = [{"word": word, "lontara": lont, "syllables": cnt,
                   "split": None if cnt == total else "end" if wnum == first_n else "start"}
                  for wnum, (word, cnt, total, lont) in groups.items()]
        lines.append(words_for(box, pieces, number))

    verses, acc = [], 0
    for k, (bv, tv, c) in enumerate(zip(ed["bugis"], ed["id"], per_verse), 1):
        s0, s1 = acc, acc + c
        acc += c
        verses.append({"n": k, "bugis": bv, "id": tv,
                       "lines": [ln for ln, (l0, l1) in line_ranges.items() if s0 < l1 and l0 < s1]})

    # image: master JPEG for checked pages, web WebP otherwise (boxes scaled to it)
    name = f"page-{n:03d}"
    if checked:
        image_file, iw, ih = f"{name}.jpg", W, H
        shutil.copyfile(master, out_dir / image_file)
    else:
        web = PROC / "manuscript" / "web" / f"part{volume:02d}" / f"{page_id}.webp"
        image_file = f"{name}.webp"
        shutil.copyfile(web, out_dir / image_file)
        iw, ih = Image.open(web).size
        s = iw / W

        def sc(b):
            return [round(b[0] * s, 1), round(b[1] * s, 1), round(b[2] * s, 1), round(b[3] * s, 1)]
        for ln in lines:
            ln["box"] = sc(ln["box"])
            for w in ln["words"]:
                w["box"] = sc(w["box"])

    text_source = {"citation": CITATION.format(v=volume, pp=ed["pp"]), "url": "https://oxis.org/",
                   "licence": "CC BY-NC 4.0 as stated by oxis.org"}
    pid = f"nbg188-part{volume}-p{n:03d}"
    page = {
        "format_version": 2,
        "page_id": pid,
        "source": {"manuscript": "NBG-Boeg 188", "holder": "Leiden University Libraries",
                   "folio": f"Vol. {volume}, scan {n + OFFSET[volume] + 1} (pencil page number {n})",
                   "url": HANDLE[volume], "rights": "public domain as stated by the holder at download",
                   "retrieved_on": "2026-11-25"},
        "image": {"file": image_file, "width": iw, "height": ih,
                  "alt": {"en": f"Scan of page {n} of La Galigo, NBG-Boeg 188, volume {volume}",
                          "id": f"Pindaian halaman {n} La Galigo, NBG-Boeg 188, jilid {volume}"}},
        "transcription": {
            "status": "edition_aligned", "produced_by": "scripts/manuscript/build_pages.py",
            "produced_on": TODAY, "reviewed_by": None, "reviewed_on": None,
            "method": f"Edition Latin text of manuscript page [{n}] cut into lines in proportion to ink width; "
                      "Lontara derived from the Latin by rule; word boxes are shares of the line"},
        "review": {"checked": checked,
                   "meaning": "A person compared the line boxes and the text of each line with the scan. "
                              "Not a reading by a Lontara reader." if checked else
                              "Made by script. Line boxes and line text have not been compared with the scan."},
        "text_source": text_source,
        "lines": lines,
    }
    verses_doc = {
        "format_version": 1, "page_id": pid,
        "title": {"line": 1, "bugis": ed["title"], "id": ed["title_id"]} if has_title else None,
        "verses": verses,
        "method": "Verse k of the Indonesian translation pairs with verse k of the Bugis text (same order in the "
                  "edition). Verses are placed on manuscript lines by the syllable stream used for the line text, "
                  "so a verse at a line boundary can be listed on both lines.",
        "text_source": text_source,
    }
    for doc, suffix in ((page, ".json"), (verses_doc, ".verses.json")):
        (out_dir / f"{name}{suffix}").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n",
                                                 encoding="utf-8", newline="\n")
    return {"n": n, "page_id": pid, "file": f"{name}.json", "verses_file": f"{name}.verses.json",
            "image": image_file, "checked": checked, "lines": len(lines), "verses": len(verses),
            "syllables": len(stream), "syllables_per_line": round(len(stream) / max(1, len(body_boxes)), 1),
            **({"segmenter_note": seg_page["note"]} if seg_page["note"] else {})}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--volume", type=int, default=1)
    ap.add_argument("--pages", default="1-184")
    ap.add_argument("--checked", default="1-10")
    a = ap.parse_args()
    out_dir = ROOT / "resources" / "manuscript" / f"vol{a.volume}"
    out_dir.mkdir(parents=True, exist_ok=True)
    checked = set(span(a.checked))
    rows = []
    for n in span(a.pages):
        try:
            rows.append({"status": "ok", **build(a.volume, n, n in checked, out_dir)})
        except Fail as e:
            image = None
            page_id = f"lg{a.volume:02d}_{n + OFFSET[a.volume]:04d}"
            web = PROC / "manuscript" / "web" / f"part{a.volume:02d}" / f"{page_id}.webp"
            if web.is_file():
                image = f"page-{n:03d}.webp"
                shutil.copyfile(web, out_dir / image)
            rows.append({"status": "no_text", "n": n, "page_id": f"nbg188-part{a.volume}-p{n:03d}",
                         "image": image, "checked": False, "reason": str(e)})
            print(f"[{n}] no text: {e}")
    # flag pages whose syllables per line are far from the volume median (a missed or merged line,
    # or a wrong scan) so they are checked first
    spl = [r["syllables_per_line"] for r in rows if r["status"] == "ok"]
    med = float(np.median(spl)) if spl else 0
    for r in rows:
        if r["status"] == "ok" and med and abs(r["syllables_per_line"] - med) > 0.2 * med:
            r["warning"] = f"{r['syllables_per_line']} syllables per line, volume median {med}"
        if r.get("segmenter_note"):
            r["warning"] = "; ".join(filter(None, [r.get("warning"), r.pop("segmenter_note")]))
    index = {"format_version": 1, "volume": a.volume, "manuscript": "NBG-Boeg 188",
             "scan_offset": OFFSET[a.volume], "produced_by": "scripts/manuscript/build_pages.py",
             "produced_on": TODAY, "pages": rows}
    (out_dir / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=1) + "\n",
                                        encoding="utf-8", newline="\n")
    ok = sum(r["status"] == "ok" for r in rows)
    warn = [r for r in rows if r.get("warning")]
    print(f"pages {len(rows)}: text {ok}, no text {len(rows) - ok}, warnings {len(warn)}; median {med} syll/line")
    for r in warn[:20]:
        print(f"  [{r['n']}] {r['warning']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
