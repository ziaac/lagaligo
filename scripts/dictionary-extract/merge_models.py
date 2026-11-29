#!/usr/bin/env python3
"""Join the slice results of two models into one lexicon with an agreement status.

Steps
  1. For each model, take the latest row per slice and stitch the slices of a column
     into whole entries. A piece at the top of a slice that continues an entry from the
     slice above (or from the column or page before) is appended to that entry.
  2. Pair the entries of the two models column by column, by headword.
  3. Compare the Latin readings of each pair after removing diacritics.
       agree    identical after removing diacritics
       near     differ by one letter
       differ   differ by more than one letter, or only one model produced it
  4. An entry is "agree" only if its headword and every reading agree, "near" if the
     worst reading is near, and "check" otherwise. Nothing is dropped: slices that
     failed are listed as gaps, and entries seen by one model only are kept as "single".

Agreement is not accuracy. Two models can make the same mistake. A person still has to
audit a sample against the page images (see audit_sample.py).

Output under <src>/dictionary/lexicon/<out>/
  entries.jsonl   one row per entry
  gaps.jsonl      slices a model failed on, so missing text is visible
  summary.json    counts
"""
from __future__ import annotations

import argparse
import difflib
import json
import re
import unicodedata
from pathlib import Path


def plain(s: str) -> str:
    s = s.replace("\u014b", "ng")
    s = unicodedata.normalize("NFD", s)
    return "".join(c for c in s if not unicodedata.combining(c)).lower()


def lev(a: str, b: str) -> int:
    d = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        p, d[0] = d[0], i
        for j, cb in enumerate(b, 1):
            p, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, p + (ca != cb))
    return d[-1]


def hkey(e: dict) -> str:
    """Headword key for pairing: no diacritics, no text in parentheses (models differ on whether
    a bracketed Dutch prefix belongs to the headword or to the note)."""
    h = re.sub(r"\([^)]*\)", "", e["headword"] or "").strip()
    return plain(h or "~")


def load_rows(path: Path) -> dict[str, dict]:
    rows: dict[str, dict] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            r = json.loads(line)
            prev = rows.get(r["id"])
            # The latest row wins, except that a good row is never replaced by a failed one. This matches
            # extract_columns.py, which counts a slice as done once any row for it is ok.
            if prev is None or r["status"] == "ok" or prev["status"] != "ok":
                rows[r["id"]] = r
    return rows


def stitch(rows: dict[str, dict]) -> tuple[dict[tuple[int, str], list[dict]], list[dict]]:
    """Return ({(page, side): entries}, gaps). Columns are stitched in reading order."""
    cols: dict[tuple[int, str], dict[int, dict]] = {}
    for r in rows.values():
        cols.setdefault((r["page"], r["side"]), {})[r["slice"]] = r
    order = sorted(cols, key=lambda k: (k[0], 0 if k[1] == "L" else 1))
    out: dict[tuple[int, str], list[dict]] = {}
    gaps: list[dict] = []
    prev: dict | None = None
    prev_ok = True
    for key in order:
        slices = cols[key]
        entries: list[dict] = []
        col_ok = True
        for k in range(1, max(slices) + 1):
            r = slices.get(k)
            if r is None or r["status"] != "ok":
                gaps.append({"page": key[0], "side": key[1], "slice": k,
                             "why": (r["issues"][:1] if r else ["slice missing"])})
                col_ok = False
                prev_ok = False
                continue
            for e in r["entries"]:
                e = {"headword": e["headword"], "note": e["note"], "readings": [dict(x) for x in e["readings"]],
                     "flags": [], "slices": [r["id"]]}
                is_cont = e["headword"] is None
                target = entries[-1] if entries else prev
                if is_cont and target is not None and (entries or prev_ok):
                    target["readings"].extend(e["readings"])
                    target["slices"].append(r["id"])
                    target["flags"].append("joined_slice" if entries else "joined_column")
                    continue
                if is_cont:
                    e["flags"].append("orphan_continuation")
                entries.append(e)
        out[key] = entries
        if entries:
            prev = entries[-1]
        prev_ok = col_ok
    return out, gaps


