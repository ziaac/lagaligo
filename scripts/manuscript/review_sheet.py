#!/usr/bin/env python3
"""Review sheet for built pages: each line image cut from the page image, with the Lontara and the edition
Latin assigned to that line underneath, and the verse translations of that line. A person compares the
first and last letters of each line with the scan.

Usage
  python -I review_sheet.py --volume 1 --pages 2-10 --out <file.html>
"""
from __future__ import annotations

import argparse
import base64
import html
import io
import json
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
FONT = ROOT / "resources" / "fonts" / "noto-sans-buginese" / "NotoSansBuginese-Regular.ttf"


def span(spec: str) -> list[int]:
    out: set[int] = set()
    for chunk in filter(None, spec.split(",")):
        s = chunk.strip().split("-")
        out.update(range(int(s[0]), int(s[-1]) + 1))
    return sorted(out)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--volume", type=int, default=1)
    ap.add_argument("--pages", default="2-10")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    d = ROOT / "resources" / "manuscript" / f"vol{a.volume}"
    font = base64.b64encode(FONT.read_bytes()).decode()
    out = [f"<!doctype html><meta charset=utf-8><title>Periksa halaman</title><style>"
           f"@font-face{{font-family:B;src:url(data:font/ttf;base64,{font})}}"
           "body{font-family:system-ui;margin:16px;background:#faf8f3;color:#222;max-width:1500px}"
           ".r{margin:0 0 18px;border-bottom:1px solid #ddd;padding-bottom:8px}"
           "img{width:100%;display:block}.l{font-family:B;font-size:28px}.t{font-size:14px;color:#555}"
           ".v{font-size:13px;color:#7a5a20;font-style:italic}h2{margin-top:40px}</style>"
           "<h1>Lembar periksa</h1><p>Bandingkan huruf pertama dan terakhir tiap baris dengan gambar. "
           "Lontara diturunkan dari teks Latin edisi dengan aturan. Tanda ~ berarti kata terpotong.</p>"]
    for n in span(a.pages):
        pf = d / f"page-{n:03d}.json"
        if not pf.is_file():
            out.append(f"<h2>Halaman {n}: tidak ada teks</h2>")
            continue
        page = json.loads(pf.read_text(encoding="utf-8"))
        verses = json.loads((d / f"page-{n:03d}.verses.json").read_text(encoding="utf-8"))
        img = Image.open(d / page["image"]["file"]).convert("L")
        out.append(f"<h2>Halaman {n} ({page['image']['file']}, {len(page['lines'])} baris)</h2>")
        for ln in page["lines"]:
            x, y, w, h = ln["box"]
            crop = img.crop((int(x), int(y), int(x + w), int(y + h)))
            crop.thumbnail((1400, 200))
            buf = io.BytesIO()
            crop.save(buf, "WEBP", quality=70)
            lat = " ".join(("~" if wd.get("split") == "end" else "") + wd["edition_latin"]
                           + ("~" if wd.get("split") == "start" else "") for wd in ln["words"])
            lon = "".join(wd["lontara"] or "" for wd in ln["words"])
            vs = [v for v in verses["verses"] if ln["number"] in v["lines"]]
            vtxt = " / ".join(html.escape(v["id"]) for v in vs)
            out.append(f"<div class=r><div class=t>Baris {ln['number']}</div>"
                       f"<img src='data:image/webp;base64,{base64.b64encode(buf.getvalue()).decode()}'>"
                       f"<div class=l>{lon}</div><div class=t>{html.escape(lat)}</div>"
                       f"<div class=v>{vtxt}</div></div>")
    Path(a.out).write_text("".join(out), encoding="utf-8")
    print(a.out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
