#!/usr/bin/env python3
"""Export the reading lexicon in the compact form the app ships with.

Input : <src>/dictionary/lexicon/full-verified/entries_final.jsonl (from the extraction pipeline)
Output: resources/lexicon/lexicon.jsonl and resources/lexicon/summary.json

One line per dictionary entry. Only fields the app needs are kept; the model-by-model
readings are reduced to the alternatives that differ, so nothing is hidden when the models
disagreed. Statuses are copied as they are: this script does not decide what is proven.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path


def compact_reading(x: dict) -> dict:
    r = {"latin": x.get("final"), "latin_confidence": x.get("confidence"), "variant": x.get("variant"),
         "lontara": x.get("lontara"), "lontara_status": x.get("lontara_status"),
         "lontara_confidence": x.get("lontara_confidence")}
    if x.get("status") != "agree":
        r["latin_alternatives"] = sorted({v for v in (x.get("latin_a"), x.get("latin_b")) if v and v != x.get("final")})
    if x.get("lontara_status") not in ("agree", None):
        r["lontara_alternatives"] = sorted({v for v in (x.get("lontara_a"), x.get("lontara_b")) if v and v != x.get("lontara")})
    return {k: v for k, v in r.items() if v not in (None, [], "")}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--lexicon", default="full-verified")
    a = ap.parse_args()
    root = Path(__file__).resolve().parents[2]
    rows = [json.loads(l) for l in (Path(a.src) / "dictionary" / "lexicon" / a.lexicon / "entries_final.jsonl")
            .read_text(encoding="utf-8").splitlines() if l.strip()]
    out = root / "resources" / "lexicon"
    out.mkdir(parents=True, exist_ok=True)
    n_read = 0
    with (out / "lexicon.jsonl").open("w", encoding="utf-8", newline="\n") as f:
        for r in rows:
            e = {"id": r["id"], "printed_page": r["printed_page"], "headword_nl": r["headword"], "note": r.get("note"),
                 "gloss_en": r.get("gloss_en"), "gloss_id": r.get("gloss_id"),
                 "gloss_unsure": bool(r.get("gloss_unsure")), "final_status": r.get("final_status", r.get("status")),
                 "flags": r.get("flags") or [], "readings": [compact_reading(x) for x in r["readings"]]}
            n_read += len(e["readings"])
            f.write(json.dumps({k: v for k, v in e.items() if v not in (None, [], "")}, ensure_ascii=False,
                               separators=(",", ":")) + "\n")
    counts: dict[str, int] = {}
    for r in rows:
        for x in r["readings"]:
            k = "lontara_" + str(x.get("lontara_status"))
            counts[k] = counts.get(k, 0) + 1
            if x.get("confidence") == "low":
                counts["latin_low"] = counts.get("latin_low", 0) + 1
    summary = {"entries": len(rows), "readings": n_read, "counts": counts,
               "note": "Statuses come from model agreement and rules; accuracy has not been audited by a person."}
    (out / "summary.json").write_text(json.dumps(summary, indent=2, ensure_ascii=False), encoding="utf-8")
    size = (out / "lexicon.jsonl").stat().st_size / 1e6
    print(f"wrote {out / 'lexicon.jsonl'} ({size:.1f} MB): {len(rows)} entries, {n_read} readings")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
