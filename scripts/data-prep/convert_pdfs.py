#!/usr/bin/env python3
"""Convert the La Galigo manuscript PDFs and the Matthes dictionary PDF into
one image file per page, with systematic names and a manifest.

Design notes
- Manuscript PDFs (made by pdiiif) hold one JPEG per page after a cover page.
  The JPEG bytes are extracted as they are (no re-encoding), so the master is
  bit-identical to what Leiden served. Web and thumbnail copies are WebP.
- The dictionary PDF has no text layer and a layered scan format, so pages are
  rendered at a fixed DPI to grayscale and stored as lossless WebP.
- Nothing is skipped silently. A page that fails is recorded with status
  "failed" and a reason, the run continues, and the exit code is 1.
- Re-running is safe: finished pages are detected and not redone (--force
  overrides). Source PDFs are only read, never modified.

Output layout (under --out)
  manuscript/master/partNN/lgNN_PPPP.jpg     original JPEG, untouched
  manuscript/web/partNN/lgNN_PPPP.webp       long edge --web-edge, lossy
  manuscript/thumb/partNN/lgNN_PPPP.webp     long edge --thumb-edge, lossy
  dictionary/master/kb_PPPP.webp             rendered at --dict-dpi, lossless
  dictionary/thumb/kb_PPPP.webp              long edge --thumb-edge, lossy
  meta/partNN.cover.txt                      raw text of the PDF cover page
  manifest/pages.jsonl                       one JSON object per page
  manifest/sources.json                      expected vs produced counts
  logs/convert-YYYYmmdd-HHMMSS.log

PPPP for manuscripts is the page number inside the part, counted from 1 after
the cover page (PDF page 2 is page 0001). For the dictionary, PPPP is the PDF
page number; the printed page number is unknown until OCR.
"""
from __future__ import annotations

import argparse
import concurrent.futures as cf
import hashlib
import io
import json
import logging
import os
import sys
import time
import traceback
from pathlib import Path

import pymupdf
from PIL import Image

MS_PDF = "La Galigo - Part {n}.pdf"
DICT_PDF = "kamus-bugis-belanda.pdf"
MIN_PAGE_IMAGE_WIDTH = 1500  # smaller embedded images are logos or thumbnails

log = logging.getLogger("convert")

# One open document per worker process, to avoid reopening a 300 MB PDF per page.
_doc_cache: dict = {"path": None, "doc": None}


def _open(path: str):
    if _doc_cache["path"] != path:
        if _doc_cache["doc"] is not None:
            _doc_cache["doc"].close()
        _doc_cache["doc"] = pymupdf.open(path)
        _doc_cache["path"] = path
    return _doc_cache["doc"]


def _atomic_write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_bytes(data)
    os.replace(tmp, path)


def _webp_bytes(img: Image.Image, long_edge: int, quality: int, lossless: bool = False) -> bytes:
    w, h = img.size
    scale = long_edge / max(w, h)
    if scale < 1:
        img = img.resize((round(w * scale), round(h * scale)), Image.Resampling.LANCZOS)
    buf = io.BytesIO()
    if lossless:
        img.save(buf, "WEBP", lossless=True, quality=100, method=4)
    else:
        img.save(buf, "WEBP", quality=quality, method=4)
    return buf.getvalue()


def _done(*paths: Path) -> bool:
    return all(p.is_file() and p.stat().st_size > 0 for p in paths)


def convert_manuscript_page(t: dict) -> dict:
    out = Path(t["out"])
    part, pdf_page = t["part"], t["pdf_page"]
    page = pdf_page - 1
    pid = f"lg{part:02d}_{page:04d}"
    rel_dir = f"part{part:02d}"
    row = {
        "id": pid, "kind": "manuscript", "part": part, "page": page,
        "source_pdf": Path(t["pdf"]).name, "source_pdf_page": pdf_page,
        "status": "failed", "note": "",
    }
    try:
        notes = []
        doc = _open(t["pdf"])
        pg = doc[pdf_page - 1]
        imgs = pg.get_images(full=True)
        if not imgs:
            raise ValueError("no image on page")
        large = [i for i in imgs if i[2] >= MIN_PAGE_IMAGE_WIDTH]
        if not large:
            raise ValueError(f"largest embedded image is only {max(i[2] for i in imgs)} px wide")
        if len(large) > 1:
            notes.append(f"{len(large)} large images, took the largest")
        best = max(large, key=lambda i: i[2] * i[3])
        info = doc.extract_image(best[0])
        data, ext = info["image"], info["ext"]

        if ext in ("jpeg", "jpg"):
            master_ext, master_bytes = "jpg", data
        else:
            # Not a JPEG stream: decode and store as lossless PNG, and say so.
            buf = io.BytesIO()
            Image.open(io.BytesIO(data)).save(buf, "PNG")
            master_ext, master_bytes = "png", buf.getvalue()
            notes.append(f"source image was {ext}, master stored as png")

        master = out / "manuscript" / "master" / rel_dir / f"{pid}.{master_ext}"
        web = out / "manuscript" / "web" / rel_dir / f"{pid}.webp"
        thumb = out / "manuscript" / "thumb" / rel_dir / f"{pid}.webp"

        if t["force"] or not _done(master, web, thumb):
            _atomic_write(master, master_bytes)
            img = Image.open(io.BytesIO(master_bytes))
            img.load()
            if img.mode not in ("RGB", "L"):
                img = img.convert("RGB")
            _atomic_write(web, _webp_bytes(img, t["web_edge"], t["web_q"]))
            _atomic_write(thumb, _webp_bytes(img, t["thumb_edge"], t["thumb_q"]))
        else:
            master_bytes = master.read_bytes()

        with Image.open(io.BytesIO(master_bytes)) as im:
            width, height = im.size
        row.update(
            master=master.relative_to(out).as_posix(),
            web=web.relative_to(out).as_posix(),
            thumb=thumb.relative_to(out).as_posix(),
            width=width, height=height, master_bytes=len(master_bytes),
            sha256=hashlib.sha256(master_bytes).hexdigest(),
            status="ok", note="; ".join(notes),
        )
    except Exception as exc:  # recorded, not swallowed: the page is marked failed
        row["note"] = f"{type(exc).__name__}: {exc}"
        row["trace"] = traceback.format_exc(limit=3)
    return row


