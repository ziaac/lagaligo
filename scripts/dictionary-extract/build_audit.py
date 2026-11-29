#!/usr/bin/env python3
"""Build an interactive audit page: a person checks entries against the page image.

A random sample of slices is chosen (fixed seed, not biased toward disputed ones, so the
result says something about the whole lexicon). For each entry the person marks it
Benar (correct), Salah (wrong) or Ragu (cannot tell) by comparing the text with the image.
The page tallies the marks live by confidence tier (agree, resolved, unresolved), keeps
them in the browser, and can download them as CSV.

This is the only step that measures accuracy. Agreement between models does not.

Usage
  python build_audit.py --lexicon pilot12-verified --slices 8
Output: <src>/dictionary/preview/audit_<lexicon>.html
"""
from __future__ import annotations

import argparse
import base64
import html
import json
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from build_preview import CSS, esc, jpeg_data_uri  # noqa: E402
from extract_columns import make_slices  # noqa: E402

AUDIT_CSS = """
.entry td{vertical-align:top}.marks{white-space:nowrap}.marks label{display:inline-block;margin-right:6px;cursor:pointer}
.marks input{margin-right:3px}.sticky{position:sticky;top:0;background:var(--bg);padding:8px 0;border-bottom:1px solid var(--line);z-index:2}
.mk{margin-bottom:4px}.stat{display:inline-block;margin-right:14px}.btn{font:inherit;padding:4px 12px;border:1px solid var(--line);border-radius:6px;
background:var(--card);color:var(--fg);cursor:pointer}.gl{font-size:12px;color:var(--muted);display:block}
"""

JS = """
const KEY = 'audit-' + document.body.dataset.lexicon;
let marks = {};
try { marks = JSON.parse(localStorage.getItem(KEY) || '{}'); } catch (e) { marks = {}; }
function save() { try { localStorage.setItem(KEY, JSON.stringify(marks)); } catch (e) {} }
function tally() {
  const sections = [['t', 'Lema dan Latin, per tingkat keyakinan Latin', 'tier'], ['l', 'Lontara, per tingkat kesepakatan Lontara', 'ltier']];
  let h = '';
  const row = (name, c) => { const n = c.benar + c.salah;
    return '<span class="stat"><b>' + name + '</b>: benar ' + c.benar + ', salah ' + c.salah + ', ragu ' + c.ragu +
      ', belum ' + c.belum + (n ? ' (benar ' + Math.round(100 * c.benar / n) + '% dari yang dinilai)' : '') + '</span>'; };
  sections.forEach(([kind, title, attr]) => {
    const groups = {}, all = {benar: 0, salah: 0, ragu: 0, belum: 0};
    document.querySelectorAll('tr.entry').forEach(tr => {
      const g = tr.dataset[attr], m = marks[tr.dataset.id + ':' + kind] || 'belum';
      groups[g] = groups[g] || {benar: 0, salah: 0, ragu: 0, belum: 0};
      groups[g][m]++; all[m]++;
    });
    h += '<div><b>' + title + '</b><br>' + row('Semua', all);
    Object.keys(groups).sort().forEach(g => { h += '<br>' + row(g, groups[g]); });
    h += '</div><br>';
  });
  document.getElementById('tally').innerHTML = h;
}
document.querySelectorAll('tr.entry').forEach(tr => {
  const id = tr.dataset.id;
  tr.querySelectorAll('.mk').forEach(g => {
    const kind = g.dataset.kind, key = id + ':' + kind;
    g.querySelectorAll('input[type=radio]').forEach(inp => {
      if (marks[key] === inp.value) inp.checked = true;
      inp.addEventListener('change', () => { marks[key] = inp.value; save(); tally(); });
    });
  });
  const note = tr.querySelector('input[type=text]');
  if (note) { note.value = marks[id + ':note'] || ''; note.addEventListener('input', () => { marks[id + ':note'] = note.value; save(); }); }
});
document.getElementById('dl').addEventListener('click', () => {
  const lines = ['id,latin_tier,lontara_tier,mark_text,mark_lontara,note'];
  document.querySelectorAll('tr.entry').forEach(tr => {
    const id = tr.dataset.id, q = s => '"' + String(s || '').replace(/"/g, '""') + '"';
    lines.push([id, tr.dataset.tier, tr.dataset.ltier, marks[id + ':t'] || 'belum', marks[id + ':l'] || 'belum',
                q(marks[id + ':note'])].join(','));
  });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([lines.join('\\n')], {type: 'text/csv'}));
  a.download = 'audit-' + document.body.dataset.lexicon + '.csv'; a.click();
});
tally();
"""


