"""Derives the Matthes mapping table from resources/lexicon (Task 2). Read only on resources/.

Writes:
  codes/engine/data/matthes_map.csv   the machine readable table (embedded by the engine in a later task)
  docs/mapping-study.md               the report for review, with real examples

Method, in short:
  1. Use only readings with lontara_status = agree and latin_confidence = high.
  2. Skip readings with symbols other than letters (hyphen, space, digits, dots) and readings where the number
     of Latin vowel nuclei differs from the number of Lontara syllables. They are listed, not guessed.
  3. Each Lontara syllable pairs with one Latin vowel nucleus and the consonant run before it.
  4. Combining marks on consonants are folded (tilde, double tilde, ...). The fold is itself a counted rule.
  5. A medial consonant run is split into a dropped coda and an onset. The onset is the longest suffix that is a
     known word-initial spelling of the observed letter, or the whole run when the letter has no initial spelling
     (the prenasalized letters).
  6. Every derived Matthes rule is "flagged". Only syllable rows from letters.csv can be "proven", and only by the
     two recorded facts: Unicode name matches the romanization, and agree support is at least 1.

Run: python scripts/mapping/derive.py
"""
import collections
import csv
import sys
import unicodedata

from common import ROOT, CONSONANT_LETTERS, VOWEL_SIGNS, load_entries, load_letters, lontara_syllables
from segment import segment, units

sys.stdout.reconfigure(encoding="utf-8")

LOW_SUPPORT = 10        # support below this: flagged "low_support"
MIN_TOTAL = 3           # fewer occurrences than this: no rule, reported as out of scope
VARIABLE_SHARE = 0.9    # share below this: flagged "variable" (other outcomes were seen)
INITIAL_MIN = 3         # a word-initial spelling needs this many occurrences to count as known
NOTE_DERIVED = "flagged: derived from data, not reviewed by a Lontara reader"
PRENASALIZED = {"NGKA", "MPA", "NRA", "NYCA"}
NASAL_CODAS = {"m", "n", "ng", "nj"}

OUT_CSV = ROOT / "codes" / "engine" / "data" / "matthes_map.csv"
OUT_MD = ROOT / "docs" / "mapping-study.md"


def is_mark(ch):
    return 0x300 <= ord(ch) < 0x370


def fold(text):
    """Lowercase, NFD, drop every combining mark."""
    return "".join(c for c in unicodedata.normalize("NFD", text.lower()) if not is_mark(c))


def nfc(text):
    return unicodedata.normalize("NFC", text)


def codepoints(text):
    return " ".join(f"U+{ord(c):04X}" for c in text)


# ---------------------------------------------------------------- 1. collect readings
stats = collections.Counter()
excluded_symbols = collections.Counter()
excluded_examples = {}
unaligned = []
readings = []  # aligned readings used for derivation

for _, entry in load_entries():
    for r in entry.get("readings", []):
        stats["readings_total"] += 1
        if r["lontara_status"] != "agree" or not r.get("lontara"):
            continue
        stats["agree"] += 1
        if r["latin_confidence"] != "high":
            stats["agree_latin_low_excluded"] += 1
            continue
        bad = sorted({c for c in fold(r["latin"]) if not ("a" <= c <= "z")})
        if bad:
            stats["excluded_symbols"] += 1
            for c in bad:
                excluded_symbols[c] += 1
                excluded_examples.setdefault(c, (r["latin"], r["lontara"], entry["id"]))
            continue
        clusters, nuclei = segment(r["latin"])
        syl = lontara_syllables(r["lontara"])
        if syl is None or len(syl) != len(nuclei):
            stats["unaligned"] += 1
            unaligned.append((r["latin"], r["lontara"], entry["id"], len(nuclei), 0 if syl is None else len(syl)))
            continue
        readings.append({"id": entry["id"], "latin": r["latin"], "lontara": r["lontara"],
                         "clusters": clusters, "nuclei": nuclei, "syl": syl})

stats["used"] = len(readings)
stats["syllables"] = sum(len(r["syl"]) for r in readings)

# ---------------------------------------------------------------- 2. word-initial spellings per letter
initial_counts = collections.defaultdict(collections.Counter)
for r in readings:
    initial_counts[fold(r["clusters"][0])][r["syl"][0][0]] += 1