def convert_dictionary_page(t: dict) -> dict:
    out = Path(t["out"])
    pdf_page = t["pdf_page"]
    pid = f"kb_{pdf_page:04d}"
    row = {
        "id": pid, "kind": "dictionary", "part": 0, "page": pdf_page,
        "source_pdf": Path(t["pdf"]).name, "source_pdf_page": pdf_page,
        "status": "failed", "note": "",
    }
    try:
        master = out / "dictionary" / "master" / f"{pid}.webp"
        thumb = out / "dictionary" / "thumb" / f"{pid}.webp"
        doc = _open(t["pdf"])
        if t["force"] or not _done(master, thumb):
            pm = doc[pdf_page - 1].get_pixmap(dpi=t["dpi"], colorspace=pymupdf.csGRAY, alpha=False)
            if len(pm.samples) != pm.width * pm.height:
                raise ValueError("unexpected pixmap layout")
            img = Image.frombytes("L", (pm.width, pm.height), pm.samples)
            _atomic_write(master, _webp_bytes(img, 10**6, 100, lossless=True))
            _atomic_write(thumb, _webp_bytes(img, t["thumb_edge"], t["thumb_q"]))
        with Image.open(master) as im:
            width, height = im.size
        data = master.read_bytes()
        row.update(
            master=master.relative_to(out).as_posix(),
            web="", thumb=thumb.relative_to(out).as_posix(),
            width=width, height=height, master_bytes=len(data),
            sha256=hashlib.sha256(data).hexdigest(), status="ok",
            note=f"rendered at {t['dpi']} dpi grayscale",
        )
    except Exception as exc:
        row["note"] = f"{type(exc).__name__}: {exc}"
        row["trace"] = traceback.format_exc(limit=3)
    return row


def _run_task(t: dict) -> dict:
    return convert_manuscript_page(t) if t["kind"] == "manuscript" else convert_dictionary_page(t)


def parse_parts(spec: str) -> list[int]:
    parts: set[int] = set()
    for chunk in spec.split(","):
        chunk = chunk.strip()
        if "-" in chunk:
            a, b = chunk.split("-", 1)
            parts.update(range(int(a), int(b) + 1))
        elif chunk:
            parts.add(int(chunk))
    bad = [p for p in parts if not 1 <= p <= 12]
    if bad:
        raise SystemExit(f"parts out of range 1-12: {bad}")
    return sorted(parts)


def load_manifest(path: Path) -> dict[str, dict]:
    rows: dict[str, dict] = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                r = json.loads(line)
                rows[r["id"]] = r
    return rows


