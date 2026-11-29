//! Measurement report of the engine against the lexicon (Task 10). Run by scripts/measure.ps1 in Docker.
//!
//! It writes a Markdown report to MEASURE_OUT (or to standard output). It never fails because of a low number:
//! it measures and reports. It reads the lexicon file. The engine library itself does no I/O.
//!
//! Population: readings with Lontara status `agree` and Latin confidence `high` (13,994 readings). That is the
//! same data from which the mapping table was derived, so every number here is a consistency check, not accuracy on
//! unseen words. The stored Lontara is the agreement of vision models and has not been audited by a person.
//!
//! Leave-one-out: when a reading is tested, the lexicon evidence is searched in all entries EXCEPT the entry of the
//! reading. Without this, a word finds itself, and the rank is inflated. The inflated number is also printed, to
//! show how large the inflation is. It is not a result.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use lagaligo_engine::{
    DecodeOptions, EvidenceReading, LatinConfidence, LontaraStatus, MappingTable, canonical_latin, decode_with, derive_reading,
    encode,
};

/// The API gives the engine at most this many readings per word.
const EVIDENCE_LIMIT: usize = 200;
const CAP: usize = 50;

struct Rec {
    entry_idx: usize,
    headword: String,
    entry_id: String,
    ordinal: u32,
    latin: String,
    confidence: LatinConfidence,
    status: LontaraStatus,
    stored: Option<String>,
    latin_norm: Option<String>,
    outcomes: Vec<String>,
    stored_among: Option<bool>,
}

#[derive(Default)]
struct Ranks {
    total: usize,
    rank1: usize,
    rank2_3: usize,
    rank4_10: usize,
    rank11_50: usize,
    absent: usize,
    no_norm: usize,
}

impl Ranks {
    fn add(&mut self, rank: Option<Option<usize>>) {
        self.total += 1;
        match rank {
            None => self.no_norm += 1,
            Some(None) => self.absent += 1,
            Some(Some(0)) => self.rank1 += 1,
            Some(Some(1..=2)) => self.rank2_3 += 1,
            Some(Some(3..=9)) => self.rank4_10 += 1,
            Some(Some(_)) => self.rank11_50 += 1,
        }
    }
    fn comparable(&self) -> usize {
        self.total - self.no_norm
    }
    fn table(&self, out: &mut String) {
        let c = self.comparable();
        let pct = |n: usize| if c == 0 { "0.0".to_string() } else { format!("{:.1}", 100.0 * n as f64 / c as f64) };
        let _ = writeln!(out, "| Result | Readings | Share of comparable |\n|---|---|---|");
        let _ = writeln!(out, "| Rank 1 | {} | {} percent |", self.rank1, pct(self.rank1));
        let _ = writeln!(out, "| Rank 2 to 3 | {} | {} percent |", self.rank2_3, pct(self.rank2_3));
        let _ = writeln!(out, "| Rank 4 to 10 | {} | {} percent |", self.rank4_10, pct(self.rank4_10));
        let _ = writeln!(out, "| Rank 11 to {CAP} | {} | {} percent |", self.rank11_50, pct(self.rank11_50));
        let _ = writeln!(out, "| Not among the candidates | {} | {} percent |", self.absent, pct(self.absent));
        let _ = writeln!(out, "| Comparable readings | {c} | 100.0 percent |");
        let _ = writeln!(out, "| No normalized form of the stored Latin, so not comparable | {} | |", self.no_norm);
    }
}