known_onsets = collections.defaultdict(set)  # letter -> set of folded spellings
for cluster, counter in initial_counts.items():
    letter, n = counter.most_common(1)[0]
    total = sum(counter.values())
    if total >= INITIAL_MIN and n / total >= VARIABLE_SHARE:
        known_onsets[letter].add(cluster)


def split_cluster(cluster, letter):
    """Returns (coda, onset) or None. cluster is folded."""
    spellings = known_onsets.get(letter)
    if not spellings:
        return "", cluster  # letter without a known initial spelling: whole run is the onset
    best = None
    for s in spellings:
        if cluster.endswith(s) and (best is None or len(s) > len(best)):
            best = s
    if best is None:
        return None
    return cluster[: len(cluster) - len(best)], best


# ---------------------------------------------------------------- 3. per syllable records
EXAMPLE = {}


def remember(key, r):
    EXAMPLE.setdefault(key, f"{r['latin']} {r['lontara']} ({r['id']})")


cluster_out = collections.defaultdict(collections.Counter)  # (pos, cluster) -> Counter[(coda, onset, letter)]
vowel_out = collections.defaultdict(collections.Counter)    # nucleus NFC -> Counter[sign]
coda_pairs = collections.Counter()   # (coda, onset) -> count
coda_example = {}
medial_onset_total = collections.Counter()
unparsed = collections.Counter()
final_out = collections.Counter()
syllables = []

for r in readings:
    for i, ((letter, sign), nucleus) in enumerate(zip(r["syl"], r["nuclei"])):
        pos = "initial" if i == 0 else "medial"
        cluster = fold(r["clusters"][i])
        nuc = nfc(nucleus)
        vowel_out[nuc][sign] += 1
        remember(("vowel", nuc, sign), r)
        parsed = split_cluster(cluster, letter)
        if parsed is None:
            unparsed[(pos, cluster, letter)] += 1
            remember(("unparsed", pos, cluster, letter), r)
            parsed = ("?", cluster)
        coda, onset = parsed
        cluster_out[(pos, cluster)][(coda, onset, letter)] += 1
        remember(("cluster", pos, cluster, coda, onset, letter), r)
        if pos == "medial" and coda != "?":
            medial_onset_total[onset] += 1
        if pos == "medial" and coda not in ("", "?"):
            coda_pairs[(coda, onset)] += 1
            coda_example.setdefault((coda, onset), f"{r['latin']} {r['lontara']} ({r['id']})")
        syllables.append({"letter": letter, "sign": sign, "onset": onset, "nucleus": nuc})
    final = fold(r["clusters"][-1])
    final_out[final] += 1
    remember(("final", final), r)

# marks seen on consonant letters and on vowel letters
mark_consonant = collections.Counter()
mark_vowel = collections.Counter()
for r in readings:
    for base, marks in units(r["latin"].lower()):
        target = mark_vowel if base in "aeiou" else mark_consonant
        for m in marks:
            target[m] += 1

# dominant vowel sign per nucleus (used by the syllable rows)
dominant_sign = {}
for nuc, counter in vowel_out.items():
    sign, n = counter.most_common(1)[0]
    if sum(counter.values()) >= MIN_TOTAL and n / sum(counter.values()) >= VARIABLE_SHARE:
        dominant_sign[nuc] = sign

# ---------------------------------------------------------------- 4. rule rows
rows = []
unclear = []  # rules with too few occurrences


def flags_for(support, share, extra=()):
    f = list(extra)
    if support < LOW_SUPPORT:
        f.append("low_support")
    if share < VARIABLE_SHARE:
        f.append("variable")
    return ";".join(f)


for (pos, cluster), counter in sorted(cluster_out.items(), key=lambda kv: (kv[0][0], -sum(kv[1].values()), kv[0][1])):
    total = sum(counter.values())
    for (coda, onset, letter), n in counter.most_common():
        if n < MIN_TOTAL:
            unclear.append(("cluster (rare outcome)", f"{pos} {cluster!r} of {total}", f"{letter} x{n}",
                            EXAMPLE[("cluster", pos, cluster, coda, onset, letter)]))
            continue
        extra = []
        if letter in PRENASALIZED:
            extra.append("prenasalized")
        if coda == "?":
            extra.append("unparsed")
        rows.append({"kind": "cluster", "position": pos, "symbol": cluster, "coda": "" if coda == "?" else coda,
                     "onset": onset, "outcome": letter, "support": n, "total": total, "share": n / total,
                     "flags": flags_for(n, n / total, extra), "note": NOTE_DERIVED,
                     "example": EXAMPLE[("cluster", pos, cluster, coda, onset, letter)]})