def verify(out: Path) -> int:
    rows = load_manifest(out / "manifest" / "pages.jsonl")
    if not rows:
        log.error("no manifest at %s", out / "manifest" / "pages.jsonl")
        return 1
    problems = 0
    for r in rows.values():
        if r["status"] != "ok":
            log.error("%s is marked failed: %s", r["id"], r["note"])
            problems += 1
            continue
        m = out / r["master"]
        if not m.is_file():
            log.error("%s master missing", r["id"])
            problems += 1
            continue
        if hashlib.sha256(m.read_bytes()).hexdigest() != r["sha256"]:
            log.error("%s master hash mismatch", r["id"])
            problems += 1
        for key in ("web", "thumb"):
            if r.get(key):
                p = out / r[key]
                if not (p.is_file() and p.stat().st_size > 0):
                    log.error("%s %s missing or empty", r["id"], key)
                    problems += 1
    log.info("verified %d rows, %d problems", len(rows), problems)
    return 1 if problems else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo")
    ap.add_argument("--out", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--parts", default="1-12", help="e.g. 1-12 or 2,5,7")
    ap.add_argument("--no-dict", action="store_true", help="skip the dictionary")
    ap.add_argument("--no-manuscript", action="store_true", help="skip the manuscripts")
    ap.add_argument("--limit", type=int, default=0, help="only the first N pages per source (testing)")
    ap.add_argument("--workers", type=int, default=max(1, (os.cpu_count() or 2) - 2))
    ap.add_argument("--web-edge", type=int, default=2048)
    ap.add_argument("--web-quality", type=int, default=82)
    ap.add_argument("--thumb-edge", type=int, default=480)
    ap.add_argument("--thumb-quality", type=int, default=75)
    ap.add_argument("--dict-dpi", type=int, default=300)
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--verify", action="store_true", help="check files against the manifest and exit")
    a = ap.parse_args()

    src, out = Path(a.src), Path(a.out)
    (out / "logs").mkdir(parents=True, exist_ok=True)
    logfile = out / "logs" / time.strftime("convert-%Y%m%d-%H%M%S.log")
    logging.basicConfig(
        level=logging.INFO, format="%(asctime)s %(levelname)s %(message)s",
        handlers=[logging.FileHandler(logfile, encoding="utf-8"), logging.StreamHandler(sys.stdout)],
    )
    if a.verify:
        return verify(out)

    common = dict(out=str(out), force=a.force, thumb_edge=a.thumb_edge, thumb_q=a.thumb_quality)
    tasks: list[dict] = []
    expected: dict[str, int] = {}

    if not a.no_manuscript:
        for n in parse_parts(a.parts):
            pdf = src / MS_PDF.format(n=n)
            if not pdf.is_file():
                log.error("missing source file: %s", pdf)
                return 1
            with pymupdf.open(pdf) as d:
                total = len(d)
                cover = d[0].get_text()
            (out / "meta").mkdir(parents=True, exist_ok=True)
            (out / "meta" / f"part{n:02d}.cover.txt").write_text(cover, encoding="utf-8")
            pages = total - 1  # page 1 is the cover
            use = min(pages, a.limit) if a.limit else pages
            expected[f"part{n:02d}"] = use
            for p in range(2, use + 2):
                tasks.append(dict(common, kind="manuscript", pdf=str(pdf), part=n, pdf_page=p,
                                  web_edge=a.web_edge, web_q=a.web_quality))

    if not a.no_dict:
        pdf = src / DICT_PDF
        if not pdf.is_file():
            log.error("missing source file: %s", pdf)
            return 1
        with pymupdf.open(pdf) as d:
            total = len(d)
        use = min(total, a.limit) if a.limit else total
        expected["dictionary"] = use
        for p in range(1, use + 1):
            tasks.append(dict(common, kind="dictionary", pdf=str(pdf), part=0, pdf_page=p, dpi=a.dict_dpi))

    log.info("tasks=%d workers=%d out=%s", len(tasks), a.workers, out)
    started = time.time()
    results: list[dict] = []
    with cf.ProcessPoolExecutor(max_workers=a.workers) as ex:
        for i, row in enumerate(ex.map(_run_task, tasks, chunksize=8), 1):
            results.append(row)
            if row["status"] != "ok":
                log.error("FAILED %s: %s", row["id"], row["note"])
            if i % 100 == 0 or i == len(tasks):
                log.info("%d/%d pages, %.0fs", i, len(tasks), time.time() - started)

    # Merge with any earlier manifest so partial runs never erase other rows.
    mpath = out / "manifest" / "pages.jsonl"
    merged = load_manifest(mpath)
    for r in results:
        merged[r["id"]] = r
    ordered = sorted(merged.values(), key=lambda r: (r["kind"], r["part"], r["page"]))
    mpath.parent.mkdir(parents=True, exist_ok=True)
    tmp = mpath.with_name(mpath.name + ".tmp")
    tmp.write_text("\n".join(json.dumps(r, ensure_ascii=True) for r in ordered) + "\n", encoding="utf-8")
    os.replace(tmp, mpath)

    summary = {}
    for key, exp in expected.items():
        kind, part = ("dictionary", 0) if key == "dictionary" else ("manuscript", int(key[4:]))
        rows = [r for r in results if r["kind"] == kind and r["part"] == part]
        ok = sum(1 for r in rows if r["status"] == "ok")
        summary[key] = {"expected": exp, "ok": ok, "failed": len(rows) - ok,
                        "complete": ok == exp and len(rows) == exp}
    (out / "manifest" / "sources.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")

    bad = [k for k, v in summary.items() if not v["complete"]]
    for k, v in summary.items():
        log.info("%s: %d/%d ok, %d failed", k, v["ok"], v["expected"], v["failed"])
    if bad:
        log.error("incomplete sources: %s (see log %s)", ", ".join(bad), logfile)
        return 1
    log.info("done in %.0fs, log at %s", time.time() - started, logfile)
    return 0


if __name__ == "__main__":
    sys.exit(main())