fn rank_of(candidates: &[lagaligo_engine::Candidate], target: &str) -> Option<usize> {
    candidates.iter().position(|c| c.latin == target)
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/lexicon/lexicon.jsonl");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let table = MappingTable::embedded();

    // ---- read the lexicon and derive the columns with the engine
    let mut recs: Vec<Rec> = Vec::new();
    let mut entries = 0usize;
    let mut readings_total = 0usize;
    for (n, line) in text.lines().enumerate() {
        let entry: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("line {}: {e}", n + 1));
        entries += 1;
        let entry_id = entry["id"].as_str().expect("id").to_string();
        let headword = entry["headword_nl"].as_str().expect("headword").trim().to_lowercase();
        let Some(readings) = entry["readings"].as_array() else { continue };
        for (ordinal, r) in readings.iter().enumerate() {
            readings_total += 1;
            let latin = r["latin"].as_str().expect("latin").to_string();
            let stored = r["lontara"].as_str().map(str::to_string);
            let derived = derive_reading(table, &latin, stored.as_deref());
            recs.push(Rec {
                entry_idx: entries - 1,
                headword: headword.clone(),
                entry_id: entry_id.clone(),
                ordinal: ordinal as u32,
                latin,
                confidence: LatinConfidence::parse(r["latin_confidence"].as_str().expect("conf")).expect("known confidence"),
                status: LontaraStatus::parse(r["lontara_status"].as_str().expect("status")).expect("known status"),
                stored,
                latin_norm: derived.latin_norm,
                outcomes: derived.outcomes,
                stored_among: derived.stored_among_outcomes,
            });
        }
    }

    // ---- index: Lontara outcome -> readings (like the GIN index of the database)
    let mut index: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, r) in recs.iter().enumerate() {
        for outcome in &r.outcomes {
            index.entry(outcome.as_str()).or_default().push(i);
        }
    }
    let evidence_for = |word: &str, skip: &dyn Fn(&Rec) -> bool| -> Vec<EvidenceReading> {
        let mut found: Vec<&Rec> = index
            .get(word)
            .map(|v| v.iter().map(|&i| &recs[i]).filter(|r| !skip(r)).collect())
            .unwrap_or_default();
        found.sort_by(|a, b| a.entry_id.cmp(&b.entry_id).then(a.ordinal.cmp(&b.ordinal)));
        found
            .into_iter()
            .take(EVIDENCE_LIMIT)
            .map(|r| EvidenceReading {
                entry_id: r.entry_id.clone(),
                ordinal: r.ordinal,
                latin: r.latin.clone(),
                latin_confidence: r.confidence,
                lontara_status: r.status,
            })
            .collect()
    };

    // ---- the population
    let population: Vec<&Rec> = recs
        .iter()
        .filter(|r| r.status == LontaraStatus::Agree && r.confidence == LatinConfidence::High && r.stored.is_some())
        .collect();

    // A. encode
    let (mut exact, mut among, mut not_among) = (0usize, 0usize, 0usize);
    let mut out_of_scope: BTreeMap<String, usize> = BTreeMap::new();
    for r in &population {
        let result = encode(&r.latin);
        match &result.lontara {
            None => *out_of_scope.entry(result.reason.map(|x| x.code().to_string()).unwrap_or_default()).or_default() += 1,
            Some(got) if Some(got) == r.stored.as_ref() => exact += 1,
            Some(_) if r.stored_among == Some(true) => among += 1,
            Some(_) => not_among += 1,
        }
    }
    let oos_total: usize = out_of_scope.values().sum();

    // B. decode: without evidence, with leave-one-out evidence, with the reading able to find itself
    let (mut none, mut loo, mut strict, mut selfy) = (Ranks::default(), Ranks::default(), Ranks::default(), Ranks::default());
    let (mut strict_has_evidence, mut strict_contains_target) = (0usize, 0usize);
    let (mut loo_has_evidence, mut loo_contains_target, mut loo_elsewhere) = (0usize, 0usize, 0usize);
    let (mut loo_rank1_with, mut loo_with_total, mut loo_rank1_without, mut loo_without_total) = (0usize, 0usize, 0usize, 0usize);
   for r in &population {
        let stored = r.stored.as_deref().expect("population has a stored Lontara");
        // The normalized form of the stored Latin. None when a piece has no rule: then the reading cannot be compared.
        let target: Option<&str> = r.latin_norm.as_deref();
        let rank_in = |opts: &DecodeOptions<'_>| -> Option<Option<usize>> {
            let target = target?;
            let result = decode_with(stored, opts);
            if result.reason.is_some() {
                return Some(None);
            }
            Some(rank_of(&result.candidates, target))
        };
        none.add(rank_in(&DecodeOptions { max_candidates: CAP, evidence: &[] }));

        let others = evidence_for(stored, &|o: &Rec| o.entry_idx == r.entry_idx);
        let with_loo = rank_in(&DecodeOptions { max_candidates: CAP, evidence: &others });
        loo.add(with_loo);
        if let Some(t) = target {
            let has = !others.is_empty();
            if has {
                loo_has_evidence += 1;
                let supports_target = others.iter().any(|e| canonical_latin(&e.latin).ok().as_deref() == Some(t));
                if supports_target {
                    loo_contains_target += 1;
                } else {
                    loo_elsewhere += 1;
                }
            }
            let is_rank1 = with_loo == Some(Some(0));
            if has {
                loo_with_total += 1;
                loo_rank1_with += usize::from(is_rank1);
            } else {
                loo_without_total += 1;
                loo_rank1_without += usize::from(is_rank1);
            }
        }

        // Stricter: also leave out every other entry with the same Dutch headword (a likely duplicate of this entry).
        let stricter = evidence_for(stored, &|o: &Rec| o.entry_idx == r.entry_idx || o.headword == r.headword);
        strict.add(rank_in(&DecodeOptions { max_candidates: CAP, evidence: &stricter }));
        if let Some(t) = target {
            if !stricter.is_empty() {
                strict_has_evidence += 1;
                if stricter.iter().any(|e| canonical_latin(&e.latin).ok().as_deref() == Some(t)) {
                    strict_contains_target += 1;
                }
            }
        }

        let everyone = evidence_for(stored, &|_: &Rec| false);
        selfy.add(rank_in(&DecodeOptions { max_candidates: CAP, evidence: &everyone }));
    }

    // ---- the report
    let date = std::env::var("MEASURE_DATE").unwrap_or_else(|_| "unknown".to_string());
    let mut out = String::new();
    let pct = |n: usize, d: usize| if d == 0 { "0.0".to_string() } else { format!("{:.1}", 100.0 * n as f64 / d as f64) };
    let _ = writeln!(out, "# Engine measurements\n");
    let _ = writeln!(
        out,
        "Generated by `scripts/measure.ps1` (the example `codes/engine/examples/measure_report.rs`). Date: {date}. Engine version {}. \
         Do not edit by hand. The numbers are measured, and the limits below apply to every one of them.\n",
        lagaligo_engine::version()
    );
    let _ = writeln!(out, "## What these numbers are\n");
    let _ = writeln!(out, "- **Same data as the derivation.** The mapping table was derived from the same readings that are measured here. Every number below shows consistency with the data. It is not accuracy on words that the table has not seen.");
    let _ = writeln!(out, "- **The stored Lontara is a model agreement.** It is the Lontara on which two vision models agreed. No person has audited it. A reading counts as right here only if it equals what the models read.");
    let _ = writeln!(out, "- **Leave-one-out evidence.** When a reading is tested, evidence is searched in all entries except its own entry. Evidence for a word may still come from another entry that lists the same Bugis word under another Dutch headword. That is genuine evidence from the dictionary, and it is also the reason why a part of the words has evidence at all.");
    let _ = writeln!(out, "- **The order without evidence is a fixed rule**, not a likelihood.\n");

    let _ = writeln!(out, "## Population\n");
    let _ = writeln!(out, "| Item | Count |\n|---|---|");
    let _ = writeln!(out, "| Entries in the lexicon | {entries} |");
    let _ = writeln!(out, "| Readings in the lexicon | {readings_total} |");
    let _ = writeln!(out, "| Readings measured (Lontara status agree, Latin confidence high) | {} |", population.len());
    let _ = writeln!(out, "| Readings without a normalized form (a piece without a rule) | {} |", recs.iter().filter(|r| r.latin_norm.is_none()).count());
    let _ = writeln!(out, "| Rules in the mapping table | {} |\n", table.rule_count());

    let _ = writeln!(out, "## Latin to Lontara (encode)\n");
    let n = population.len();
    let _ = writeln!(out, "| Result | Readings | Share |\n|---|---|---|");
    let _ = writeln!(out, "| The result equals the stored Lontara | {exact} | {} percent |", pct(exact, n));
    let _ = writeln!(out, "| The stored Lontara is another outcome that the table lists (any combination of choices) | {among} | {} percent |", pct(among, n));
    let _ = writeln!(out, "| Out of scope (a piece without a rule) | {oos_total} | {} percent |", pct(oos_total, n));
    let _ = writeln!(out, "| Neither the result nor a listed outcome | {not_among} | {} percent |\n", pct(not_among, n));
    if !out_of_scope.is_empty() {
        let _ = writeln!(out, "Out of scope, by reason: {}.\n", out_of_scope.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
    }

    let _ = writeln!(out, "## Lontara to Latin (decode): where the stored Latin ranks among the candidates\n");
    let _ = writeln!(out, "Candidates are cut at {CAP}. The stored Latin is compared in its normalized form.\n");
    let _ = writeln!(out, "### Without lexicon evidence (the order is the fixed rule)\n");
    none.table(&mut out);
    let _ = writeln!(out, "\n### With lexicon evidence, leave-one-out\n");
    loo.table(&mut out);
    let c = loo.comparable();
    let _ = writeln!(out, "\n| Evidence from the other entries | Readings | Share of comparable |\n|---|---|---|");
    let _ = writeln!(out, "| The word has evidence in other entries | {loo_has_evidence} | {} percent |", pct(loo_has_evidence, c));
    let _ = writeln!(out, "|   and that evidence supports the stored Latin | {loo_contains_target} | {} percent |", pct(loo_contains_target, c));
    let _ = writeln!(out, "|   and that evidence supports only other readings | {loo_elsewhere} | {} percent |", pct(loo_elsewhere, c));
    let _ = writeln!(out, "| The word has no evidence in other entries | {} | {} percent |\n", c.saturating_sub(loo_has_evidence), pct(c.saturating_sub(loo_has_evidence), c));
    let _ = writeln!(out, "Rank 1 when the word has evidence in other entries: {} of {} ({} percent). Rank 1 when it has none: {} of {} ({} percent).\n",
        loo_rank1_with, loo_with_total, pct(loo_rank1_with, loo_with_total), loo_rank1_without, loo_without_total, pct(loo_rank1_without, loo_without_total));

    let _ = writeln!(out, "\n### With lexicon evidence, stricter leave-one-out (also without other entries of the same Dutch headword)\n");
    let _ = writeln!(out, "Another entry with the same Dutch headword may be a repeat of the same dictionary line. This variant removes those as well, to bound how much a repeated line can help.\n");
    strict.table(&mut out);
    let cs = strict.comparable();
    let _ = writeln!(out, "\n| Evidence from entries with another headword | Readings | Share of comparable |\n|---|---|---|");
    let _ = writeln!(out, "| The word has evidence | {strict_has_evidence} | {} percent |", pct(strict_has_evidence, cs));
    let _ = writeln!(out, "|   and that evidence supports the stored Latin | {strict_contains_target} | {} percent |\n", pct(strict_contains_target, cs));
    let _ = writeln!(out, "### Not a result: the reading may find itself\n");
    let _ = writeln!(out, "For contrast only. Here the evidence includes the entry of the reading, so a word finds itself. The number is inflated and must not be quoted as the strength of the method.\n");
    selfy.table(&mut out);
    let _ = writeln!(out, "\nRank 1 without evidence: {} percent. With leave-one-out evidence: {} percent. With the stricter leave-one-out: {} percent. With self-found evidence (inflated): {} percent.\n",
        pct(none.rank1, none.comparable()), pct(loo.rank1, loo.comparable()), pct(strict.rank1, strict.comparable()), pct(selfy.rank1, selfy.comparable()));

    let _ = writeln!(out, "## Limits\n");
    let _ = writeln!(out, "- The mapping table is derived from these same readings. A high rank here shows that the engine reproduces its own training data, and that the order uses the evidence as designed. It does not show that it would read an unseen word correctly.");
    let _ = writeln!(out, "- The lexicon was read from the scanned 1874 dictionary by models and has not been audited by a person. Agreement between models is not accuracy.");
    let _ = writeln!(out, "- Readings with a variable vowel spelling (for example the Latin `\u{e2}` written with the sign ae) are not generated without evidence, and are counted as absent when no other entry lists them. See `docs/engine-known-limits.md`.");
    let _ = writeln!(out, "- Leave-one-out is by entry. It does not remove another entry that lists the same Bugis word. That evidence is real, and it is the reason why some words rank first.");

    match std::env::var("MEASURE_OUT") {
        Ok(path) => {
            std::fs::write(&path, out.as_bytes()).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
            println!("wrote {path}");
        }
        Err(_) => print!("{out}"),
    }
}
