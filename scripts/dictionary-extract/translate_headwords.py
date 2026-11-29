#!/usr/bin/env python3
"""Add English and Indonesian glosses to the Dutch headwords of a lexicon.

What is translated: the Dutch headword (and its bracketed note) that the 1874 dictionary
gives as the equivalent of the Buginese words. So the gloss is a machine translation of
that Dutch equivalent. It is NOT a definition of the Buginese word, and it does not
replace the Dutch text, which is kept untouched next to it.

Safety rules, as in extract_columns.py
  * cost guard (--max-usd), retries only for transient failures, resumable output,
    replies validated in code, keys read from a file and never printed.
  * A gloss is written only when the reply has the right item for the right number.
    Missing items are left out and retried on the next run, never filled by guessing.
  * The model may mark an item "unsure" (garbled or very old spelling). That mark is kept.

Input : <src>/dictionary/lexicon/<lexicon>/entries.jsonl
Output: <src>/dictionary/translations/<label>/glosses.jsonl
        <src>/dictionary/lexicon/<lexicon>/entries_glossed.jsonl   (entries with glosses added)
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import threading
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASES = {"runware": "https://api.runware.ai/v1", "coreweave": "https://api.inference.wandb.ai/v1"}
KEYS = {"runware": ROOT / "credentials" / "runware.txt", "coreweave": ROOT / "credentials" / "wandb-key.txt"}
TRANSIENT = {408, 409, 425, 429, 500, 502, 503, 504}
FATAL = {401, 402, 403}
BACKOFF = [5, 15, 45]
DASHES = ("\u2014", "\u2013")

PROMPT = """You are translating headwords of a Dutch to Buginese word list printed in 1874 (old Dutch spelling, for example "oe" for u, "ij"). For each numbered item give a short English gloss and a short Indonesian gloss of the Dutch headword.

Rules:
- A gloss is a few words, like a dictionary equivalent, not a definition or a sentence.
- An item can have a Dutch note in brackets after the pipe sign. Use it to choose the right sense, and include it in the gloss when it changes the meaning.
- Translate what the Dutch word means. Do not translate into or from Buginese.
- Indonesian must be standard modern Indonesian (Bahasa Indonesia baku), not Malay and not Dutch.
- If the headword is garbled or you cannot tell what it means, set both glosses to null and set unsure to true. If you can translate it but the old spelling makes you hesitate, translate and set unsure to true.
- Do not use em dashes or en dashes.

Return JSON only, with no commentary and no code fences, as an array with one object per item, in the same order:
[{"n":1,"en":"string or null","id":"string or null","unsure":false}]