for nuc, counter in sorted(vowel_out.items(), key=lambda kv: (-sum(kv[1].values()), kv[0])):
    total = sum(counter.values())
    for sign, n in counter.most_common():
        if n < MIN_TOTAL:
            unclear.append(("vowel (rare outcome)", f"{nuc!r} of {total}", f"{sign} x{n}", EXAMPLE[("vowel", nuc, sign)]))
            continue
        extra = ["sign_e_or_ae"] if sign in ("e", "ae") else []
        rows.append({"kind": "vowel", "position": "", "symbol": nuc, "coda": "", "onset": "", "outcome": sign,
                     "support": n, "total": total, "share": n / total, "flags": flags_for(n, n / total, extra),
                     "note": NOTE_DERIVED, "example": EXAMPLE[("vowel", nuc, sign)]})

final_nonempty = sum(n for c, n in final_out.items() if c)
for cluster, n in final_out.most_common():
    if not cluster:
        continue
    if n < MIN_TOTAL:
        unclear.append(("final", repr(cluster), f"dropped x{n}", EXAMPLE[("final", cluster)]))
        continue
    rows.append({"kind": "final", "position": "final", "symbol": cluster, "coda": cluster, "onset": "",
                 "outcome": "dropped", "support": n, "total": final_nonempty, "share": n / final_nonempty,
                 "flags": flags_for(n, 1.0), "note": NOTE_DERIVED, "example": EXAMPLE[("final", cluster)]})

def coda_type(coda, onset):
    if coda == onset:
        return "geminate"
    return "nasal_before_consonant" if coda in NASAL_CODAS else "other"


for (coda, onset), n in sorted(coda_pairs.items(), key=lambda kv: (-kv[1], kv[0])):
    if n < MIN_TOTAL:
        unclear.append(("coda_medial", f"{coda!r} before {onset!r}", f"dropped x{n}", coda_example[(coda, onset)]))
        continue
    total = medial_onset_total[onset]
    rows.append({"kind": "coda_medial", "position": "medial", "symbol": coda, "coda": coda, "onset": onset,
                 "outcome": "dropped", "support": n, "total": total, "share": n / total,
                 "flags": flags_for(n, 1.0, [coda_type(coda, onset)]), "note": NOTE_DERIVED,
                 "example": coda_example[(coda, onset)]})

for mark, n in mark_consonant.most_common():
    if n < MIN_TOTAL:
        unclear.append(("fold", f"mark {codepoints(mark)} on a consonant", f"stripped x{n}", ""))
        continue
    rows.append({"kind": "fold", "position": "", "symbol": codepoints(mark), "coda": "", "onset": "",
                 "outcome": "stripped", "support": n, "total": n, "share": 1.0, "flags": flags_for(n, 1.0),
                 "note": NOTE_DERIVED, "example": ""})

# ---------------------------------------------------------------- 5. syllable rows (letters.csv)
letters = load_letters()
letter_by_name = {v: chr(k) for k, v in CONSONANT_LETTERS.items()}
sign_by_name = {v: chr(k) for k, v in VOWEL_SIGNS.items()}
plain_expected = {}
for letter, spellings in known_onsets.items():
    if letter != "A" and len(spellings) == 1:
        plain_expected[letter] = next(iter(spellings))
plain_expected["A"] = ""  # the vowel carrier has no consonant spelling
onset_by_letter = collections.defaultdict(collections.Counter)
for s in syllables:
    onset_by_letter[s["letter"]][s["onset"]] += 1
for letter in PRENASALIZED:  # information only: these rows stay flagged
    if onset_by_letter[letter]:
        plain_expected[letter] = onset_by_letter[letter].most_common(1)[0][0]

