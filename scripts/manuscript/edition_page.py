#!/usr/bin/env python3
"""Align the published Latin text of one manuscript page with its line images (draft).

Source text: La Galigo menurut naskah NBG 188, edition 2 (2017), volumes 1 and 2, which print
the Bugis text in Latin with page markers [n] for NBG 188 (obtained from oxis.org, CC BY-NC 4.0
as stated by that site; cite the edition). Lontara is not written by the edition: it is derived
here from the Latin with simple rules (one letter per syllable, final consonants and gemination
not written), so it is an expected spelling, not what the scribe wrote.

Alignment: every syllable is one Lontara letter, so the syllable stream is cut into manuscript
lines in proportion to the ink width of each line image. Boundaries can be off by a few
syllables; the review sheet shows each line image above its assigned text for a person to check.

Usage
  python edition_page.py --volume 1 --ms-page 1 --page-id lg01_0009
Output: <out>/<page-id>/edition_align.json and review.html
"""
from __future__ import annotations

import argparse
import base64
import io
import json
import re
from pathlib import Path

import numpy as np
import pymupdf
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
BOOKS = {1: r"E:\pre-project\lagaligo\buku-indo\01-la-galigo-i.pdf",
         2: r"E:\pre-project\lagaligo\buku-indo\02-la-galigo-ii.pdf"}
LINES = Path(r"E:\pre-project\lagaligo-processed\lines")
FONT = ROOT / "resources" / "fonts" / "noto-sans-buginese" / "NotoSansBuginese-Regular.ttf"

# Lontara letters for onsets (longest first), vowel signs. é = sign E, e (pepet) = sign AE:
# a common convention, not yet checked by a reader (see letters.csv, validated=no).
ONSETS = [("ngk", "\u1A03"), ("mp", "\u1A07"), ("nr", "\u1A0B"), ("nc", "\u1A0F"), ("ng", "\u1A02"),
          ("ny", "\u1A0E"), ("k", "\u1A00"), ("g", "\u1A01"), ("p", "\u1A04"), ("b", "\u1A05"),
          ("m", "\u1A06"), ("t", "\u1A08"), ("d", "\u1A09"), ("n", "\u1A0A"), ("c", "\u1A0C"),
          ("j", "\u1A0D"), ("y", "\u1A10"), ("r", "\u1A11"), ("l", "\u1A12"), ("w", "\u1A13"),
          ("s", "\u1A14"), ("h", "\u1A16")]
VOWELS = {"a": "", "i": "\u1A17", "u": "\u1A18", "é": "\u1A19", "o": "\u1A1A", "e": "\u1A1B"}
CARRIER = "\u1A15"
SYL = re.compile(r"(ngk|mp|nr|nc|ng|ny|[kgpbmtdncjyrlwsh])?([aiuéoe])", re.I)


def syllables(word: str) -> list[tuple[str, str]]:
    """(latin syllable, lontara letter) for each vowel nucleus of a word."""
    w = word.lower().replace("q", "")
    out = []
    i = 0
    while i < len(w):
        m = SYL.match(w, i)
        if m and m.start() == i:
            on, v = m.group(1) or "", m.group(2)
            letter = dict(ONSETS).get(on, CARRIER) if on else CARRIER
            out.append((m.group(0), letter + VOWELS[v]))
            i = m.end()
            continue
        # a consonant that does not start a syllable (coda or first half of a geminate): dropped
        m2 = SYL.search(w, i + 1)
        if m2 and m2.group(1):
            # keep the longest onset that ends right before the vowel, drop the rest
            i = m2.start()
        else:
            i += 1
    return out


def page_text(volume: int, ms_page: int) -> list[str]:
    doc = pymupdf.open(BOOKS[volume])
    start = None
    for i in range(len(doc)):
        if f"[{ms_page}]" in doc[i].get_text():
            start = i
            break
    if start is None:
        raise SystemExit(f"marker [{ms_page}] not found")
    text = ""
    for i in range(start, min(start + 12, len(doc)), 2):  # Bugis on every other page, translation between
        text += doc[i].get_text() + "\n"
        if f"[{ms_page + 1}]" in doc[i].get_text():
            break
    a, b = text.index(f"[{ms_page}]"), text.index(f"[{ms_page + 1}]")
    head = text[:a].splitlines()
    title = [h for h in head if h.isupper() and len(h) > 10 and "LA GALIGO" != h.strip()]
    body = text[a + len(f"[{ms_page}]"):b]
    lines = []
    for l in body.splitlines():
        s = l.strip()
        if not s or re.fullmatch(r"\d+", s) or s.startswith("La Galigo I") or re.match(r"\d+/\d+/\d{4}", s) \
                or s == "LA GALIGO" or s.isupper():
            continue
        lines.append(s)
    return title[-1:] + lines


