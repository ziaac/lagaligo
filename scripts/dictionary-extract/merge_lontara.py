#!/usr/bin/env python3
"""Attach Lontara strings to the entries of a Latin lexicon, from two or three models.

The Lontara was read in a separate pass, without asking for the Latin, so that the two
readings stay as independent as the image allows. Each model's Lontara words are stitched
into entries (like merge_models.py), paired with the lexicon entry of the same column by
headword, and matched to the Latin readings by position.

A reading gets a Lontara status:
  agree        model A and model B wrote the same string
  resolved     they differed, and a third model (the verifier) wrote one of them
  unresolved   they differed and no verifier agrees with either (the A string is kept, low)
  one_model    only one model read this word
  missing      no model read it
An entry whose number of Lontara words differs from its number of Latin readings is
flagged "lontara_count_differs": the words cannot be paired by position, so no reading
of that entry gets a Lontara string, and the entry is sent for another look. Nothing is
filled in by guessing, and nothing is dropped.

Output: <src>/dictionary/lexicon/<lexicon>/entries_final.jsonl, summary_lontara.json,
        disputed_lontara_slices.txt (slices to send to the verifier model)
"""
from __future__ import annotations

import argparse
import difflib
import json
import re
import unicodedata
from pathlib import Path

from merge_models import hkey, load_rows


COMB = r"[̀-ͯ]*"
# For each Lontara letter that models often confuse with a plainer one, the pattern in the Latin
# reading that calls for it. Counting both sides makes the rule position-free.
LATIN_FEATURES = [
    ("ᨇ", re.compile(rf"m{COMB}p"), "mp"),                          # MPA
    ("ᨃ", re.compile(rf"n{COMB}g{COMB}k"), "ngk"),                  # NGKA
    ("ᨋ", re.compile(rf"n{COMB}r"), "nr"),                          # NRA
    ("ᨏ", re.compile(rf"n{COMB}j?{COMB}t{COMB}j"), "nc"),           # NYCA
    ("ᨛ", re.compile(rf"å"), "ring-a"),                       # vowel sign AE for a with a ring
]


def pick_by_latin(la: str, lb: str, latin: str | None) -> tuple[str, str] | None:
    """Choose between two Lontara strings using the Latin reading of the same word.

    Each feature votes for the candidate whose count of the letter equals the number of matching
    patterns in the Latin. Only a one-sided vote decides. Returns (which, rules) or None."""
    if not latin:
        return None
    nfd = unicodedata.normalize("NFD", latin.lower())
    votes_a, votes_b, rules = [], [], []
    for letter, pat, name in LATIN_FEATURES:
        expect = len(pat.findall(nfd))
        ca, cb = la.count(letter), lb.count(letter)
        if ca == cb:
            continue
        if ca == expect:
            votes_a.append(name)
        elif cb == expect:
            votes_b.append(name)
    if votes_a and not votes_b:
        return "a", "+".join(votes_a)
    if votes_b and not votes_a:
        return "b", "+".join(votes_b)
    return None


def stitch_lontara(rows: dict[str, dict]) -> dict[tuple[int, str], list[dict]]:
    cols: dict[tuple[int, str], dict[int, dict]] = {}
    for r in rows.values():
        cols.setdefault((r["page"], r["side"]), {})[r["slice"]] = r
    order = sorted(cols, key=lambda k: (k[0], 0 if k[1] == "L" else 1))
    out: dict[tuple[int, str], list[dict]] = {}
    prev, prev_ok = None, True
    for key in order:
        entries, col_ok = [], True
        for k in range(1, max(cols[key]) + 1):
            r = cols[key].get(k)
            if r is None or r["status"] != "ok":
                col_ok = prev_ok = False
                continue
            for e in r["entries"]:
                e = {"headword": e["headword"], "note": None, "words": list(e["lontara"]), "slices": [r["id"]]}
                target = entries[-1] if entries else prev
                if e["headword"] is None and target is not None and (entries or prev_ok):
                    target["words"].extend(e["words"])
                    target["slices"].append(r["id"])
                    continue
                entries.append(e)
        out[key] = entries
        if entries:
            prev = entries[-1]
        prev_ok = col_ok
    return out