syllable_rows = []
for row in letters:
    if row["kind"] != "syllable":
        continue
    cons, vkey = row["consonant"], row["vowel_key"]
    reasons = []
    if cons in PRENASALIZED:
        reasons.append("prenasalized_letter")
    if cons == "A":
        reasons.append("vowel_carrier_letter")
    if vkey in ("e", "ae"):
        reasons.append("sign_e_or_ae")
    letter_name_ok = unicodedata.name(letter_by_name[cons], "") == f"BUGINESE LETTER {cons}"
    if vkey == "a":
        sign_name_ok = True  # the inherent vowel has no sign
    else:
        sign_char = sign_by_name.get(vkey)
        sign_name_ok = sign_char is not None and unicodedata.name(sign_char, "") == f"BUGINESE VOWEL SIGN {vkey.upper()}"
    # Every letter name ends with the inherent vowel a (KA, NGA, MPA). The stem plus the vowel is the romanization.
    stem = cons[:-1].lower()
    name_ok = letter_name_ok and sign_name_ok and row["roman_draft"] == stem + vkey
    if not name_ok and not reasons:
        reasons.append("name_mismatch")
    # support
    expected = plain_expected.get(cons)
    support = conflicts = 0
    if expected is not None:
        for s in syllables:
            if s["letter"] == cons and s["sign"] == vkey and s["onset"] == expected:
                if dominant_sign.get(s["nucleus"]) == vkey:
                    support += 1
                else:
                    conflicts += 1
    proven = (not reasons) and name_ok and support >= 1 and vkey in ("a", "i", "u", "o")
    if not proven and not reasons:
        reasons.append("no_agree_support")
    total = support + conflicts
    if proven:
        note = f"proven: Unicode name matches romanization '{row['roman_draft']}' and agree support is {support}"
    elif "name_mismatch" in reasons:
        # Exact reason, no claim about which reading is right.
        note = (f"flagged: name_mismatch. The Unicode name of the letter is {cons} (stem '{stem}'), while letters.csv "
                f"reads it as '{row['roman_draft']}'. The lexicon pairs the Latin onset '{expected}' with this letter "
                f"(agree support {support}, conflicts {conflicts}). Data support shows that the model readings are "
                f"consistent, not that the reading is correct. Not reviewed by a Lontara reader")
    else:
        note = f"flagged: {', '.join(reasons)}"
    if proven and support < LOW_SUPPORT:
        note += " (low support)"
    rows.append({"kind": "syllable", "position": "", "symbol": row["key"], "coda": "", "onset": expected if expected is not None else "",
                 "outcome": f"{cons}+{vkey}", "support": support, "total": total,
                 "share": (support / total) if total else 0.0,
                 "flags": flags_for(support, (support / total) if total else 0.0) if proven else ";".join(reasons),
                 "note": note, "example": ""})
    syllable_rows.append((row, proven, support, conflicts, reasons, expected))

# ---------------------------------------------------------------- 5b. consistency check: counts must add up
def rare_total(kind):
    return sum(int(o.rsplit(" x", 1)[1]) for k, _, o, _ in unclear if k == kind)


cluster_sum = sum(r["support"] for r in rows if r["kind"] == "cluster") + rare_total("cluster (rare outcome)")
vowel_sum = sum(r["support"] for r in rows if r["kind"] == "vowel") + rare_total("vowel (rare outcome)")
assert cluster_sum == stats["syllables"], (cluster_sum, stats["syllables"])
assert vowel_sum == stats["syllables"], (vowel_sum, stats["syllables"])

# ---------------------------------------------------------------- 6. write csv
for index, row in enumerate(rows, 1):
    row["rule_id"] = f"{row['kind']}-{index:04d}"
    row["status"] = "proven" if row["kind"] == "syllable" and row["note"].startswith("proven") else "flagged"
    row["share"] = f"{row['share']:.4f}"

COLUMNS = ["rule_id", "kind", "position", "symbol", "coda", "onset", "outcome", "support", "total", "share",
           "status", "flags", "note", "example"]
OUT_CSV.parent.mkdir(parents=True, exist_ok=True)
with open(OUT_CSV, "w", encoding="utf-8", newline="") as handle:
    writer = csv.DictWriter(handle, fieldnames=COLUMNS, lineterminator="\n")
    writer.writeheader()
    for row in rows:
        writer.writerow({c: row[c] for c in COLUMNS})

