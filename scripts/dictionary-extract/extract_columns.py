#!/usr/bin/env python3
"""Read dictionary column images with a vision model and save structured entries.

Each column image (made by split_dictionary_columns.py) is cut into slices at blank
rows so that every slice stays legible after a model downsizes it. Each slice is sent
to a model, which returns JSON: Dutch headwords and the Latin transliteration of each
Buginese word. The Lontara glyphs are deliberately not transcribed; they will be
generated from the Latin reading by the orthography engine, and the page image stays
as the evidence.

Safety rules built in
  * A cost guard stops the run before it passes --max-usd (computed from the token
    counts the API returns and the prices you pass).
  * Retries are only for transient failures (rate limit, timeout, 5xx), at most 3,
    with the wait logged. Auth, billing, location, and bad-request errors stop at once.
  * Output is validated in code. A reply that is not the expected JSON is saved raw
    and marked failed, never repaired by guessing.
  * Re-running skips slices already done. Nothing is overwritten without --force.
  * API keys are read from a file and never printed or logged.

Output under <src>/dictionary/extraction/<label>/
  slices.jsonl      one row per slice (status, entries, usage, cost, issues)
  raw/<slice>.txt   the model's reply as received
  run.log           what happened
"""
from __future__ import annotations

import argparse
import base64
import io
import json
import math
import re
import sys
import threading
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
PROVIDERS = {
    "runware": {"base": "https://api.runware.ai/v1", "key_file": ROOT / "credentials" / "runware.txt"},
    "coreweave": {"base": "https://api.inference.wandb.ai/v1", "key_file": ROOT / "credentials" / "wandb-key.txt"},
}
TRANSIENT = {408, 409, 425, 429, 500, 502, 503, 504, 520, 521, 522, 523, 524, 529}  # 52x: proxy or origin hiccups
FATAL = {401, 402, 403}
BACKOFF = [5, 15, 45]
MAX_SLICE_EDGE = 1100  # target slice height, well below the size at which common models downscale

PROMPT = """You are transcribing one slice of a page from a Dutch to Buginese word list printed in 1874.
Each entry has a Dutch headword (sometimes followed by a Dutch note in parentheses), a comma, and then one or more Buginese words. Every Buginese word appears twice: first in Lontara script, then its Latin transliteration in parentheses, sometimes followed by "N°." and a number (a variant number). An entry can run over several lines. The slice may start in the middle of an entry and may end in the middle of an entry.

Ignore the Lontara glyphs completely. Do not try to transcribe them.

Return JSON only, with no commentary and no code fences, in exactly this shape:
{"entries":[{"headword":"string or null","note":"string or null","continuation":false,"readings":[{"latin":"string","variant":null,"uncertain":false}]}]}

Rules:
- headword: the Dutch word exactly as printed, in the old spelling (for example "oe", "ij"). Use null and set continuation to true only for text at the top of the slice that continues an entry begun above the slice.
- note: a Dutch note in parentheses that belongs to the headword, without the parentheses, otherwise null.
- readings: one item per Buginese word, in the printed order. latin is the transliteration inside the parentheses, without the parentheses and without the "N°." part. variant is the integer after "N°." or null.
- Keep the letters exactly as printed. Write a printed diacritic as a combining character only if you are sure of it, otherwise leave it out.
- Set uncertain to true for any reading in which a letter is hard to read. Never guess text that you cannot see.
- Do not include the page number, the running header, or ornaments.
- Do not use em dashes or en dashes in any text you write."""


def log(msg: str, fh=None) -> None:
    line = time.strftime("%H:%M:%S ") + msg
    print(line, flush=True)
    if fh:
        fh.write(line + "\n")
        fh.flush()


def read_key(path: Path) -> str:
    """First non-empty, non-comment line; drops an optional NAME= prefix and quotes. Never printed."""
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        line = re.sub(r"^[A-Z][A-Z0-9_]*=", "", line).strip().strip('"').strip("'")
        if line:
            return line
    raise SystemExit(f"no key found in {path.name}")


def parse_pages(spec: str) -> list[int]:
    pages: set[int] = set()
    for chunk in spec.split(","):
        chunk = chunk.strip()
        if "-" in chunk:
            a, b = chunk.split("-", 1)
            pages.update(range(int(a), int(b) + 1))
        elif chunk:
            pages.add(int(chunk))
    return sorted(pages)