def pair_to_lexicon(rows: list[dict], cols: dict) -> dict[str, dict]:
    """Map lexicon row id to the model's entry for the same column, by headword."""
    found: dict[str, dict] = {}
    bycol: dict[tuple[int, str], list[dict]] = {}
    for r in rows:
        bycol.setdefault((r["page"], r["side"]), []).append(r)
    for key, rs in bycol.items():
        ec = cols.get(key, [])
        sm = difflib.SequenceMatcher(None, [hkey(r) for r in rs], [hkey(e) for e in ec], autojunk=False)
        for op, i1, i2, j1, j2 in sm.get_opcodes():
            if op == "equal" or (op == "replace" and i2 - i1 == j2 - j1):
                for i, j in zip(range(i1, i2), range(j1, j2)):
                    found[rs[i]["id"]] = ec[j]
    return found


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--lexicon", required=True, help="folder under dictionary/lexicon (entries_glossed.jsonl is used if present)")
    ap.add_argument("--a", required=True, help="extraction label of Lontara model A")
    ap.add_argument("--b", required=True, help="extraction label of Lontara model B")
    ap.add_argument("--c", help="extraction label of the verifier model (read only the disputed slices)")
    a = ap.parse_args()
    base = Path(a.src) / "dictionary"
    lexdir = base / "lexicon" / a.lexicon
    src_file = lexdir / ("entries_glossed.jsonl" if (lexdir / "entries_glossed.jsonl").is_file() else "entries.jsonl")
    rows = [json.loads(l) for l in src_file.read_text(encoding="utf-8").splitlines() if l.strip()]

    pa = pair_to_lexicon(rows, stitch_lontara(load_rows(base / "extraction" / a.a / "slices.jsonl")))
    pb = pair_to_lexicon(rows, stitch_lontara(load_rows(base / "extraction" / a.b / "slices.jsonl")))
    pc = pair_to_lexicon(rows, stitch_lontara(load_rows(base / "extraction" / a.c / "slices.jsonl"))) if a.c else {}

    disputed: set[str] = set()
    for r in rows:
        n = len(r["readings"])
        ea, eb, ec = pa.get(r["id"]), pb.get(r["id"]), pc.get(r["id"])
        wa = ea["words"] if ea else None
        wb = eb["words"] if eb else None
        r["flags"] = list(r["flags"])
        if n == 0:
            continue
        usable_a = wa is not None and len(wa) == n
        usable_b = wb is not None and len(wb) == n
        if (wa is not None and len(wa) != n) or (wb is not None and len(wb) != n):
            r["flags"].append("lontara_count_differs")
            r["lontara_words_a"], r["lontara_words_b"] = wa, wb
        votes = set(w for w in (ec["words"] if ec else []) if w)
        bad = False
        for i, x in enumerate(r["readings"]):
            la = wa[i] if usable_a else None
            lb = wb[i] if usable_b else None
            if la and lb:
                if la == lb:
                    st, final, conf = "agree", la, "high"
                elif la in votes:
                    st, final, conf = "resolved", la, "high"
                elif lb in votes:
                    st, final, conf = "resolved", lb, "high"
                else:
                    pick = pick_by_latin(la, lb, x.get("final"))
                    if pick:
                        st, final, conf = "resolved_by_latin", (la if pick[0] == "a" else lb), "medium"
                        x["lontara_rule"] = pick[1]
                    else:
                        st, final, conf = "unresolved", la, "low"
            elif la or lb:
                st, final, conf = "one_model", la or lb, "low"
            else:
                st, final, conf = "missing", None, "none"
            x.update(lontara_a=la, lontara_b=lb, lontara_status=st, lontara=final, lontara_confidence=conf)
            bad = bad or st in ("unresolved", "one_model", "missing")  # resolved_by_latin is not sent on
        if bad or "lontara_count_differs" in r["flags"]:
            disputed.update(r["slices"])

    out = lexdir / "entries_final.jsonl"
    out.write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in rows) + "\n", encoding="utf-8")
    (lexdir / "disputed_lontara_slices.txt").write_text("\n".join(sorted(disputed)) + ("\n" if disputed else ""), encoding="utf-8")
    counts = {}
    for r in rows:
        for x in r["readings"]:
            counts[x.get("lontara_status", "none")] = counts.get(x.get("lontara_status", "none"), 0) + 1
    summary = {"lexicon": a.lexicon, "lontara_a": a.a, "lontara_b": a.b, "verifier": a.c, "entries": len(rows),
               "readings": sum(len(r["readings"]) for r in rows), "reading_lontara_status": counts,
               "entries_with_count_mismatch": sum(1 for r in rows if "lontara_count_differs" in r["flags"]),
               "disputed_slices": len(disputed)}
    (lexdir / "summary_lontara.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    print(json.dumps(summary, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