Items (number | Dutch headword | note):
"""


def read_key(path: Path) -> str:
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            line = re.sub(r"^[A-Z][A-Z0-9_]*=", "", line).strip().strip('"').strip("'")
            if line:
                return line
    raise SystemExit(f"no key found in {path.name}")


class ApiError(Exception):
    def __init__(self, code: int, msg: str):
        super().__init__(f"HTTP {code}: {msg}")
        self.code = code


def chat(cfg, key: str, text: str, fh) -> tuple[str, dict]:
    url = BASES[cfg.provider].rstrip("/") + "/chat/completions"
    body = {"model": cfg.model, cfg.token_param: cfg.max_tokens, "messages": [{"role": "user", "content": text}]}
    headers = {"Authorization": f"Bearer {key}", "Content-Type": "application/json"}
    last = None
    for attempt in range(len(BACKOFF) + 1):
        try:
            req = urllib.request.Request(url, data=json.dumps(body).encode("utf-8"), headers=headers, method="POST")
            with urllib.request.urlopen(req, timeout=cfg.timeout) as r:
                data = json.loads(r.read().decode("utf-8"))
            u = data.get("usage", {})
            return ((data.get("choices") or [{}])[0].get("message", {}).get("content") or "",
                    {"in": u.get("prompt_tokens", 0), "out": u.get("completion_tokens", 0)})
        except urllib.error.HTTPError as e:
            msg = e.read().decode("utf-8", errors="replace")[:300].replace(key, "[key]")
            last = ApiError(e.code, msg)
            if e.code in TRANSIENT and attempt < len(BACKOFF):
                log(f"  transient HTTP {e.code}, retry {attempt + 1} in {BACKOFF[attempt]} s", fh)
                time.sleep(BACKOFF[attempt])
                continue
            raise last
        except (urllib.error.URLError, TimeoutError, ConnectionError) as e:
            last = ApiError(0, f"{type(e).__name__}: {e}")
            if attempt < len(BACKOFF):
                log(f"  network error, retry {attempt + 1} in {BACKOFF[attempt]} s", fh)
                time.sleep(BACKOFF[attempt])
                continue
            raise last
    raise last  # pragma: no cover


def log(msg: str, fh=None) -> None:
    line = time.strftime("%H:%M:%S ") + msg
    print(line, flush=True)
    if fh:
        fh.write(line + "\n")
        fh.flush()


def parse_reply(text: str, n_items: int) -> dict[int, dict]:
    """Return {n: gloss} for the items that are valid. Anything else is left out, not repaired."""
    s = re.sub(r"^```(?:json)?\s*|\s*```$", "", text.strip())
    i, j = s.find("["), s.rfind("]")
    if i < 0 or j <= i:
        return {}
    try:
        arr = json.loads(s[i:j + 1])
    except json.JSONDecodeError:
        return {}
    out: dict[int, dict] = {}
    for o in arr if isinstance(arr, list) else []:
        if not isinstance(o, dict) or not isinstance(o.get("n"), int) or not 1 <= o["n"] <= n_items or o["n"] in out:
            continue
        en, idn = o.get("en"), o.get("id")
        if (en is not None and not isinstance(en, str)) or (idn is not None and not isinstance(idn, str)):
            continue
        blob = (en or "") + (idn or "")
        if any(d in blob for d in DASHES):
            continue
        out[o["n"]] = {"en": en.strip() if en else None, "id": idn.strip() if idn else None,
                       "unsure": bool(o.get("unsure", False))}
    return out


def item_key(headword: str, note: str | None) -> str:
    return f"{headword}||{note or ''}"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--lexicon", required=True)
    ap.add_argument("--provider", choices=list(BASES), default="runware")
    ap.add_argument("--model", required=True)
    ap.add_argument("--label", required=True)
    ap.add_argument("--price-in", type=float, required=True)
    ap.add_argument("--price-out", type=float, required=True)
    ap.add_argument("--max-usd", type=float, default=3.0)
    ap.add_argument("--batch", type=int, default=60)
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--max-tokens", type=int, default=8192)
    ap.add_argument("--token-param", default="max_tokens", choices=["max_tokens", "max_completion_tokens"])
    ap.add_argument("--timeout", type=int, default=240)
    ap.add_argument("--limit", type=int, default=0, help="only the first N unique headwords (testing)")
    cfg = ap.parse_args()

    base = Path(cfg.src) / "dictionary"
    lex = base / "lexicon" / cfg.lexicon / "entries.jsonl"
    rows = [json.loads(l) for l in lex.read_text(encoding="utf-8").splitlines() if l.strip()]
    uniq: dict[str, dict] = {}
    for r in rows:
        if r["headword"]:
            uniq.setdefault(item_key(r["headword"], r.get("note")), {"headword": r["headword"], "note": r.get("note")})
    out = base / "translations" / cfg.label
    out.mkdir(parents=True, exist_ok=True)
    sheet = out / "glosses.jsonl"
    done: dict[str, dict] = {}
    if sheet.is_file():
        for l in sheet.read_text(encoding="utf-8").splitlines():
            if l.strip():
                g = json.loads(l)
                done[g["key"]] = g
    todo = [k for k in uniq if k not in done]
    if cfg.limit:
        todo = todo[: cfg.limit]
    fh = open(out / "run.log", "a", encoding="utf-8")
    batches = [todo[i:i + cfg.batch] for i in range(0, len(todo), cfg.batch)]
    log(f"{len(uniq)} unique headwords, {len(done)} already glossed, {len(todo)} to do in {len(batches)} batches", fh)

    if batches:
        key = read_key(KEYS[cfg.provider])
        lock = threading.Lock()
        st = {"spent": 0.0, "stop": None, "ok": 0, "missing": 0}

        def work(bn: int, ks: list[str]):
            if st["stop"]:
                return
            items = "\n".join(f"{n} | {uniq[k]['headword']} | {uniq[k]['note'] or ''}" for n, k in enumerate(ks, 1))
            try:
                text, usage = chat(cfg, key, PROMPT + items, fh)
            except ApiError as e:
                with lock:
                    log(f"batch {bn} failed: {e}", fh)
                    if e.code in FATAL:
                        st["stop"] = f"stopped on HTTP {e.code}"
                return
            cost = (usage["in"] * cfg.price_in + usage["out"] * cfg.price_out) / 1e6
            got = parse_reply(text, len(ks))
            with lock:
                st["spent"] += cost
                if st["spent"] >= cfg.max_usd and not st["stop"]:
                    st["stop"] = f"cost guard: spent ${st['spent']:.3f} reached ${cfg.max_usd}"
                with sheet.open("a", encoding="utf-8") as f:
                    for n, k in enumerate(ks, 1):
                        if n in got:
                            f.write(json.dumps({"key": k, **uniq[k], **got[n], "model": cfg.model, "batch": bn},
                                               ensure_ascii=False) + "\n")
                            st["ok"] += 1
                        else:
                            st["missing"] += 1
                log(f"batch {bn}: {len(got)}/{len(ks)} items valid, spent ${st['spent']:.3f}", fh)

        with ThreadPoolExecutor(max_workers=cfg.workers) as ex:
            for f in as_completed([ex.submit(work, i, ks) for i, ks in enumerate(batches, 1)]):
                f.result()
        log(f"finished: glossed {st['ok']}, left for a rerun {st['missing']}, spent ${st['spent']:.3f}", fh)
        if st["stop"]:
            log(st["stop"], fh)
        for l in sheet.read_text(encoding="utf-8").splitlines():
            if l.strip():
                g = json.loads(l)
                done[g["key"]] = g

    glossed = 0
    outp = base / "lexicon" / cfg.lexicon / "entries_glossed.jsonl"
    with outp.open("w", encoding="utf-8") as f:
        for r in rows:
            g = done.get(item_key(r["headword"], r.get("note"))) if r["headword"] else None
            if g:
                r["gloss_en"], r["gloss_id"], r["gloss_unsure"] = g["en"], g["id"], g["unsure"]
                r["gloss_source"] = f"machine translation of the Dutch headword by {g['model']}"
                glossed += 1
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    log(f"wrote {outp.name}: {glossed} of {len(rows)} entries have glosses", fh)
    return 0


if __name__ == "__main__":
    sys.exit(main())