def ink_widths(page_id: str) -> list[tuple[Path, int]]:
    part = "part" + page_id[2:4]
    out = []
    for f in sorted((LINES / part).glob(f"{page_id}_L*.webp")):
        a = np.asarray(Image.open(f).convert("L"), dtype=np.uint8)
        dark = a < 110
        cols = np.where(dark.sum(axis=0) >= 2)[0]
        out.append((f, int(cols[-1] - cols[0]) if len(cols) else 0))
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--volume", type=int, required=True)
    ap.add_argument("--ms-page", type=int, required=True)
    ap.add_argument("--page-id", required=True)
    ap.add_argument("--out", default=r"E:\pre-project\lagaligo-processed\manuscript-draft")
    a = ap.parse_args()
    verses = page_text(a.volume, a.ms_page)
    title, body = verses[0], verses[1:]
    stream = []  # (word number, word, latin syllable, lontara, syllables in the word)
    wn = 0
    for v in body:
        for w in re.findall(r"[A-Za-zÀ-ÿ'-]+", v):
            for part in w.split("-"):
                syl = syllables(part)
                for ls, lt in syl:
                    stream.append((wn, part, ls, lt, len(syl)))
                wn += 1
    imgs = ink_widths(a.page_id)
    title_img, body_imgs = imgs[0], imgs[1:]
    total_w = sum(w for _, w in body_imgs)
    cuts, acc = [0], 0
    for _, w in body_imgs:
        acc += w
        cuts.append(round(len(stream) * acc / total_w))
    title_pieces = [{"word": t, "lontara": "".join(lt for _, lt in syllables(t)), "syllables": len(syllables(t)),
                     "split": None} for t in title.split()]
    rows = [{"line": 1, "image": title_img[0].name, "role": "title", "latin": title,
             "lontara": "".join(p["lontara"] for p in title_pieces), "pieces": title_pieces}]
    for k, (f, w) in enumerate(body_imgs):
        seg = stream[cuts[k]:cuts[k + 1]]
        groups: dict[int, list] = {}
        for n, word, ls, lt, total in seg:
            g = groups.setdefault(n, [word, [], total, ""])
            g[1].append(ls)
            g[3] += lt
        parts, pieces = [], []
        first_n = seg[0][0] if seg else None
        for n, (word, syls, total, lont) in groups.items():
            split = None if len(syls) == total else "end" if n == first_n else "start"
            parts.append(word if split is None else ("~" + "".join(syls) if split == "end" else "".join(syls) + "~"))
            pieces.append({"word": word, "lontara": lont, "syllables": len(syls), "split": split})
        latin = " ".join(parts)
        rows.append({"line": k + 2, "image": f.name, "role": "body", "ink_width": w, "syllables": len(seg),
                     "latin_syllables": latin, "lontara": "".join(x[3] for x in seg), "pieces": pieces})
    out = Path(a.out) / a.page_id
    out.mkdir(parents=True, exist_ok=True)
    meta = {"page_id": a.page_id, "source": f"La Galigo menurut naskah NBG 188, ed. 2 (2017), jilid {a.volume}, "
            f"halaman naskah [{a.ms_page}]", "verses": len(body), "syllables": len(stream),
            "lines": len(body_imgs), "method": "proportional to ink width; draft for review", "rows": rows}
    (out / "edition_align.json").write_text(json.dumps(meta, ensure_ascii=False, indent=1), encoding="utf-8")
    font = base64.b64encode(FONT.read_bytes()).decode()
    html = [f"<!doctype html><meta charset=utf-8><title>Tinjauan {a.page_id}</title><style>"
            f"@font-face{{font-family:B;src:url(data:font/ttf;base64,{font})}}"
            "body{font-family:system-ui;margin:16px;background:#faf8f3;color:#222}"
            ".r{margin:0 0 22px;border-bottom:1px solid #ddd;padding-bottom:10px}"
            "img{width:100%;max-width:1400px;display:block}.l{font-family:B;font-size:30px;letter-spacing:2px}"
            ".t{font-size:14px;color:#555}</style>",
            f"<h1>{a.page_id}: teks edisi dijajarkan ke baris (draf)</h1>"
            f"<p>{meta['source']}. {len(body)} baris puisi, {len(stream)} suku kata, {len(body_imgs)} baris naskah. "
            "Lontara di bawah gambar diturunkan dari teks Latin dengan aturan, bukan dibaca dari gambar. "
            "Batas baris dihitung dari lebar tinta dan bisa meleset beberapa suku kata: bandingkan huruf awal dan "
            "akhir tiap baris dengan gambar. Tanda ~ berarti kata terpotong ke baris berikutnya.</p>"]
    for r in rows:
        f = LINES / ("part" + a.page_id[2:4]) / r["image"]
        buf = io.BytesIO()
        Image.open(f).convert("L").save(buf, "WEBP", quality=80)
        b64 = base64.b64encode(buf.getvalue()).decode()
        html.append(f"<div class=r><div class=t>Baris {r['line']} ({r['role']}, "
                    f"{r.get('syllables', '-')} suku kata)</div><img src='data:image/webp;base64,{b64}'>"
                    f"<div class=l>{r['lontara']}</div><div class=t>{r.get('latin_syllables') or r.get('latin', '')}</div></div>")
    (out / "review.html").write_text("".join(html), encoding="utf-8")
    print(f"verses {len(body)}, syllables {len(stream)}, lines {len(body_imgs)}, "
          f"per line {len(stream) / max(1, len(body_imgs)):.1f}")
    print(out / "review.html")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