def pair_readings(ra: list[dict], rb: list[dict]) -> tuple[list[dict], bool]:
    xs, ys = [plain(r["latin"]) for r in ra], [plain(r["latin"]) for r in rb]
    sm = difflib.SequenceMatcher(None, xs, ys, autojunk=False)
    out, count_mismatch = [], len(ra) != len(rb)
    for op, i1, i2, j1, j2 in sm.get_opcodes():
        if op == "equal":
            for i, j in zip(range(i1, i2), range(j1, j2)):
                out.append(_reading(ra[i], rb[j], "agree"))
        else:
            n = max(i2 - i1, j2 - j1)
            for t in range(n):
                a = ra[i1 + t] if i1 + t < i2 else None
                b = rb[j1 + t] if j1 + t < j2 else None
                if a and b:
                    d = lev(plain(a["latin"]), plain(b["latin"]))
                    out.append(_reading(a, b, "near" if d <= 1 else "differ"))
                else:
                    out.append(_reading(a, b, "differ"))
    return out, count_mismatch


def _reading(a: dict | None, b: dict | None, status: str) -> dict:
    return {"latin_a": a["latin"] if a else None, "latin_b": b["latin"] if b else None,
            "variant": (a or b).get("variant"), "uncertain_a": bool(a and a["uncertain"]),
            "uncertain_b": bool(b and b["uncertain"]), "status": status}


def merge(a_cols, b_cols) -> list[dict]:
    result = []
    for key in sorted(set(a_cols) | set(b_cols), key=lambda k: (k[0], 0 if k[1] == "L" else 1)):
        ea, eb = a_cols.get(key, []), b_cols.get(key, [])
        sm = difflib.SequenceMatcher(None, [hkey(e) for e in ea], [hkey(e) for e in eb], autojunk=False)
        n = 0
        for op, i1, i2, j1, j2 in sm.get_opcodes():
            pairs = []
            if op == "equal":
                pairs = [(ea[i], eb[j]) for i, j in zip(range(i1, i2), range(j1, j2))]
            else:
                m = max(i2 - i1, j2 - j1)
                pairs = [(ea[i1 + t] if i1 + t < i2 else None, eb[j1 + t] if j1 + t < j2 else None) for t in range(m)]
            for a, b in pairs:
                n += 1
                base = a or b
                row = {"id": f"kb_{key[0]:04d}_{key[1]}_{n:03d}", "page": key[0], "side": key[1],
                       "printed_page": key[0] + 912, "headword": base["headword"], "note": base["note"],
                       "flags": sorted(set((a or {}).get("flags", []) + (b or {}).get("flags", []))),
                       "slices": (a or b)["slices"]}
                if a and b:
                    rd, cm = pair_readings(a["readings"], b["readings"])
                    hd = lev(hkey(a), hkey(b))
                    if hd:
                        row["headword_b"] = b["headword"]
                    if cm:
                        row["flags"].append("reading_count_differs")
                    row["readings"] = rd
                    worst = ("differ" if any(r["status"] == "differ" for r in rd) or cm else
                             "near" if any(r["status"] == "near" for r in rd) else "agree")
                    if hd > 1:
                        worst = "differ"
                    elif hd == 1 and worst == "agree":
                        worst = "near"
                    row["status"] = {"agree": "agree", "near": "near", "differ": "check"}[worst]
                else:
                    only = "a" if a else "b"
                    row["readings"] = [_reading(r if only == "a" else None, r if only == "b" else None, "differ")
                                       for r in base["readings"]]
                    row["status"] = "single"
                    row["flags"].append(f"only_model_{only}")
                result.append(row)
    return result


