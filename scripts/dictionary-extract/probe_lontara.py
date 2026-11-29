#!/usr/bin/env python3
"""Probe: can a vision model read the printed Lontara glyphs of the dictionary into Unicode?

Sends the given slices to a model with a prompt that asks for the Lontara glyphs of each
Buginese word as Unicode Buginese characters (U+1A00 to U+1A1F), next to the Latin reading.
Prints how many of the returned strings stay inside the Buginese block, and writes the
replies so models can be compared. This only measures; it adds nothing to the lexicon.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import extract_columns as ec  # noqa: E402

PROMPT = """This is a slice of a page from a Dutch to Buginese word list printed in 1874. Each entry has a Dutch headword, then one or more Buginese words. Each Buginese word is printed first in Lontara script and then its Latin transliteration in parentheses.

For each Buginese word, give the Lontara glyphs as Unicode Buginese characters (the block U+1A00 to U+1A1F). Write each syllable as its consonant letter followed by the vowel sign if it has one (the vowel signs are combining characters placed after the consonant). Copy only what is printed. Do not add letters that Lontara does not write.

Return JSON only, with no commentary and no code fences:
{"entries":[{"headword":"string or null","readings":[{"lontara":"string","latin":"string"}]}]}
If you cannot make out the glyphs of a word, use null for its lontara. Never guess.
Do not use em dashes or en dashes."""


def in_block(s: str) -> bool:
    return bool(s) and all(0x1A00 <= ord(c) <= 0x1A1F for c in s if not c.isspace())


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--provider", default="runware")
    ap.add_argument("--api", default="openai")
    ap.add_argument("--model", required=True)
    ap.add_argument("--token-param", default="max_tokens")
    ap.add_argument("--slices", required=True, help="comma list like kb_0135_L_s1,kb_0135_L_s2")
    ap.add_argument("--label", required=True)
    a = ap.parse_args()
    cfg = argparse.Namespace(api=a.api, model=a.model, base=ec.PROVIDERS[a.provider]["base"], max_tokens=16384,
                             timeout=240, temperature=None, token_param=a.token_param)
    key = ec.read_key(ec.PROVIDERS[a.provider]["key_file"])
    out = Path(a.src) / "dictionary" / "lontara_probe"
    out.mkdir(parents=True, exist_ok=True)
    total = block_ok = 0
    results = {}
    for sid in a.slices.split(","):
        _, page, side, sl = sid.split("_")
        col = Path(a.src) / "dictionary" / "columns" / f"kb_{page}_{side}.webp"
        png = next(p for k, p, _ in ec.make_slices(col) if f"s{k}" == sl)
        text, usage = ec.call_model(cfg, key, png, None, PROMPT)
        s = re.sub(r"^```(?:json)?\s*|\s*```$", "", text.strip())
        i, j = s.find("{"), s.rfind("}")
        try:
            obj = json.loads(s[i:j + 1])
        except Exception as e:
            print(f"{sid}: reply is not JSON ({e}), usage {usage}")
            continue
        results[sid] = obj
        for e in obj.get("entries", []):
            for r in e.get("readings", []):
                total += 1
                block_ok += in_block(r.get("lontara") or "")
        print(f"{sid}: entries {len(obj.get('entries', []))}, usage {usage}")
    (out / f"{a.label}.json").write_text(json.dumps(results, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"readings {total}; lontara string valid Buginese block characters only: {block_ok}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