def cut_rows(gray: np.ndarray, n: int) -> list[int]:
    """Row positions that cut the image into n parts at the emptiest rows near equal splits."""
    h = gray.shape[0]
    ink = np.convolve((gray < 140).sum(axis=1).astype(float), np.ones(9) / 9, mode="same")
    cuts = [0]
    win = int(0.10 * h)
    quiet_level = max(2.0, 0.02 * float(ink.max()))
    for k in range(1, n):
        target = round(h * k / n)
        lo = max(cuts[-1] + 50, target - win)
        hi = min(h - 50, target + win)
        seg = ink[lo:hi]
        quiet = np.flatnonzero(seg <= quiet_level)
        if len(quiet):  # the blank row closest to the equal split
            cuts.append(lo + int(quiet[np.argmin(np.abs(quiet + lo - target))]))
        else:
            cuts.append(lo + int(np.argmin(seg)))
    cuts.append(h)
    return cuts


def make_slices(path: Path) -> list[tuple[int, bytes, tuple[int, int]]]:
    img = Image.open(path).convert("L")
    a = np.asarray(img)
    n = max(2, math.ceil(img.height / MAX_SLICE_EDGE))
    cuts = cut_rows(a, n)
    out = []
    for i in range(n):
        part = img.crop((0, cuts[i], img.width, cuts[i + 1]))
        buf = io.BytesIO()
        part.save(buf, "PNG")
        out.append((i + 1, buf.getvalue(), part.size))
    return out


class ApiError(Exception):
    def __init__(self, code: int, message: str):
        super().__init__(f"HTTP {code}: {message}")
        self.code = code


def post_json(url: str, headers: dict, body: dict, timeout: int):
    req = urllib.request.Request(url, data=json.dumps(body).encode("utf-8"), headers=headers, method="POST")
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read().decode("utf-8"))


