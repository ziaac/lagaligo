#!/usr/bin/env python3
"""Read pages of a scanned book (no text layer) with a vision model, one page per call.

Built for the La Galigo volume that came as pictures only (lagaligo-iv-001-422.pdf). The
text is an Indonesian translation with Bugis words and names, so diacritics (for example
e with acute) and the line numbers must be kept exactly. The model is told to copy, not
to correct. Output is a raw reading, not a verified transcript.

Same safety habits as the dictionary reader: a cost guard (--max-usd) that counts hidden
reasoning tokens, retry on transient errors, resumable output, the key is never printed.

Usage
  python ocr_book_pages.py --pdf E:\\pre-project\\lagaligo\\buku-indo\\lagaligo-iv-001-422.pdf \\
      --pages 20,100,200,300,400 --label iv-test --model google:gemini@4-hydrogen \\
      --price-in 1.5 --price-out 10 --reasoning-effort low --max-usd 1
Output: <out>/<label>/pages.jsonl (one row per page), pages/<NNNN>.txt, run.log
"""
from __future__ import annotations

import argparse
import concurrent.futures as cf
import io
import json
import sys
import threading
from pathlib import Path

import pymupdf
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "dictionary-extract"))
from extract_columns import PROVIDERS, ApiError, call_model, log, parse_pages, read_key  # noqa: E402

PROMPT = (
    "This is one scanned page of a printed book: an Indonesian translation of the Bugis epic La Galigo. "
    "Copy all the text on the page exactly as printed, in reading order, keeping line breaks. "
    "Keep every diacritic exactly (for example e with acute accent, and the apostrophe or q used for the glottal stop). "
    "Keep line numbers and page numbers where they appear. Do not correct spelling, do not translate, "
    "do not add comments. If a word is unreadable, write [?] in its place. "
    "If the page has no text, answer exactly: [EMPTY]. Reply with the page text only."
)


def render(doc: pymupdf.Document, index: int, dpi: int) -> bytes:
    pix = doc[index].get_pixmap(dpi=dpi, colorspace=pymupdf.csGRAY)
    img = Image.frombytes("L", (pix.width, pix.height), pix.samples)
    buf = io.BytesIO()
    img.save(buf, "PNG")
    return buf.getvalue()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pdf", required=True)
    ap.add_argument("--pages", required=True, help="1-based, like 1-10,20 (PDF page numbers)")
    ap.add_argument("--out", default=r"E:\pre-project\lagaligo-processed\books")
    ap.add_argument("--label", required=True)
    ap.add_argument("--provider", choices=list(PROVIDERS), default="runware")
    ap.add_argument("--api", choices=["openai", "anthropic"], default="openai")
    ap.add_argument("--model", required=True)
    ap.add_argument("--dpi", type=int, default=150)
    ap.add_argument("--price-in", type=float, required=True, help="USD per 1M input tokens")
    ap.add_argument("--price-out", type=float, required=True, help="USD per 1M output tokens")
    ap.add_argument("--max-usd", type=float, default=1.0)
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--max-tokens", type=int, default=8192)
    ap.add_argument("--token-param", default="max_tokens", choices=["max_tokens", "max_completion_tokens"])
    ap.add_argument("--reasoning-effort", choices=["minimal", "low", "medium", "high"], default=None)
    ap.add_argument("--temperature", type=float, default=None)
    ap.add_argument("--timeout", type=int, default=240)
    ap.add_argument("--key-file")
    a = ap.parse_args()
    a.base = PROVIDERS[a.provider]["base"]

    out = Path(a.out) / a.label
    (out / "pages").mkdir(parents=True, exist_ok=True)
    rows_path = out / "pages.jsonl"
    done = set()
    if rows_path.is_file():
        for line in rows_path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                r = json.loads(line)
                if r["status"] == "ok":
                    done.add(r["page"])
    todo = [p for p in parse_pages(a.pages) if p not in done]
    key = read_key(Path(a.key_file) if a.key_file else PROVIDERS[a.provider]["key_file"])
    doc = pymupdf.open(a.pdf)
    todo = [p for p in todo if 1 <= p <= doc.page_count]
    fh = open(out / "run.log", "a", encoding="utf-8")
    log(f"{len(todo)} pages to do, {len(done)} already done, model {a.model}, cap ${a.max_usd}", fh)

    lock = threading.Lock()
    spent = [0.0]
    stop = threading.Event()
    counts = {"ok": 0, "failed": 0}

    def work(page: int) -> None:
        if stop.is_set():
            return
        png = render(doc, page - 1, a.dpi)
        row = {"page": page, "pdf": Path(a.pdf).name, "model": a.model, "dpi": a.dpi}
        try:
            text, usage = call_model(a, key, png, fh, PROMPT)
            cost = (usage["in"] * a.price_in + usage["out"] * a.price_out) / 1e6
            ok = bool(text.strip())
            row.update(status="ok" if ok else "failed", chars=len(text), tokens_in=usage["in"],
                       tokens_out=usage["out"], cost=round(cost, 5), issues=[] if ok else ["empty reply"])
            if ok:
                (out / "pages" / f"{page:04d}.txt").write_text(text, encoding="utf-8")
        except ApiError as e:
            cost = 0.0
            row.update(status="failed", issues=[str(e)[:200]], cost=0.0)
            if e.code in (401, 402, 403):
                stop.set()
        with lock:
            spent[0] += cost
            counts[row["status"]] += 1
            with rows_path.open("a", encoding="utf-8") as f:
                f.write(json.dumps(row, ensure_ascii=False) + "\n")
            log(f"page {page} {row['status']} spent ${spent[0]:.3f}"
                + (f" issues {row['issues']}" if row["issues"] else ""), fh)
            if spent[0] >= a.max_usd:
                log(f"cost cap ${a.max_usd} reached, stopping", fh)
                stop.set()

    with cf.ThreadPoolExecutor(max_workers=a.workers) as ex:
        list(ex.map(work, todo))
    log(f"finished: ok {counts['ok']}, failed {counts['failed']}, spent ${spent[0]:.3f}", fh)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