# ---------------------------------------------------------------- 7. report
by_kind = collections.Counter(r["kind"] for r in rows)
proven_n = sum(1 for r in rows if r["status"] == "proven")


def md_table(header, body):
    out = ["| " + " | ".join(header) + " |", "|" + "|".join("---" for _ in header) + "|"]
    for line in body:
        out.append("| " + " | ".join(str(x).replace("|", "/") for x in line) + " |")
    return "\n".join(out)


def pct(x):
    return f"{100 * float(x):.1f}%"


md = []
md.append("# Matthes mapping study (Task 2)\n")
md.append("Generated by `scripts/mapping/derive.py` from `resources/lexicon/lexicon.jsonl`. Do not edit by hand. "
          "The machine readable table is `codes/engine/data/matthes_map.csv`.\n")
md.append("Status of this table: every Matthes spelling rule below is **flagged: derived from data, not reviewed by a "
          "Lontara reader**. Agreement between the models that read the dictionary is not accuracy. "
          "The only rows that can be `proven` are the plain syllable rows of `letters.csv`, and only by two recorded "
          "facts (see section 6).\n")
md.append("## 1. What was used and what was left out\n")
md.append(md_table(["Item", "Count"], [
    ("Readings in the lexicon", stats["readings_total"]),
    ("Readings with Lontara status `agree`", stats["agree"]),
    ("  of these, Latin confidence `low` (excluded)", stats["agree_latin_low_excluded"]),
    ("  of these, Latin has symbols other than letters (excluded, section 7)", stats["excluded_symbols"]),
    ("  of these, vowel nuclei differ from Lontara syllables (excluded, section 7)", stats["unaligned"]),
    ("Readings used for the derivation", stats["used"]),
    ("Lontara syllables aligned to a Latin nucleus", stats["syllables"]),
]))
md.append("\n**Thresholds.** These are choices, not facts. The owner approved them, and they can be changed in the constants "
          "at the top of `scripts/mapping/derive.py`. The tables below repeat them in their column headers.\n")
md.append(md_table(["Threshold", "Value", "Effect"], [
    ("Minimum occurrences", MIN_TOTAL, "An outcome seen fewer times is not a rule. It is listed in section 7 as out of scope."),
    ("Low support", f"below {LOW_SUPPORT}", "The row is marked `low_support`."),
    ("Variable", f"share below {int(VARIABLE_SHARE * 100)}%", "The row is marked `variable`: other outcomes were seen."),
    ("Known word-initial spelling", f"{INITIAL_MIN} occurrences", "Needed before a spelling is used to split a run into coda and onset."),
]))
md.append("")

md.append("## 2. Consonant runs before a vowel (onset, with the dropped coda)\n")
md.append("`coda` is written in Latin and not written in Lontara. `share` is the share among all occurrences of the same "
          "run in the same position. Rows with `variable` show real ambiguity in the data, not a mistake of the table.\n")
body = []
for r in rows:
    if r["kind"] == "cluster":
        body.append((r["position"], r["symbol"] or "(none)", r["coda"] or "-", r["onset"] or "-", r["outcome"],
                     r["support"], pct(r["share"]), r["flags"] or "-", r["example"]))
md.append(md_table(["Pos", "Run", "Coda dropped", "Onset", "Letter", f"Support (low below {LOW_SUPPORT})",
                    f"Share (variable below {int(VARIABLE_SHARE * 100)}%)", "Flags", "Example"], body))

md.append("\n## 3. Vowel nuclei\n")
md.append("The nucleus is written with its marks (NFC). `oe` stands for the vowel sign u. Rows whose outcome is the sign "
          "`e` or `ae` are tied to the unconfirmed vowel signs of `letters.csv`.\n")
body = [(r["symbol"], r["outcome"], r["support"], pct(r["share"]), r["flags"] or "-", r["example"])
        for r in rows if r["kind"] == "vowel"]
md.append(md_table(["Nucleus", "Sign", f"Support (low below {LOW_SUPPORT})",
                    f"Share (variable below {int(VARIABLE_SHARE * 100)}%)", "Flags", "Example"], body))