def call_model(cfg: argparse.Namespace, key: str, png: bytes, fh, prompt: str = PROMPT) -> tuple[str, dict]:
    b64 = base64.b64encode(png).decode("ascii")
    if cfg.api == "anthropic":
        url = cfg.base.rstrip("/") + "/messages"
        headers = {"Authorization": f"Bearer {key}", "Content-Type": "application/json",
                   "anthropic-version": "2023-06-01"}
        body = {"model": cfg.model, "max_tokens": cfg.max_tokens,
                "messages": [{"role": "user", "content": [
                    {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": b64}},
                    {"type": "text", "text": prompt}]}]}
    else:
        url = cfg.base.rstrip("/") + "/chat/completions"
        headers = {"Authorization": f"Bearer {key}", "Content-Type": "application/json"}
        body = {"model": cfg.model, cfg.token_param: cfg.max_tokens,
                "messages": [{"role": "user", "content": [
                    {"type": "text", "text": prompt},
                    {"type": "image_url", "image_url": {"url": f"data:image/png;base64,{b64}"}}]}]}
    if cfg.temperature is not None:  # some models reject this parameter, so it is only sent on request
        body["temperature"] = cfg.temperature
    if getattr(cfg, "reasoning_effort", None) and cfg.api == "openai":
        body["reasoning_effort"] = cfg.reasoning_effort
    last = None
    for attempt in range(len(BACKOFF) + 1):
        try:
            data = post_json(url, headers, body, cfg.timeout)
            break
        except urllib.error.HTTPError as e:
            msg = e.read().decode("utf-8", errors="replace")[:400].replace(key, "[key]")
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
    else:
        raise last  # pragma: no cover
    if cfg.api == "anthropic":
        text = "".join(b.get("text", "") for b in data.get("content", []) if b.get("type") == "text")
        u = data.get("usage", {})
        usage = {"in": u.get("input_tokens", 0), "out": u.get("output_tokens", 0)}
    else:
        text = (data.get("choices") or [{}])[0].get("message", {}).get("content") or ""
        u = data.get("usage", {})
        pin, comp = u.get("prompt_tokens", 0), u.get("completion_tokens", 0)
        # Some providers report hidden reasoning tokens apart from completion_tokens, and bill them.
        # total - prompt covers both styles, so the cost guard sees what is really charged.
        out_tokens = max(comp, (u.get("total_tokens") or 0) - pin)
        usage = {"in": pin, "out": out_tokens,
                 "reasoning": (u.get("completion_tokens_details") or {}).get("reasoning_tokens", 0)}
        if "cost" in u:
            usage["reported_cost"] = u["cost"]
    return text, usage


DASHES = ("\u2014", "\u2013")


def validate(text: str) -> tuple[list[dict] | None, list[str]]:
    """Parse and check the reply. Returns (entries or None, issues). Never repairs content."""
    issues: list[str] = []
    s = text.strip()
    s = re.sub(r"^```(?:json)?\s*|\s*```$", "", s)
    i, j = s.find("{"), s.rfind("}")
    if i < 0 or j <= i:
        return None, ["no JSON object in the reply"]
    try:
        obj = json.loads(s[i:j + 1])
    except json.JSONDecodeError as e:
        return None, [f"invalid JSON: {e}"]
    ents = obj.get("entries") if isinstance(obj, dict) else None
    if not isinstance(ents, list):
        return None, ["JSON has no entries list"]
    clean = []
    for n, e in enumerate(ents):
        if not isinstance(e, dict):
            issues.append(f"entry {n} is not an object")
            continue
        head, note = e.get("headword"), e.get("note")
        reads = e.get("readings")
        if head is not None and not isinstance(head, str):
            issues.append(f"entry {n}: headword is not a string")
            continue
        if not isinstance(reads, list):
            issues.append(f"entry {n}: readings is not a list")
            continue
        rr = []
        for k, r in enumerate(reads):
            if not isinstance(r, dict) or not isinstance(r.get("latin"), str) or not r["latin"].strip():
                issues.append(f"entry {n} reading {k}: no latin text")
                continue
            v = r.get("variant")
            rr.append({"latin": r["latin"].strip(), "variant": v if isinstance(v, int) else None,
                       "uncertain": bool(r.get("uncertain", False))})
        clean.append({"headword": head.strip() if isinstance(head, str) and head.strip() else None,
                      "note": note.strip() if isinstance(note, str) and note.strip() else None,
                      "continuation": bool(e.get("continuation", False)), "readings": rr})
    blob = json.dumps(clean, ensure_ascii=False)
    if any(d in blob for d in DASHES):
        issues.append("an em or en dash appears in the output")
    return clean, issues


LONTARA_PROMPT = """This is a slice of a page from a Dutch to Buginese word list printed in 1874. Each entry has a Dutch headword, then one or more Buginese words printed in Lontara script, each followed by its Latin transliteration in brackets. An entry can run over several lines. The slice may start or end in the middle of an entry.

Your task is only the Lontara script. For each Buginese word, in the printed order, transcribe the glyphs into Unicode Buginese characters (the block U+1A00 to U+1A1F). Write each syllable as its consonant letter followed by the vowel sign if it has one (vowel signs are combining characters placed after the consonant). Copy only the glyphs that are printed. Do not add letters that the script does not write.

Return JSON only, with no commentary and no code fences, in exactly this shape:
{"entries":[{"headword":"string or null","continuation":false,"lontara":["string or null"]}]}

Rules:
- headword is the Dutch word as printed. Use null and set continuation to true only for words at the top of the slice that continue an entry begun above it.
- lontara has one string per Buginese word in the printed order. Use null for a word whose glyphs you cannot make out. Never guess.
- Do not use em dashes or en dashes."""


def validate_lontara(text: str) -> tuple[list[dict] | None, list[str]]:
    """Parse the Lontara-only reply. A string with a character outside U+1A00 to U+1A1F is
    recorded as an issue and stored as null; it is never cleaned up."""
    issues: list[str] = []
    s = re.sub(r"^```(?:json)?\s*|\s*```$", "", text.strip())
    i, j = s.find("{"), s.rfind("}")
    if i < 0 or j <= i:
        return None, ["no JSON object in the reply"]
    try:
        obj = json.loads(s[i:j + 1])
    except json.JSONDecodeError as e:
        return None, [f"invalid JSON: {e}"]
    ents = obj.get("entries") if isinstance(obj, dict) else None
    if not isinstance(ents, list):
        return None, ["JSON has no entries list"]
    clean = []
    for n, e in enumerate(ents):
        if not isinstance(e, dict) or not isinstance(e.get("lontara"), list):
            issues.append(f"entry {n}: bad shape")
            continue
        head = e.get("headword")
        words = []
        for k, w in enumerate(e["lontara"]):
            if w is None:
                words.append(None)
            elif isinstance(w, str) and w.strip() and all(0x1A00 <= ord(c) <= 0x1A1F for c in w.strip()):
                words.append(w.strip())
            else:
                issues.append(f"entry {n} word {k}: not Buginese block characters")
                words.append(None)
        clean.append({"headword": head.strip() if isinstance(head, str) and head.strip() else None,
                      "note": None, "continuation": bool(e.get("continuation", False)), "lontara": words})
    return clean, issues


TASKS = {"latin": (PROMPT, validate), "lontara": (LONTARA_PROMPT, validate_lontara)}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--task", choices=list(TASKS), default="latin",
                    help="latin: headwords and Latin readings. lontara: only the Lontara glyphs, "
                         "asked without the Latin so that the two readings stay independent")
    ap.add_argument("--src", default=r"E:\pre-project\lagaligo-processed")
    ap.add_argument("--provider", choices=list(PROVIDERS), required=True)
    ap.add_argument("--api", choices=["openai", "anthropic"], default="openai")
    ap.add_argument("--model", required=True)
    ap.add_argument("--label", help="output folder name (default: provider_model)")
    ap.add_argument("--pages", default="2-208")
    ap.add_argument("--sides", default="L,R")
    ap.add_argument("--limit", type=int, default=0, help="only the first N columns (testing)")
    ap.add_argument("--price-in", type=float, help="USD per 1M input tokens")
    ap.add_argument("--price-out", type=float, help="USD per 1M output tokens")
    ap.add_argument("--max-usd", type=float, default=1.0, help="stop before this spend")
    ap.add_argument("--workers", type=int, default=3)
    ap.add_argument("--max-tokens", type=int, default=4096)
    ap.add_argument("--temperature", type=float, default=None, help="only sent if given")
    ap.add_argument("--reasoning-effort", choices=["minimal", "low", "medium", "high"], default=None,
                    help="openai format only, sent if given. Lowers hidden reasoning, which costs tokens and can use "
                         "up the whole output limit and leave an empty reply")
    ap.add_argument("--token-param", default="max_tokens", choices=["max_tokens", "max_completion_tokens"],
                    help="name of the output limit parameter (openai format). Some models accept only the second")
    ap.add_argument("--timeout", type=int, default=240)
    ap.add_argument("--key-file")
    ap.add_argument("--slice-list", help="text file with one slice id per line (for example kb_0135_L_s2). "
                                         "Only these slices are read. Used to send disputed slices to a stronger model")
    ap.add_argument("--dry-run", action="store_true", help="cut slices and show the plan, call nothing")
    ap.add_argument("--force", action="store_true")
    cfg = ap.parse_args()
    cfg.base = PROVIDERS[cfg.provider]["base"]

    src = Path(cfg.src)
    cols = src / "dictionary" / "columns"
    label = cfg.label or re.sub(r"[^A-Za-z0-9._-]+", "-", f"{cfg.provider}_{cfg.model}")
    out = src / "dictionary" / "extraction" / label
    (out / "raw").mkdir(parents=True, exist_ok=True)
    fh = open(out / "run.log", "a", encoding="utf-8")

    only: set[str] | None = None
    if cfg.slice_list:
        only = {ln.strip() for ln in Path(cfg.slice_list).read_text(encoding="utf-8").splitlines() if ln.strip()}
        plan = sorted({(int(i.split("_")[1]), i.split("_")[2]) for i in only})
    else:
        plan = [(p, s) for p in parse_pages(cfg.pages) for s in cfg.sides.split(",")]
    if cfg.limit:
        plan = plan[: cfg.limit]
    sheet = out / "slices.jsonl"
    done: dict[str, dict] = {}
    if sheet.is_file() and not cfg.force:
        for ln in sheet.read_text(encoding="utf-8").splitlines():
            if ln.strip():
                r = json.loads(ln)
                if r.get("status") == "ok":
                    done[r["id"]] = r

    tasks = []
    for p, s in plan:
        path = cols / f"kb_{p:04d}_{s}.webp"
        if not path.is_file():
            log(f"missing column image {path.name}, not processed", fh)
            continue
        for k, png, size in make_slices(path):
            sid = f"kb_{p:04d}_{s}_s{k}"
            if sid in done or (only is not None and sid not in only):
                continue
            tasks.append({"id": sid, "page": p, "side": s, "slice": k, "png": png, "size": size})

    est_in = sum(t["size"][0] * t["size"][1] / 750 for t in tasks)
    log(f"{len(plan)} columns, {len(tasks)} slices to do, {len(done)} already done. "
        f"Image tokens, rough estimate {est_in:,.0f} (width x height / 750)", fh)
    if cfg.dry_run:
        d = out / "_dry"
        d.mkdir(exist_ok=True)
        for t in tasks[:6]:
            (d / f"{t['id']}.png").write_bytes(t["png"])
        log(f"dry run: sample slices written to {d}", fh)
        return 0
    if not tasks:
        log("nothing to do", fh)
        return 0
    if cfg.price_in is None or cfg.price_out is None:
        raise SystemExit("pass --price-in and --price-out so the cost guard can work")

    key = read_key(Path(cfg.key_file) if cfg.key_file else PROVIDERS[cfg.provider]["key_file"])
    lock = threading.Lock()
    state = {"spent": 0.0, "stop": None, "ok": 0, "failed": 0, "tin": 0, "tout": 0, "skipped": 0}

    def work(t: dict) -> dict | None:
        if state["stop"]:
            with lock:
                state["skipped"] += 1
            return None
        row = {"id": t["id"], "page": t["page"], "side": t["side"], "slice": t["slice"],
               "model": cfg.model, "provider": cfg.provider, "status": "failed", "entries": [], "issues": []}
        t0 = time.time()
        try:
            task_prompt, task_validate = TASKS[cfg.task]
            text, usage = call_model(cfg, key, t["png"], fh, task_prompt)
            cost = (usage["in"] * cfg.price_in + usage["out"] * cfg.price_out) / 1e6
            row.update(usage=usage, cost_usd=round(cost, 6), seconds=round(time.time() - t0, 1), task=cfg.task)
            (out / "raw" / f"{t['id']}.txt").write_text(text, encoding="utf-8")
            entries, issues = task_validate(text)
            row["issues"] = issues
            if entries is not None:
                row.update(status="ok", entries=entries)
            with lock:
                state["spent"] += cost
                state["tin"] += usage["in"]
                state["tout"] += usage["out"]
                if state["spent"] >= cfg.max_usd and not state["stop"]:
                    state["stop"] = f"cost guard: spent ${state['spent']:.3f} reached the limit ${cfg.max_usd}"
        except ApiError as e:
            row["issues"] = [str(e)]
            if e.code in FATAL:
                with lock:
                    state["stop"] = f"stopped on HTTP {e.code} (not retried): {e}"
        except Exception as e:  # recorded on the row, never silent
            row["issues"] = [f"{type(e).__name__}: {e}"]
        with lock:
            state["ok" if row["status"] == "ok" else "failed"] += 1
            with sheet.open("a", encoding="utf-8") as f:
                f.write(json.dumps(row, ensure_ascii=False) + "\n")
            n = state["ok"] + state["failed"]
            if n % 10 == 0 or row["status"] != "ok":
                log(f"{n}/{len(tasks)} {row['id']} {row['status']} spent ${state['spent']:.3f}"
                    + (f" issues: {row['issues'][:1]}" if row["issues"] else ""), fh)
        return row

    with ThreadPoolExecutor(max_workers=cfg.workers) as ex:
        for f in as_completed([ex.submit(work, t) for t in tasks]):
            f.result()

    log(f"finished: ok {state['ok']}, failed {state['failed']}, not started {state['skipped']}, "
        f"tokens in {state['tin']:,} out {state['tout']:,}, spent ${state['spent']:.3f}", fh)
    if state["stop"]:
        log(state["stop"], fh)
    cols_done = max(1, (state["ok"] + state["failed"]) / max(1, len(tasks) / max(1, len(plan))))
    log(f"cost per column about ${state['spent'] / cols_done:.4f}; for 414 columns about "
        f"${state['spent'] / cols_done * 414:.2f} (an estimate from this run)", fh)
    return 1 if (state["failed"] or state["stop"]) else 0


if __name__ == "__main__":
    sys.exit(main())