def attach_verifier(rows: list[dict], c_cols: dict) -> None:
    """Pair each disputed row with the verifier model's entry of the same column, by headword,
    and decide each disputed reading by majority (two of three models). Rows stay unchanged
    when the verifier did not read them."""
    bycol: dict[tuple[int, str], list[dict]] = {}
    for r in rows:
        bycol.setdefault((r["page"], r["side"]), []).append(r)
    for key, rs in bycol.items():
        ec = c_cols.get(key, [])
        sm = difflib.SequenceMatcher(None, [hkey(r) for r in rs], [hkey(e) for e in ec], autojunk=False)
        for op, i1, i2, j1, j2 in sm.get_opcodes():
            if op == "equal" or (op == "replace" and i2 - i1 == j2 - j1):
                for i, j in zip(range(i1, i2), range(j1, j2)):
                    rs[i]["_c"] = ec[j]
    for r in rows:
        c = r.pop("_c", None)
        if r["status"] == "agree":
            continue
        if not c:
            r["flags"].append("verifier_did_not_read")
            continue
        votes = {plain(x["latin"]) for x in c["readings"]}
        r["readings_verifier"] = [x["latin"] for x in c["readings"]]
        for x in r["readings"]:
            if x["status"] == "agree":
                continue
            pa = plain(x["latin_a"]) if x["latin_a"] else None
            pb = plain(x["latin_b"]) if x["latin_b"] else None
            x["resolved"] = "a" if pa and pa in votes else "b" if pb and pb in votes else "unresolved"
        if r.get("headword_b"):
            hb = plain(r["headword_b"])
            if hkey(c) == plain(re.sub(r"\([^)]*\)", "", r["headword_b"]).strip() or "~") and hkey(c) != hkey(r):
                r["headword"], r["headword_b"] = r["headword_b"], r["headword"]
                r["flags"].append("headword_set_by_verifier")


def finalize(rows: list[dict]) -> None:
    """Give every reading a final text and a confidence, and every entry a final status."""
    for r in rows:
        for x in r["readings"]:
            res = x.get("resolved")
            if x["status"] == "agree" or res == "a":
                x["final"], x["confidence"] = x["latin_a"], "high"
            elif res == "b":
                x["final"], x["confidence"] = x["latin_b"], "high"
            else:
                x["final"], x["confidence"] = x["latin_a"] or x["latin_b"], "low"
        if r["status"] == "agree":
            r["final_status"] = "agree"
        elif r["readings"] and all(x["confidence"] == "high" for x in r["readings"]) and not (
                r.get("headword_b") and "headword_set_by_verifier" not in r["flags"]):
            r["final_status"] = "resolved"
        else:
            r["final_status"] = "unresolved"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--a", required=True, help="extraction label of model A (its spelling is kept)")
    ap.add_argument("--b", required=True, help="extraction label of model B")
    ap.add_argument("--c", help="optional extraction label of a verifier model that read only the disputed slices")
    ap.add_argument("--out", required=True, help="name of the lexicon folder to write")
    a = ap.parse_args()
    base = Path(a.src) / "dictionary"
    ra = load_rows(base / "extraction" / a.a / "slices.jsonl")
    rb = load_rows(base / "extraction" / a.b / "slices.jsonl")
    ca, ga = stitch(ra)
    cb, gb = stitch(rb)
    rows = merge(ca, cb)
    if a.c:
        cc, gc = stitch(load_rows(base / "extraction" / a.c / "slices.jsonl"))
        attach_verifier(rows, cc)
    finalize(rows)

    out = base / "lexicon" / a.out
    out.mkdir(parents=True, exist_ok=True)
    disputed = sorted({s for r in rows if r["status"] != "agree" for s in r["slices"]})
    (out / "disputed_slices.txt").write_text("\n".join(disputed) + ("\n" if disputed else ""), encoding="utf-8")
    (out / "entries.jsonl").write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in rows) + "\n", encoding="utf-8")
    gaps = [dict(g, model="a") for g in ga] + [dict(g, model="b") for g in gb]
    (out / "gaps.jsonl").write_text("\n".join(json.dumps(g, ensure_ascii=False) for g in gaps) + ("\n" if gaps else ""), encoding="utf-8")
    n_read = sum(len(r["readings"]) for r in rows)
    rcount = {k: sum(1 for r in rows for x in r["readings"] if x["status"] == k) for k in ("agree", "near", "differ")}
    summary = {"model_a": a.a, "model_b": a.b, "entries": len(rows),
               "entry_status": {k: sum(1 for r in rows if r["status"] == k) for k in ("agree", "near", "check", "single")},
               "final_status": {k: sum(1 for r in rows if r["final_status"] == k) for k in ("agree", "resolved", "unresolved")},
               "disputed_slices": len(disputed), "verifier": a.c,
               "readings": n_read, "reading_status": rcount, "gaps": len(gaps),
               "flags": {f: sum(1 for r in rows if f in r["flags"]) for f in sorted({f for r in rows for f in r["flags"]})}}
    (out / "summary.json").write_text(json.dumps(summary, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(summary, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
