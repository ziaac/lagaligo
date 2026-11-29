#!/usr/bin/env python3
"""Build one HTML page that shows dictionary slices next to what the models read.

Left: the image of a slice of a dictionary column. Right: the entries that start in
that slice, with a status per entry and, where the models disagreed, each model's
reading and the way the dispute was settled. Slices with disputes are shown first,
because those are the ones worth checking by eye.

The page is self-contained (images are embedded), so it can be opened anywhere. It is
a viewing aid, not a verdict: agreement between models is not accuracy.

Usage
  python build_preview.py --lexicon pilot12-verifierd --disputed 6 --agreed 4
Output: <src>/dictionary/preview/<lexicon>.html
"""
from __future__ import annotations

import argparse
import base64
import html
import io
import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from extract_columns import make_slices  # noqa: E402  (same cut positions as the reading step)

CSS = """
:root{--bg:#faf7f0;--fg:#1f1f1f;--muted:#6b6b6b;--card:#ffffff;--line:#ddd6c8;
--ok:#e8f3e8;--okfg:#1d5a1d;--near:#fff3d6;--nearfg:#7a5a00;--bad:#fde4e1;--badfg:#8a1f12;--res:#e3eefb;--resfg:#164a86}
@media (prefers-color-scheme:dark){:root{--bg:#161512;--fg:#ece7dc;--muted:#a39d90;--card:#1f1d19;--line:#38342c;
--ok:#1d3320;--okfg:#9fd8a2;--near:#3a3016;--nearfg:#f0d68a;--bad:#41201c;--badfg:#f2a79d;--res:#17304c;--resfg:#a8cdf5}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 system-ui,Segoe UI,sans-serif}
main{max-width:1100px;margin:0 auto;padding:16px}
h1{font-size:20px;margin:8px 0}.note{color:var(--muted);margin:0 0 12px}
.legend{display:flex;flex-wrap:wrap;gap:8px;margin:8px 0 18px}
.tag{padding:2px 8px;border-radius:999px;font-size:12px;white-space:nowrap}
.agree{background:var(--ok);color:var(--okfg)}.near{background:var(--near);color:var(--nearfg)}
.check,.unresolved,.low{background:var(--bad);color:var(--badfg)}.resolved{background:var(--res);color:var(--resfg)}
.slice{display:grid;grid-template-columns:minmax(200px,380px) 1fr;gap:16px;background:var(--card);
border:1px solid var(--line);border-radius:10px;padding:12px;margin:0 0 16px}
.slice h2{grid-column:1/-1;font-size:14px;margin:0;color:var(--muted);font-weight:600}
.slice img{width:100%;height:auto;border:1px solid var(--line);border-radius:6px;background:#fff}
table{border-collapse:collapse;width:100%}td{padding:6px 8px;border-top:1px solid var(--line);vertical-align:top}
.hw{font-weight:600}.mono{font-family:ui-monospace,Consolas,monospace}
.alts{display:block;font-size:12px;color:var(--muted);margin-top:2px}
.reading{display:inline-block;margin:0 10px 2px 0}.var{color:var(--muted);font-size:12px}
@media(max-width:720px){.slice{grid-template-columns:1fr}}
"""


def jpeg_data_uri(png: bytes, width: int = 420, quality: int = 72) -> str:
    im = Image.open(io.BytesIO(png)).convert("L")
    if im.width > width:
        im = im.resize((width, round(im.height * width / im.width)), Image.Resampling.LANCZOS)
    buf = io.BytesIO()
    im.save(buf, "JPEG", quality=quality)
    return "data:image/jpeg;base64," + base64.b64encode(buf.getvalue()).decode("ascii")


def esc(s) -> str:
    return html.escape("" if s is None else str(s))


