#!/usr/bin/env python3
"""Split one continuous recording into one WAV per Lontara syllable.

The speaker reads the syllables in the order of resources/lontara-letters/letters.csv
(KA: a i u e o ae, then GA, and so on), pausing between them. The script finds the
pauses, checks that the number of spoken pieces equals the number of expected
syllables, and only then writes files named {key}.wav (ka_a.wav, ka_i.wav, ...).

If the count does not match, NOTHING is written to audio/. A debug report and a
waveform picture are written to _split_debug/ so the cause can be seen (a repeated
take, a syllable that merged with the next, a cough). The script never guesses.

Outputs under --out:
  audio/{key}.wav          16-bit mono, original sample rate, 5 ms fades
  audio_manifest.csv       key, source file, start, end, duration, peak, flag, sha256
  review.html              one audio player per syllable, for listening before approval
  _split_debug/            only on mismatch or --dry-run

Nothing here judges pronunciation. A Lontara speaker must listen to review.html
and approve each clip. The manifest marks every clip as audio_source=human.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import html
import os
import shutil
import subprocess
import sys
import wave
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
FRAME_MS = 10
DEFAULT_MARGIN_DB = 12.0
DEFAULT_GAP_S = 0.30
MIN_DUR_S = 0.12
ABS_FLOOR_DB = -55.0
# Unicode letter names that begin with a nasal sound (see letters.csv, column consonant).
NASAL_INITIAL = {"MA", "MPA", "NA", "NRA", "NGA", "NGKA", "NYA", "NYCA"}
MARGINS = [12, 10, 14, 8, 16, 18, 20]
GAPS = [0.30, 0.25, 0.35, 0.20, 0.40, 0.50, 0.60, 0.15, 0.70, 0.80]


def find_tool(name: str, override: str | None) -> str:
    path = override or shutil.which(name)
    if not path:
        raise SystemExit(f"{name} not found on PATH. Install ffmpeg or pass --ffmpeg and --ffprobe.")
    return path


def probe_rate(ffprobe: str, src: Path) -> int:
    r = subprocess.run(
        [ffprobe, "-v", "error", "-select_streams", "a:0", "-show_entries", "stream=sample_rate",
         "-of", "csv=p=0", str(src)], capture_output=True, text=True)
    if r.returncode != 0 or not r.stdout.strip().isdigit():
        raise SystemExit(f"cannot read the sample rate of {src}: {r.stderr.strip()}")
    return int(r.stdout.strip())


def decode(ffmpeg: str, src: Path, sr: int) -> np.ndarray:
    r = subprocess.run(
        [ffmpeg, "-v", "error", "-i", str(src), "-f", "s16le", "-ac", "1", "-ar", str(sr), "-"],
        capture_output=True)
    if r.returncode != 0:
        raise SystemExit(f"ffmpeg failed to decode {src}: {r.stderr.decode(errors='replace').strip()}")
    return np.frombuffer(r.stdout, dtype=np.int16)


def frame_db(x: np.ndarray, sr: int) -> tuple[np.ndarray, float]:
    n = int(sr * FRAME_MS / 1000)
    m = len(x) // n
    f = x[: m * n].astype(np.float32) / 32768.0
    rms = np.sqrt((f.reshape(m, n) ** 2).mean(axis=1) + 1e-12)
    return 20 * np.log10(rms + 1e-9), n / sr


def find_segments(db: np.ndarray, frame_s: float, margin_db: float, gap_s: float) -> list[list[int]]:
    thr = max(float(np.percentile(db, 10)) + margin_db, ABS_FLOOR_DB)
    active = db > thr
    runs: list[list[int]] = []
    start = None
    for i, a in enumerate(active):
        if a and start is None:
            start = i
        elif not a and start is not None:
            runs.append([start, i])
            start = None
    if start is not None:
        runs.append([start, len(active)])
    merged: list[list[int]] = []
    for r in runs:
        if merged and (r[0] - merged[-1][1]) * frame_s < gap_s:
            merged[-1][1] = r[1]
        else:
            merged.append(r[:])
    return [r for r in merged if (r[1] - r[0]) * frame_s >= MIN_DUR_S]


def choose_segments(db, frame_s, expected, margin_db, gap_s, search):
    segs = find_segments(db, frame_s, margin_db, gap_s)
    if len(segs) == expected or not search:
        return segs, margin_db, gap_s, 1 if len(segs) == expected else 0
    hits = []
    for m in MARGINS:
        for g in GAPS:
            s = find_segments(db, frame_s, m, g)
            if len(s) == expected:
                hits.append((m, g, s))
    if hits:
        m, g, s = hits[0]
        return s, m, g, len(hits)
    return segs, margin_db, gap_s, 0


def refine_segments(db, segs, start_db, end_db):
    """Trim each piece relative to its own peak, strict at the start, lenient at the end.

    A low steady noise (breath, room hum) just above the global threshold can
    make a piece start seconds before the syllable. The start is moved to the
    first frame within start_db of the piece's peak. The end is moved to the
    last frame within end_db of the peak, which is larger so that the decaying
    tail of a syllable is kept. A value <= 0 disables trimming at that side.
    """
    out = []
    for a, b in segs:
        seg = db[a:b]
        peak = float(seg.max())
        na, nb = a, b
        if start_db > 0:
            idx = np.nonzero(seg > peak - start_db)[0]
            if len(idx):
                na = a + int(idx[0])
        if end_db > 0:
            idx = np.nonzero(seg > peak - end_db)[0]
            if len(idx):
                nb = a + int(idx[-1]) + 1
        out.append([na, max(nb, na + 1)])
    return out


def smooth_db(db: np.ndarray, k: int = 5) -> np.ndarray:
    power = 10 ** (db / 10)
    return 10 * np.log10(np.convolve(power, np.ones(k) / k, mode="same") + 1e-12)


def pick_peaks(db, frame_s, expected, min_dist_s, start_db, end_db, window_s=2.0, tol_s=0.15):
    """Pick the `expected` most prominent energy peaks, one per spoken syllable.

    Threshold-and-gap methods can be fooled: a click makes an extra piece and two
    syllables spoken close together make one piece, and the two errors cancel in
    the count. Peaks do not have that weakness, because every syllable has its own
    energy peak even when the pause is short, and a click or a steady noise
    plateau has a small prominence.

    Returns (segments as [start, end] frames, gap_db) where gap_db is the
    prominence difference between the last accepted peak and the best rejected
    one. A small gap means the choice is ambiguous.
    """
    env = smooth_db(db)
    n = len(env)
    w = int(window_s / frame_s)
    cand = [i for i in range(1, n - 1) if env[i] > env[i - 1] and env[i] >= env[i + 1]]
    prom = {}
    for i in cand:
        h = env[i]
        def side(rng):
            low = h
            for j in rng:
                if env[j] > h:
                    break
                low = min(low, env[j])
            return low
        lo = side(range(i - 1, max(-1, i - w - 1), -1))
        hi = side(range(i + 1, min(n, i + w + 1)))
        prom[i] = h - max(lo, hi)
    order = sorted(cand, key=lambda i: -prom[i])
    min_dist = int(min_dist_s / frame_s)
    accepted: list[int] = []
    rejected_prom = None
    for i in order:
        if any(abs(i - a) < min_dist for a in accepted):
            continue
        if len(accepted) < expected:
            accepted.append(i)
        else:
            rejected_prom = prom[i]
            break
    accepted.sort()
    if len(accepted) < expected:
        return [[p, p + 1] for p in accepted], 0.0
    gap_db = prom[order[0]] if rejected_prom is None else min(prom[p] for p in accepted) - rejected_prom

    segs = []
    reach_l, reach_r = int(0.6 / frame_s), int(1.0 / frame_s)
    tol = int(tol_s / frame_s)

    def walk(p, step, thr, stop, reach):
        """Move from the peak while energy stays above thr. A dip below thr shorter
        than tol_s is bridged, so a prenasalized syllable (nasal, short closure,
        vowel) is kept whole instead of being cut at the closure."""
        last, below, k = p, 0, p
        while True:
            k += step
            if k < 0 or k >= n or (k - stop) * step > 0 or abs(k - p) > reach:
                break
            if env[k] > thr:
                last, below = k, 0
            else:
                below += 1
                if below > tol:
                    break
        return last

    for k, p in enumerate(accepted):
        left_lim = accepted[k - 1] if k else 0
        right_lim = accepted[k + 1] if k + 1 < len(accepted) else n - 1
        lv = left_lim + int(np.argmin(env[left_lim:p + 1])) if k else 0
        rv = p + int(np.argmin(env[p:right_lim + 1])) if k + 1 < len(accepted) else n - 1
        j = walk(p, -1, env[p] - start_db, lv, reach_l)
        e = walk(p, 1, env[p] - end_db, rv, reach_r)
        segs.append([j, e + 1])
    return segs, float(gap_db)


def padded_bounds(segs, frame_s, total_s, pad_s, lead_s=None):
    """Pad each piece. lead_s[i] (default pad_s) is the padding before piece i,
    longer for nasal-initial syllables whose soft murmur is hard to detect."""
    out = []
    for i, (a, b) in enumerate(segs):
        s, e = a * frame_s, b * frame_s
        lead = lead_s[i] if lead_s else pad_s
        left = (segs[i - 1][1] * frame_s + s) / 2 if i else 0.0
        right = (e + segs[i + 1][0] * frame_s) / 2 if i + 1 < len(segs) else total_s
        out.append((max(left, s - lead), min(right, e + pad_s)))
    return out


def write_wav(path: Path, data: np.ndarray, sr: int) -> bytes:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    with wave.open(str(tmp), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(data.astype(np.int16).tobytes())
    os.replace(tmp, path)
    return path.read_bytes()


def clip_audio(x, sr, s, e, normalize_dbfs):
    seg = x[int(s * sr): int(e * sr)].astype(np.float32)
    fade = min(int(0.005 * sr), len(seg) // 2)
    if fade > 0:
        ramp = np.linspace(0.0, 1.0, fade, dtype=np.float32)
        seg[:fade] *= ramp
        seg[-fade:] *= ramp[::-1]
    peak = float(np.abs(seg).max()) / 32768.0 if len(seg) else 0.0
    if normalize_dbfs is not None and peak > 0:
        seg *= (10 ** (normalize_dbfs / 20.0)) / peak
        peak = 10 ** (normalize_dbfs / 20.0)
    return np.clip(seg, -32768, 32767).astype(np.int16), peak


def read_expected(letters_csv: Path, first_key: str | None, count: int | None):
    with letters_csv.open(encoding="utf-8-sig", newline="") as f:
        rows = [r for r in csv.DictReader(f) if r["audio_file"]]
    if first_key:
        keys = [r["key"] for r in rows]
        if first_key not in keys:
            raise SystemExit(f"--first-key {first_key} is not an audio row of {letters_csv}")
        rows = rows[keys.index(first_key):]
    if count:
        rows = rows[:count]
    return rows


def debug_outputs(out: Path, x, sr, segs, frame_s, label_keys):
    dbg = out / "_split_debug"
    dbg.mkdir(parents=True, exist_ok=True)
    total = len(x) / sr
    with (dbg / "segments_report.csv").open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["n", "start_s", "end_s", "duration_s"])
        for i, (a, b) in enumerate(segs, 1):
            w.writerow([i, round(a * frame_s, 3), round(b * frame_s, 3), round((b - a) * frame_s, 3)])
    try:
        import matplotlib
        matplotlib.use("Agg")
        import matplotlib.pyplot as plt
        per = 20
        panels = max(1, -(-len(segs) // per))
        fig, axes = plt.subplots(panels, 1, figsize=(16, 2.2 * panels), squeeze=False)
        step = max(1, sr // 2000)
        t = np.arange(0, len(x), step) / sr
        y = x[::step] / 32768.0
        for p in range(panels):
            ax = axes[p][0]
            chunk = segs[p * per:(p + 1) * per]
            if not chunk:
                continue
            lo, hi = chunk[0][0] * frame_s - 0.3, chunk[-1][1] * frame_s + 0.3
            m = (t >= lo) & (t <= hi)
            ax.plot(t[m], y[m], linewidth=0.5)
            for j, (a, b) in enumerate(chunk, p * per):
                ax.axvspan(a * frame_s, b * frame_s, alpha=0.25)
                ax.text(a * frame_s, 0.85, label_keys[j] if j < len(label_keys) else f"#{j + 1}",
                        fontsize=6, rotation=90, va="top")
            ax.set_xlim(lo, hi)
            ax.set_ylim(-1, 1)
        fig.tight_layout()
        fig.savefig(dbg / "segments.png", dpi=110)
        plt.close(fig)
    except Exception as exc:
        print(f"note: waveform picture skipped ({type(exc).__name__}: {exc})")
    return dbg


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--input", required=True, help="the continuous recording (wav, mp3, m4a, ...)")
    ap.add_argument("--letters", default=str(ROOT / "resources" / "lontara-letters" / "letters.csv"))
    ap.add_argument("--out", default=str(ROOT / "resources" / "lontara-letters"))
    ap.add_argument("--first-key", help="key of the first syllable in this recording (default: first row)")
    ap.add_argument("--count", type=int, help="number of syllables in this recording (default: all remaining)")
    ap.add_argument("--speaker-code", default="A")
    ap.add_argument("--pad-ms", type=float, default=80)
    ap.add_argument("--nasal-lead-ms", type=float, default=300,
                    help="padding before nasal-initial syllables (M, MP, N, NR, NG, NGK, NY, NYC)")
    ap.add_argument("--method", choices=["peaks", "gaps"], default="peaks",
                    help="peaks (default): one energy peak per syllable. gaps: threshold and pause length")
    ap.add_argument("--min-dist-s", type=float, default=0.40, help="peaks: closest two syllables can be")
    ap.add_argument("--min-gap-db", type=float, default=6.0,
                    help="peaks: required separation between the last accepted and the best rejected peak")
    ap.add_argument("--accept-ambiguous", action="store_true", help="write clips even if the peak choice is ambiguous")
    ap.add_argument("--margin-db", type=float, default=DEFAULT_MARGIN_DB)
    ap.add_argument("--gap-s", type=float, default=DEFAULT_GAP_S)
    ap.add_argument("--no-search", action="store_true", help="do not try other thresholds when the count differs")
    ap.add_argument("--trim-start-db", type=float, default=24.0,
                    help="start of each piece: first frame within this many dB of its peak (0 disables)")
    ap.add_argument("--trim-end-db", type=float, default=35.0,
                    help="end of each piece: last frame within this many dB of its peak (0 disables)")
    ap.add_argument("--normalize-dbfs", type=float, default=None, help="peak-normalize each clip, e.g. -1")
    ap.add_argument("--dry-run", action="store_true", help="only report what was found, write no audio")
    ap.add_argument("--force", action="store_true", help="overwrite existing clips")
    ap.add_argument("--ffmpeg"), ap.add_argument("--ffprobe")
    a = ap.parse_args()

    src, out = Path(a.input), Path(a.out)
    if not src.is_file():
        raise SystemExit(f"input not found: {src}")
    expected_rows = read_expected(Path(a.letters), a.first_key, a.count)
    expected = len(expected_rows)
    keys = [r["key"] for r in expected_rows]

    ffmpeg, ffprobe = find_tool("ffmpeg", a.ffmpeg), find_tool("ffprobe", a.ffprobe)
    sr = probe_rate(ffprobe, src)
    x = decode(ffmpeg, src, sr)
    total_s = len(x) / sr
    db, frame_s = frame_db(x, sr)
    ambiguous = False
    if a.method == "peaks":
        segs, gap_db = pick_peaks(db, frame_s, expected, a.min_dist_s, a.trim_start_db, a.trim_end_db)
        margin, gap = "peaks", a.min_dist_s
        ambiguous = len(segs) == expected and gap_db < a.min_gap_db
        print(f"input {src.name}: {total_s:.1f} s at {sr} Hz; expected {expected} pieces, found {len(segs)} "
              f"(peaks, min distance {a.min_dist_s} s, separation from the next candidate {gap_db:.1f} dB)")
        if ambiguous:
            print(f"AMBIGUOUS: the weakest accepted peak is only {gap_db:.1f} dB more prominent than a rejected one "
                  f"(need {a.min_gap_db} dB). A syllable may be very quiet or a noise may be loud.")
    else:
        segs, margin, gap, nhits = choose_segments(db, frame_s, expected, a.margin_db, a.gap_s, not a.no_search)
        segs = refine_segments(db, segs, a.trim_start_db, a.trim_end_db)
        print(f"input {src.name}: {total_s:.1f} s at {sr} Hz; expected {expected} pieces, found {len(segs)} "
              f"(margin {margin} dB, gap {gap} s, {nhits} parameter sets agree). "
              "A matching count does not prove the pieces are right; check the picture.")

    if ambiguous and not a.accept_ambiguous and not a.dry_run:
        debug_outputs(out, x, sr, segs, frame_s, keys)
        print("Nothing was written to audio/. Look at _split_debug, or pass --accept-ambiguous.")
        return 2

    if len(segs) != expected or a.dry_run:
        dbg = debug_outputs(out, x, sr, segs, frame_s, keys)
        if len(segs) != expected:
            diff = len(segs) - expected
            print(f"MISMATCH: {abs(diff)} {'extra' if diff > 0 else 'missing'} piece(s). Nothing was written to audio/.")
            print(f"See {dbg}. Typical causes: a repeated take or cough (extra), two syllables spoken with no pause (missing).")
            return 2
        print(f"dry run only. Report in {dbg}")
        return 0

    lead = [a.nasal_lead_ms / 1000.0 if r["consonant"] in NASAL_INITIAL else a.pad_ms / 1000.0
            for r in expected_rows]
    bounds = padded_bounds(segs, frame_s, total_s, a.pad_ms / 1000.0, lead)
    durations = [b[1] - b[0] for b in bounds]
    med = float(np.median(durations))
    audio_dir = out / "audio"
    existing = [k for k in keys if (audio_dir / f"{k}.wav").exists()]
    if existing and not a.force:
        print(f"refusing to overwrite {len(existing)} existing clip(s) (first: {existing[0]}). Use --force.")
        return 3

    rows = []
    for r, (s, e), dur in zip(expected_rows, bounds, durations):
        clip, peak = clip_audio(x, sr, s, e, a.normalize_dbfs)
        data = write_wav(audio_dir / f"{r['key']}.wav", clip, sr)
        flags = []
        if dur > 3 * med:
            flags.append("long")
        if dur < 0.25 * med:
            flags.append("short")
        if peak >= 0.99:
            flags.append("clipped")
        rows.append({
            "key": r["key"], "text": r["text"], "source_file": src.name,
            "start_s": round(s, 3), "end_s": round(e, 3), "duration_s": round(dur, 3),
            "peak_dbfs": round(20 * np.log10(max(peak, 1e-9)), 1), "flag": ";".join(flags),
            "audio_source": "human", "speaker_code": a.speaker_code,
            "sha256": hashlib.sha256(data).hexdigest(),
            "params": f"margin={margin};gap={gap};pad_ms={a.pad_ms};normalize={a.normalize_dbfs}",
        })

    mpath = out / "audio_manifest.csv"
    old: dict[str, dict] = {}
    if mpath.is_file():
        with mpath.open(encoding="utf-8-sig", newline="") as f:
            old = {r["key"]: r for r in csv.DictReader(f)}
    for r in rows:
        old[r["key"]] = r
    fields = list(rows[0].keys())
    with mpath.open("w", encoding="utf-8-sig", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields)
        w.writeheader()
        w.writerows(old.values())

    items = "\n".join(
        f'<tr><td>{html.escape(r["key"])}</td><td class="g">{html.escape(r["text"])}</td>'
        f'<td><audio controls preload="none" src="audio/{html.escape(r["key"])}.wav"></audio></td>'
        f'<td>{r["duration_s"]}</td><td>{html.escape(r["flag"])}</td></tr>'
        for r in old.values())
    (out / "review.html").write_text(
        "<!doctype html><html lang=\"id\"><meta charset=\"utf-8\"><title>Tinjau rekaman</title>"
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
        "<style>body{font-family:system-ui,sans-serif;margin:16px;background:#faf7f0;color:#222}"
        "table{border-collapse:collapse;width:100%}td,th{padding:6px 10px;border-top:1px solid #ccc;text-align:left}"
        ".g{font-size:28px}</style>"
        "<h1>Tinjau rekaman suku kata</h1><p>Dengarkan tiap klip. Klip yang salah potong atau salah lafal ditandai di "
        "audio_manifest.csv (kolom flag) dan direkam ulang.</p>"
        f"<table><tr><th>Kunci</th><th>Huruf</th><th>Suara</th><th>Detik</th><th>Tanda</th></tr>{items}</table></html>",
        encoding="utf-8")

    flagged = [r["key"] for r in rows if r["flag"]]
    print(f"wrote {len(rows)} clips to {audio_dir}")
    print(f"manifest: {mpath}\nreview page: {out / 'review.html'}")
    if flagged:
        print(f"flagged {len(flagged)}: {', '.join(flagged)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