md.append("\n## 4. Final consonants (the set for candidates)\n")
md.append(f"Counted over the {stats['used']} used readings. Anything not listed here has fewer than {MIN_TOTAL} occurrences "
          "and is reported in section 7.\n")
body = [(r["symbol"], r["support"], pct(r["share"]), r["flags"] or "-", r["example"]) for r in rows if r["kind"] == "final"]
md.append(md_table(["Final (marks folded)", "Support", "Share of non-empty finals", "Flags", "Example"], body))
md.append(f"\nReadings with no final consonant: {final_out[''] }. Readings with a final: {final_nonempty}.\n")
md.append("**Limit of this set.** It is only what appears in Matthes's spelling. That spelling may not mark the glottal stop. "
          "A candidate that needs a glottal stop, or any other final consonant not listed here, is therefore not wrong. "
          "It is out of scope, and the engine says so. No other final consonant is added without support in the data.\n")

md.append("## 5. Medial codas and mark folding\n")
md.append("A coda inside a word is written in Latin and not written in Lontara. `Share` is how often this coda precedes "
          "the given onset among all medial syllables with that onset. `geminate` means the coda equals the next onset.\n")
body = [(r["symbol"], r["onset"], r["flags"].split(";")[0], r["support"], pct(r["share"]), r["example"])
        for r in rows if r["kind"] == "coda_medial"]
md.append(md_table(["Coda dropped", "Before onset", "Type", "Support", "Share", "Example"], body))
md.append("\nCombining marks on consonant letters that were folded (stripped before matching):\n")
body = [(r["symbol"], r["support"]) for r in rows if r["kind"] == "fold"]
md.append(md_table(["Mark", "Occurrences on consonants"], body))
md.append("\nMarks on vowel letters stay part of the nucleus symbol (section 3). Counts: " +
          ", ".join(f"{codepoints(m)} x{n}" for m, n in mark_vowel.most_common()) + ".\n")

md.append("## 6. Syllable rows from `letters.csv` and their status\n")
md.append("A syllable row is `proven` only if (a) the Unicode names and the romanization in `letters.csv` agree "
          "(letter name plus vowel, for example KA + i = `ki`), and (b) at least one `agree` reading supports the pair "
          "with the expected Latin consonant. Only plain consonants (not prenasalized, not the vowel carrier A) with the "
          "vowels a, i, u, o qualify. `validated=no` in `letters.csv` is a separate fact and is shown in the UI as it is. "
          "Support counts syllables whose Latin onset is the plain consonant and whose nucleus gives the same sign. "
          "Conflicts are syllables with the same letter and sign where the nucleus usually gives another sign.\n")
body = []
for row, proven, support, conflicts, reasons, expected in syllable_rows:
    body.append((row["key"], row["text"], row["roman_draft"], expected or "-", support, conflicts,
                 ("proven (low support)" if support < LOW_SUPPORT else "proven") if proven else "flagged: " + ", ".join(reasons)))
md.append(md_table(["Key", "Lontara", "Romanization", "Latin onset", f"Support (low below {LOW_SUPPORT})", "Conflicts", "Status"], body))
md.append("\nNotes on the flagged rows. `name_mismatch`: the Unicode letter name and the romanization in `letters.csv` "
          "differ (the letter VA is romanized `wa`), so the two-fact rule cannot hold and the row stays flagged. This is "
          "the rule applied as written, not a finding about the data. `prenasalized_letter` and `vowel_carrier_letter`: "
          "excluded by the owner's policy; the support numbers are shown for information. `sign_e_or_ae`: the "
          "romanization of the signs e and ae is marked \"to confirm\" in `letters.csv`.")
n_proven = sum(1 for x in syllable_rows if x[1])
md.append(f"\nSyllable rows: {len(syllable_rows)}. Proven: {n_proven}. Flagged: {len(syllable_rows) - n_proven}.\n")

