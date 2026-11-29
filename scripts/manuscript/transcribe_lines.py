#!/usr/bin/env python3
"""Draft reading of manuscript line images with a vision model (test tool).

One call per line image (made by data-prep/segment_lines.py). The model is asked to copy the
Lontara it sees as Unicode (U+1A00 to U+1A1F). The output is a model draft, not a transcript:
two models agreeing does not make a reading correct. Cost guard and key handling are those of
the dictionary reader; the key is never printed.

Usage
  python transcribe_lines.py --page lg01_0009 --label hydrogen --model google:gemini@4-hydrogen \
      --price-in 1.5 --price-out 10 --reasoning-effort low --max-usd 0.5
Output: <out>/<page>/<label>.jsonl (one row per line)
"""
from __future__ import annotations

import argparse
import concurrent.futures as cf
import io
import json
import re
import sys
import threading
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "dictionary-extract"))
from extract_columns import PROVIDERS, ApiError, call_model, log, read_key  # noqa: E402

LINES = Path(r"E:\pre-project\lagaligo-processed\lines")
PROMPT = (
    "This image is one line of handwriting in the Lontara (Buginese) script from an 18th to 19th "
    "century manuscript. Copy exactly the Lontara letters you see on the line, from left to right, "
    "as Unicode characters in the block U+1A00 to U+1A1F (vowel signs are separate characters after "
    "the consonant). Ignore pencil notes in other scripts, stray marks and page edges. Write a "
    "question mark in place of any sign you cannot read. Do not add spaces, Latin letters, "
    "translation or comments. Reply with the line only."
)
LONTARA = re.compile(r"[\u1A00-\u1A1F]")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--page", required=True, help="like lg01_0009")
    ap.add_argument("--label", required=True)
    ap.add_argument("--lines", default=None, help="only these line numbers, like 1-5 (testing)")
    ap.add_argument("--out", default=r"E:\pre-project\lagaligo-processed\manuscript-draft")
    ap.add_argument("--provider", choices=list(PROVIDERS), default="runware")
    ap.add_argument("--api", choices=["openai", "anthropic"], default="openai")
    ap.add_argument("--model", required=True)
    ap.add_argument("--price-in", type=float, required=True)
    ap.add_argument("--price-out", type=float, required=True)
    ap.add_argument("--max-usd", type=float, default=0.5)
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--max-tokens", type=int, default=1024)
    ap.add_argument("--token-param", default="max_tokens", choices=["max_tokens", "max_completion_tokens"])
    ap.add_argument("--reasoning-effort", choices=["minimal", "low", "medium", "high"], default=None)
    ap.add_argument("--temperature", type=float, default=None)
    ap.add_argument("--timeout", type=int, default=180)
    a = ap.parse_args()
    a.base = PROVIDERS[a.provider]["base"]
    part = "part" + a.page[2:4]
    files = sorted((LINES / part).glob(f"{a.page}_L*.webp"))
    if a.lines:
        lo, _, hi = a.lines.partition("-")
        want = set(range(int(lo), int(hi or lo) + 1))
        files = [f for f in files if int(f.stem.rsplit("L", 1)[1]) in want]
    out = Path(a.out) / a.page
    out.mkdir(parents=True, exist_ok=True)
    rows_path = out / f"{a.label}.jsonl"
    done = {}
    if rows_path.is_file():
        for l in rows_path.read_text(encoding="utf-8").splitlines():
            if l.strip():
                r = json.loads(l)
                if r["status"] == "ok":
                    done[r["line"]] = r
    key = read_key(PROVIDERS[a.provider]["key_file"])
    fh = open(out / f"{a.label}.log", "a", encoding="utf-8")
    todo = [f for f in files if int(f.stem.rsplit("L", 1)[1]) not in done]
    log(f"{len(todo)} lines to do, {len(done)} done, model {a.model}, cap ${a.max_usd}", fh)
    lock, spent, stop = threading.Lock(), [0.0], threading.Event()

    def work(f: Path) -> None:
        if stop.is_set():
            return
        n = int(f.stem.rsplit("L", 1)[1])
        buf = io.BytesIO()
        Image.open(f).convert("L").save(buf, "PNG")
        row = {"line": n, "model": a.model}
        cost = 0.0
        try:
            text, u = call_model(a, key, buf.getvalue(), fh, PROMPT)
            cost = (u["in"] * a.price_in + u["out"] * a.price_out) / 1e6
            t = text.strip()
            row.update(status="ok" if t else "failed", text=t, lontara_chars=len(LONTARA.findall(t)),
                       other_chars=len(re.sub(r"[\u1A00-\u1A1F?]", "", t)), cost=round(cost, 5))
        except ApiError as e:
            row.update(status="failed", issues=[str(e)[:200]], cost=0.0)
            if e.code in (401, 402, 403):
                stop.set()
        with lock:
            spent[0] += cost
            with rows_path.open("a", encoding="utf-8") as fo:
                fo.write(json.dumps(row, ensure_ascii=False) + "\n")
            log(f"line {n} {row['status']} spent ${spent[0]:.3f}", fh)
            if spent[0] >= a.max_usd:
                log("cost cap reached, stopping", fh)
                stop.set()

    with cf.ThreadPoolExecutor(max_workers=a.workers) as ex:
        list(ex.map(work, todo))
    log(f"finished, spent ${spent[0]:.3f}", fh)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