def entry_html(r: dict) -> str:
    head = esc(r["headword"] or "(lanjutan)")
    if r.get("note"):
        head += f' <span class="var">({esc(r["note"])})</span>'
    if r.get("gloss_en") or r.get("gloss_id"):
        unsure = ' <span class="tag low">ragu</span>' if r.get("gloss_unsure") else ""
        head += (f'<span class="alts">EN: {esc(r.get("gloss_en") or "-")}<br>ID: {esc(r.get("gloss_id") or "-")}'
                 f'{unsure}</span>')
    reads = []
    for x in r["readings"]:
        cls = "agree" if x["status"] == "agree" else ("resolved" if x.get("confidence") == "high" else "low")
        v = f' <span class="var">N&deg;{x["variant"]}</span>' if x.get("variant") else ""
        lon = ""
        if x.get("lontara"):
            lcls = {"low": "lonlow", "medium": "lonmid"}.get(x.get("lontara_confidence"), "lon")
            lon = f'<span class="{lcls}">{esc(x["lontara"])}</span> '
        elif x.get("lontara_status") == "missing":
            lon = '<span class="var">(Lontara belum terbaca)</span> '
        txt = f'<span class="reading">{lon}<span class="tag {cls} mono">{esc(x.get("final"))}</span>{v}'
        if x.get("lontara_status") in ("unresolved", "one_model", "resolved", "resolved_by_latin"):
            rule = f' ({esc(x["lontara_rule"])})' if x.get("lontara_rule") else ""
            txt += (f'<span class="alts">Lontara A: {esc(x.get("lontara_a") or "-")} | B: {esc(x.get("lontara_b") or "-")}'
                    f' | {esc(x["lontara_status"])}{rule}</span>')
        if x["status"] != "agree":
            alt = f'A: {esc(x["latin_a"] or "-")} | B: {esc(x["latin_b"] or "-")}'
            if x.get("resolved"):
                alt += f' | dipilih: {"A" if x["resolved"] == "a" else "B" if x["resolved"] == "b" else "belum ada mayoritas"}'
            txt += f'<span class="alts">{alt}</span>'
        reads.append(txt + "</span>")
    verifier = ""
    if r.get("readings_verifier"):
        verifier = f'<span class="alts">verifikator membaca: {esc(", ".join(r["readings_verifier"]))}</span>'
    flags = ""
    if r["flags"]:
        flags = f'<span class="alts">catatan: {esc(", ".join(r["flags"]))}</span>'
    status = r.get("final_status", r["status"])
    return (f'<tr><td class="hw">{head}</td><td>{"".join(reads) or "-"}{verifier}{flags}</td>'
            f'<td><span class="tag {status}">{esc(status)}</span></td></tr>')


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--lexicon", required=True, help="folder name under dictionary/lexicon")
    ap.add_argument("--disputed", type=int, default=6, help="how many slices with disputes to show")
    ap.add_argument("--agreed", type=int, default=4, help="how many fully agreed slices to show")
    a = ap.parse_args()
    src = Path(a.src)
    lexdir = src / "dictionary" / "lexicon" / a.lexicon
    name = next(n for n in ("entries_final.jsonl", "entries_glossed.jsonl", "entries.jsonl") if (lexdir / n).is_file())
    glossed = name != "entries.jsonl"
    rows = [json.loads(l) for l in (lexdir / name).read_text(encoding="utf-8").splitlines() if l.strip()]
    font = base64.b64encode((Path(__file__).resolve().parents[2] / "resources" / "fonts" / "noto-sans-buginese"
                             / "NotoSansBuginese-Regular.ttf").read_bytes()).decode("ascii")
    font_css = (f"@font-face{{font-family:'NotoBuginese';src:url(data:font/ttf;base64,{font}) format('truetype')}}"
                ".lon,.lonlow,.lonmid{font-family:'NotoBuginese',serif;font-size:26px;line-height:1.2;margin-right:2px}"
                ".lonlow{color:var(--badfg)}.lonmid{color:var(--nearfg)}")

    by_slice: dict[str, list[dict]] = {}
    for r in rows:
        by_slice.setdefault(r["slices"][0], []).append(r)
    disputed = [s for s, rs in by_slice.items()
                if any(x.get("final_status", x["status"]) != "agree"
                       or any(y.get("lontara_status", "agree") != "agree" for y in x["readings"]) for x in rs)]
    agreed = [s for s, rs in by_slice.items() if s not in disputed]
    chosen = disputed[: a.disputed] + agreed[:: max(1, len(agreed) // max(1, a.agreed))][: a.agreed]

    counts = {k: sum(1 for r in rows if r.get("final_status", r["status"]) == k) for k in ("agree", "resolved", "unresolved")}
    parts = [f"<!doctype html><html lang='id'><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'>"
             f"<title>Pratinjau hasil bacaan kamus</title><style>{CSS}{font_css}</style><main>"
             "<h1>Pratinjau hasil bacaan kamus</h1>"
             f"<p class='note'>Contoh dari {len(rows)} entri ({a.lexicon}). Seluruhnya: {counts['agree']} sepakat sejak awal, "
             f"{counts['resolved']} diselesaikan verifikator, {counts['unresolved']} belum terselesaikan. "
             "Yang ditampilkan di bawah: potongan yang dipersengketakan lebih dulu, lalu beberapa yang sepakat.</p>"
             "<div class='legend'><span class='tag agree'>agree: dua model membaca sama</span>"
             "<span class='tag resolved'>resolved: dua dari tiga model sepakat</span>"
             "<span class='tag low'>unresolved atau low: belum ada mayoritas</span></div>"
             "<p class='note'>Kesepakatan model bukan akurasi: dua model bisa salah di tempat yang sama. "
             "Bandingkan teks dengan gambar. "
             + ("Aksara Lontara di atas bacaan Latin dibaca model dari gambar lalu dirender dengan font Noto Sans Buginese, "
                "jadi bentuk hurufnya bukan huruf cetakan aslinya. Lontara kuning dipilih berdasarkan bacaan Latin (dua model berbeda, "
                "keyakinan sedang). Lontara merah berarti dua model berbeda dan belum ada keputusan."
                if name == "entries_final.jsonl" else "Aksara Lontara belum disertakan di hasil ini.")
             + (" EN dan ID di bawah lema adalah terjemahan mesin dari lema Belanda, bukan definisi kata Bugis." if glossed else "")
             + "</p>"]
    for sid in chosen:
        _, page, side, sl = sid.split("_")
        col = src / "dictionary" / "columns" / f"kb_{page}_{side}.webp"
        png = next(p for k, p, _ in make_slices(col) if f"s{k}" == sl)
        title = f"halaman PDF {int(page)} (cetak {int(page) + 912}), kolom {'kiri' if side == 'L' else 'kanan'}, potongan {sl[1:]}"
        body = "".join(entry_html(r) for r in by_slice[sid])
        parts.append(f"<section class='slice'><h2>{esc(title)}</h2><img alt='{esc(title)}' src='{jpeg_data_uri(png)}'>"
                     f"<table>{body}</table></section>")
    parts.append("</main></html>")

    out = src / "dictionary" / "preview" / f"{a.lexicon}.html"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("".join(parts), encoding="utf-8")
    print(f"wrote {out} ({out.stat().st_size / 1e6:.1f} MB), {len(chosen)} slices")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