md.append("## 7. Out of scope: symbols and readings the method does not handle\n")
md.append("These are reported, not guessed. The engine must answer `out_of_scope` for words that contain them.\n")
md.append("**Symbols in agree readings that are not letters** (the reading was left out of the derivation):\n")
body = [(repr(c), codepoints(c), n, " ".join(excluded_examples[c][:2])) for c, n in excluded_symbols.most_common()]
md.append(md_table(["Symbol", "Code point", "Readings", "Example"], body))
md.append(f"\n**Not rules: outcomes seen fewer than {MIN_TOTAL} times, and rules with fewer than {MIN_TOTAL} occurrences** "
          "(not in the table; the first group are readings that contradict a rule, often misaligned entries such as "
          "`kb_0204_R_012`):\n")
md.append(md_table(["Kind", "Symbol", "Outcome seen", "Example"], unclear) if unclear else "None.")
shown = unaligned[:40]
label = "All" if len(shown) == len(unaligned) else f"First {len(shown)} of"
md.append(f"\n**Readings where nuclei and syllables differ.** {label} {len(unaligned)}:\n")
md.append(md_table(["Latin", "Lontara", "Entry", "Nuclei", "Syllables"], shown))
md.append("\n**Runs whose onset could not be split** (letter seen, spelling unknown):\n")
body = [(p, c or "(none)", l, n) for (p, c, l), n in unparsed.most_common()]
md.append(md_table(["Pos", "Run", "Letter", "Count"], body) if body else "None.")

# ---------------------------------------------------------------- 8. coverage of the table (Latin side only)
covered_clusters = {(r["position"], r["symbol"]) for r in rows if r["kind"] == "cluster"}
covered_nuclei = {r["symbol"] for r in rows if r["kind"] == "vowel"}
covered_final = {""} | {r["symbol"] for r in rows if r["kind"] == "final"}
coverage = collections.Counter()
uncovered_first = collections.Counter()
uncovered_example = {}
for _, entry in load_entries():
    for r in entry.get("readings", []):
        coverage["all"] += 1
        if any(not ("a" <= c <= "z") for c in fold(r["latin"])):
            coverage["non_letter_symbol"] += 1
            continue
        clusters, nuclei = segment(r["latin"])
        problem = None
        if not nuclei:
            problem = ("no vowel", "")
        else:
            for i, nuc in enumerate(nuclei):
                pos = "initial" if i == 0 else "medial"
                cl = fold(clusters[i])
                if (pos, cl) not in covered_clusters:
                    problem = (f"{pos} run", cl or "(none)")
                    break
                if nfc(nuc) not in covered_nuclei:
                    problem = ("vowel nucleus", nfc(nuc))
                    break
            if problem is None and fold(clusters[-1]) not in covered_final:
                problem = ("final run", fold(clusters[-1]))
        if problem is None:
            coverage["covered"] += 1
        else:
            coverage["uncovered"] += 1
            uncovered_first[problem] += 1
            uncovered_example.setdefault(problem, f"{r['latin']} ({entry['id']})")

md.append("\n## 8. How many readings the table can process (Latin side only)\n")
md.append("This counts readings whose every consonant run, vowel nucleus and final run has a rule in the table. "
          "It says nothing about whether the Lontara result would be right. It shows how often the engine would answer "
          "`out_of_scope` on real dictionary words. The table was derived from the same readings, so this is not a result "
          "on unseen data. A held-out check is not part of this task.\n")
md.append(md_table(["Readings (all statuses)", "Count", "Share"], [
    ("Covered by the table", coverage["covered"], pct(coverage["covered"] / coverage["all"])),
    ("Not covered: first uncovered piece has no rule", coverage["uncovered"], pct(coverage["uncovered"] / coverage["all"])),
    ("Not covered: symbols other than letters (hyphen, space, digits, dots)", coverage["non_letter_symbol"],
     pct(coverage["non_letter_symbol"] / coverage["all"])),
    ("All readings", coverage["all"], "100.0%"),
]))
md.append("\nMost frequent first uncovered pieces:\n")
md.append(md_table(["Where", "Piece", "Readings", "Example"],
                   [(k[0], k[1], n, uncovered_example[k]) for k, n in uncovered_first.most_common(25)]))

with open(OUT_MD, "w", encoding="utf-8", newline="\n") as handle:
    handle.write("\n".join(md) + "\n")

print("rows by kind:", dict(by_kind), "proven:", proven_n)
print("stats:", dict(stats))
print("wrote", OUT_CSV.relative_to(ROOT), "and", OUT_MD.relative_to(ROOT))