def entry_row(r: dict) -> str:
    head = esc(r["headword"] or "(lanjutan)")
    if r.get("note"):
        head += f' <span class="var">({esc(r["note"])})</span>'
    if r.get("gloss_en") or r.get("gloss_id"):
        head += f'<span class="gl">EN: {esc(r.get("gloss_en") or "-")} | ID: {esc(r.get("gloss_id") or "-")}</span>'
    reads = []
    for x in r["readings"]:
        lcls = {"low": "lonlow", "medium": "lonmid"}.get(x.get("lontara_confidence"), "lon")
        lon = f'<span class="{lcls}">{esc(x["lontara"])}</span> ' if x.get("lontara") else ""
        v = f' <span class="var">N&deg;{x["variant"]}</span>' if x.get("variant") else ""
        reads.append(f'<span class="reading">{lon}<span class="mono">{esc(x.get("final"))}</span>{v}</span>')
    tier = r.get("final_status", r["status"])
    order = ["agree", "resolved_by_latin", "resolved", "one_model", "unresolved", "missing"]
    sts = [x.get("lontara_status") for x in r["readings"] if x.get("lontara_status")]
    ltier = max(sts, key=order.index) if sts else "tanpa_lontara"
    if "lontara_count_differs" in r["flags"]:
        ltier = "jumlah_kata_beda"
    rid = esc(r["id"])

    def group(kind: str, label: str) -> str:
        radios = "".join(f'<label><input type="radio" name="m_{rid}_{kind}" value="{v}">{t}</label>'
                         for v, t in (("benar", "Benar"), ("salah", "Salah"), ("ragu", "Ragu")))
        return f'<div class="mk" data-kind="{kind}"><span class="var">{label}</span> {radios}</div>'
    marks = group("t", "Lema dan Latin") + group("l", "Lontara")
    return (f'<tr class="entry" data-id="{rid}" data-tier="{esc(tier)}" data-ltier="{esc(ltier)}"><td class="hw">{head}</td>'
            f'<td>{"".join(reads) or "-"}</td><td class="marks">{marks}'
            f'<input type="text" placeholder="catatan" style="width:150px"></td></tr>')


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--lexicon", required=True)
    ap.add_argument("--slices", type=int, default=8, help="how many random slices to audit")
    ap.add_argument("--seed", type=int, default=42)
    a = ap.parse_args()
    src = Path(a.src)
    lexdir = src / "dictionary" / "lexicon" / a.lexicon
    name = next(n for n in ("entries_final.jsonl", "entries_glossed.jsonl", "entries.jsonl") if (lexdir / n).is_file())
    rows = [json.loads(l) for l in (lexdir / name).read_text(encoding="utf-8").splitlines() if l.strip()]
    by_slice: dict[str, list[dict]] = {}
    for r in rows:
        by_slice.setdefault(r["slices"][0], []).append(r)
    rnd = random.Random(a.seed)
    chosen = sorted(rnd.sample(sorted(by_slice), min(a.slices, len(by_slice))))
    font = base64.b64encode((Path(__file__).resolve().parents[2] / "resources" / "fonts" / "noto-sans-buginese"
                             / "NotoSansBuginese-Regular.ttf").read_bytes()).decode("ascii")
    font_css = (f"@font-face{{font-family:'NotoBuginese';src:url(data:font/ttf;base64,{font}) format('truetype')}}"
                ".lon,.lonlow,.lonmid{font-family:'NotoBuginese',serif;font-size:26px;line-height:1.2}"
                ".lonlow{color:var(--badfg)}.lonmid{color:var(--nearfg)}")
    parts = [f"<!doctype html><html lang='id'><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'>"
             f"<title>Audit hasil bacaan kamus</title><style>{CSS}{font_css}{AUDIT_CSS}</style>"
             f"<body data-lexicon='{esc(a.lexicon)}'><main><h1>Audit hasil bacaan kamus</h1>"
             "<p class='note'>Bandingkan tiap entri dengan gambar di sampingnya. Tandai Benar bila lema, bacaan Latin, dan "
             "Lontara semuanya sesuai gambar, Salah bila ada yang keliru, Ragu bila tidak bisa dipastikan. Tanda Anda tersimpan "
             "di browser ini. Potongan dipilih acak (bukan yang bermasalah saja), jadi hasilnya mewakili seluruh kamus. "
             "Lontara pada hasil adalah render font, bukan bentuk cetakan asli.</p>"
             "<div class='sticky'><div id='tally'></div><button class='btn' id='dl' type='button'>Unduh CSV</button></div>"]
    for sid in chosen:
        _, page, side, sl = sid.split("_")
        png = next(p for k, p, _ in make_slices(src / "dictionary" / "columns" / f"kb_{page}_{side}.webp") if f"s{k}" == sl)
        title = f"halaman PDF {int(page)} (cetak {int(page) + 912}), kolom {'kiri' if side == 'L' else 'kanan'}, potongan {sl[1:]}"
        body = "".join(entry_row(r) for r in by_slice[sid])
        parts.append(f"<section class='slice'><h2>{esc(title)}</h2><img alt='{esc(title)}' src='{jpeg_data_uri(png, 520, 78)}'>"
                     f"<table>{body}</table></section>")
    parts.append(f"</main><script>{JS}</script></body></html>")
    out = src / "dictionary" / "preview" / f"audit_{a.lexicon}.html"
    out.write_text("".join(parts), encoding="utf-8")
    n = sum(len(by_slice[s]) for s in chosen)
    print(f"wrote {out} ({out.stat().st_size / 1e6:.1f} MB): {len(chosen)} slices, {n} entries to audit")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
