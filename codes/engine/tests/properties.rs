//! Property-based tests of the engine (design section 3, properties P1 to P12).
//!
//! Words are generated from the rules of the Mapping table itself, so that most of them are in scope. Words that the
//! generator builds badly (for example an `o` next to an `e` that merges into one nucleus) are discarded with
//! `prop_assume!` and not counted as passes.

use std::sync::OnceLock;

use lagaligo_engine::letters::LETTERS;
use lagaligo_engine::mapping::{ClusterRule, VowelRule};
use lagaligo_engine::{
    DecodeOptions, EvidenceReading, LatinConfidence, LontaraStatus, MappingTable, Position, RuleStatus, Tier,
    canonical_latin, decode, decode_text, decode_with, encode, encode_all, parse_word, reproduces, split_words,
};
use proptest::prelude::*;
use unicode_normalization::UnicodeNormalization;

/// Cases per property. 256 by default. A longer search: `LAGALIGO_PBT_CASES=5000`.
fn cases() -> u32 {
    std::env::var("LAGALIGO_PBT_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(256)
}

struct Pools {
    initial: Vec<ClusterRule>,
    medial: Vec<ClusterRule>,
    vowels: Vec<VowelRule>,
    syllable_texts: Vec<&'static str>,
}

fn pools() -> &'static Pools {
    static POOLS: OnceLock<Pools> = OnceLock::new();
    POOLS.get_or_init(|| {
        let table = MappingTable::embedded();
        let mut clusters: Vec<ClusterRule> = table.all_cluster_rules().cloned().collect();
        // HashMap order is not stable. A fixed order keeps generated cases reproducible.
        clusters.sort_by(|a, b| a.rule_id.cmp(&b.rule_id));
        let mut vowels: Vec<VowelRule> = table.all_vowel_rules().cloned().collect();
        vowels.sort_by(|a, b| a.rule_id.cmp(&b.rule_id));
        Pools {
            initial: clusters.iter().filter(|r| r.position == Position::Initial).cloned().collect(),
            medial: clusters.iter().filter(|r| r.position == Position::Medial).cloned().collect(),
            vowels,
            syllable_texts: LETTERS.iter().filter(|r| r.kind == "syllable").map(|r| r.text).collect(),
        }
    })
}

#[derive(Debug, Clone)]
struct WordSpec {
    /// (run rule index, vowel index, put a tilde after the run)
    syllables: Vec<(u16, u16, bool)>,
    /// 0 none, 1 "ng", 2 "n" + tilde + "g", 3 "n" + double tilde + "g"
    final_kind: u8,
}

fn word_spec() -> impl Strategy<Value = WordSpec> {
    (prop::collection::vec((any::<u16>(), any::<u16>(), any::<bool>()), 1..=5), 0u8..4)
        .prop_map(|(syllables, final_kind)| WordSpec { syllables, final_kind })
}

/// The Latin word and the run rule used for each syllable.
fn build(spec: &WordSpec) -> (String, Vec<ClusterRule>) {
    let p = pools();
    let mut word = String::new();
    let mut used = Vec::new();
    for (i, (r, v, mark)) in spec.syllables.iter().enumerate() {
        let list = if i == 0 { &p.initial } else { &p.medial };
        let rule = &list[*r as usize % list.len()];
        word.push_str(&rule.run);
        if *mark && !rule.run.is_empty() {
            word.push('\u{303}');
        }
        word.push_str(&p.vowels[*v as usize % p.vowels.len()].nucleus);
        used.push(rule.clone());
    }
    match spec.final_kind {
        1 => word.push_str("ng"),
        2 => word.push_str("n\u{303}g"),
        3 => word.push_str("n\u{360}g"),
        _ => {}
    }
    (word, used)
}

fn lontara_word() -> impl Strategy<Value = String> {
    prop::collection::vec(any::<u16>(), 1..=5).prop_map(|indexes| {
        let texts = &pools().syllable_texts;
        indexes.iter().map(|i| texts[*i as usize % texts.len()]).collect::<String>()
    })
}

/// Words made of syllables that carry the vowel alone (the letter A) and a few others. They put vowels next to each
/// other, which is where an `o` followed by an `e` would merge into one nucleus. A random Lontara word almost never
/// has this shape, so it needs its own generator.
fn hiatus_word() -> impl Strategy<Value = String> {
    let pool: Vec<&'static str> = ["a_a", "a_i", "a_u", "a_e", "a_o", "a_ae", "la_o", "la_e", "ka_o"]
        .iter()
        .map(|key| lagaligo_engine::letters::letter_by_key(key).expect("row exists").text)
        .collect();
    prop::collection::vec(prop::sample::select(pool), 2..=5).prop_map(|v| v.concat())
}

fn noisy_text() -> impl Strategy<Value = String> {
    let mut alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyz -.1\u{f1}\u{ea}\u{f4}\u{e5}\u{e9}\u{ef}\u{303}\u{360}\u{302}\u{308}"
        .chars()
        .collect();
    alphabet.extend('\u{1A00}'..='\u{1A1F}');
    prop_oneof![
        any::<String>(),
        prop::collection::vec(prop::sample::select(alphabet), 0..40).prop_map(|v| v.into_iter().collect::<String>()),
        // very long input
        prop::collection::vec(prop::sample::select(vec!['a', 'k', '\u{1A00}', '\u{1A17}']), 100..400)
            .prop_map(|v| v.into_iter().collect::<String>()),
    ]
}

fn none(_: &str) -> Vec<EvidenceReading> {
    Vec::new()
}

/// A property that discards most of its cases proves little. This measures how many generated words are usable.
#[test]
fn generators_are_not_vacuous() {
    use proptest::strategy::ValueTree;
    use proptest::test_runner::TestRunner;

    let mut runner = TestRunner::deterministic();
    let words = word_spec();
    let lontara = lontara_word();
    let n = 1000usize;
    let (mut usable, mut with_codas, mut multi_variable, mut decodable) = (0usize, 0usize, 0usize, 0usize);
    for _ in 0..n {
        let spec = words.new_tree(&mut runner).expect("tree").current();
        let (word, _) = build(&spec);
        let encoded = encode(&word);
        if encoded.lontara.is_some() && encoded.syllables.len() == spec.syllables.len() {
            usable += 1;
            if !encoded.omitted.is_empty() {
                with_codas += 1;
            }
            if encoded.alternatives.len() >= 2 {
                multi_variable += 1;
            }
        }
        let l = lontara.new_tree(&mut runner).expect("tree").current();
        if decode(&l).reason.is_none() {
            decodable += 1;
        }
    }
    println!("generated words usable: {usable} of {n}; with an omitted consonant: {with_codas}; with two or more alternatives: {multi_variable}");
    println!("generated Lontara words that decode: {decodable} of {n}");
    assert!(usable * 100 >= n * 80, "too many generated words are discarded: {usable} of {n}");
    assert!(with_codas * 100 >= n * 20, "too few words exercise the omitted consonants: {with_codas} of {n}");
    assert!(multi_variable * 100 >= n * 10, "too few words exercise variable rules: {multi_variable} of {n}");
    assert!(decodable * 100 >= n * 60, "too many Lontara words are out of scope: {decodable} of {n}");
}

proptest! {
    // No failure persistence file: tests run in a throwaway container. A failure prints its minimal input.
    // About a fifth of random Lontara words are out of scope and are discarded by prop_assume!. The default limit of
    // 1024 discards stops a long run, so it is raised. `generators_are_not_vacuous` guards against too many discards.
    #![proptest_config(ProptestConfig {
        cases: cases(),
        max_global_rejects: 100_000,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// P1 round trip: Latin to Lontara to the set of candidates always contains the normalized original.
    #[test]
    fn p1_round_trip(spec in word_spec()) {
        let (word, _) = build(&spec);
        let encoded = encode(&word);
        prop_assume!(encoded.lontara.is_some() && encoded.syllables.len() == spec.syllables.len());
        let lontara = encoded.lontara.unwrap();
        let canonical = canonical_latin(&word).expect("an encodable word has a normalized form");
        let decoded = decode_with(&lontara, &DecodeOptions { max_candidates: 100_000, evidence: &[] });
        prop_assert!(decoded.reason.is_none(), "{:?}", decoded.reason);
        prop_assert!(!decoded.truncated);
        prop_assert!(
            decoded.candidates.iter().any(|c| c.latin == canonical),
            "{canonical:?} not among {:?} (word {word:?}, lontara {lontara:?})",
            decoded.candidates.iter().map(|c| c.latin.as_str()).collect::<Vec<_>>()
        );
    }

    /// P2 soundness: the input is one of the outcomes of every candidate. The check by `reproduces` is compared
    /// with an independent enumeration (`encode_all`), and `exact` holds exactly when encoding gives the input.
    #[test]
    fn p2_every_candidate_reproduces_the_input(lontara in prop_oneof![lontara_word(), hiatus_word()]) {
        let table = MappingTable::embedded();
        let decoded = decode_with(&lontara, &DecodeOptions { max_candidates: 200, evidence: &[] });
        prop_assert_eq!(decoded.verification_failures, 0);
        for candidate in &decoded.candidates {
            prop_assert!(reproduces(&candidate.latin, &lontara), "{} for {lontara:?}", candidate.latin);
            if let Some(all) = encode_all(table, &candidate.latin, 5_000) {
                prop_assert!(all.contains(&lontara), "{} does not list {lontara:?}", candidate.latin);
            }
            let top = encode(&candidate.latin).lontara;
            prop_assert_eq!(candidate.reencode == lagaligo_engine::Reencode::Exact, top.as_deref() == Some(lontara.as_str()));
        }
    }

    /// P13 vowels next to each other: every candidate is still a reading of the input, and an `o` followed by a bare
    /// `e` is written with a diaeresis in every candidate (otherwise the two would merge into the sign u).
    #[test]
    fn p13_vowels_next_to_each_other(lontara in hiatus_word()) {
        let table = MappingTable::embedded();
        let decoded = decode_with(&lontara, &DecodeOptions { max_candidates: 2000, evidence: &[] });
        prop_assert!(decoded.reason.is_none(), "{:?}", decoded.reason);
        prop_assert_eq!(decoded.verification_failures, 0);
        prop_assert!(!decoded.candidates.is_empty());
        let syllables = parse_word(table, &lontara).expect("built from table rows");
        let hazard = syllables.windows(2).any(|w| w[0].sign == "o" && w[1].letter == "A" && w[1].sign == "e");
        for candidate in &decoded.candidates {
            prop_assert!(reproduces(&candidate.latin, &lontara), "{} for {:?}", candidate.latin, lontara);
            if hazard {
                prop_assert!(candidate.latin.nfd().any(|c| c == '\u{308}'), "{} has no diaeresis for {:?}", candidate.latin, lontara);
            }
        }
    }

    /// P3 determinism: the same input gives the same output, also from another thread.
    #[test]
    fn p3_deterministic(spec in word_spec(), lontara in lontara_word()) {
        let (word, _) = build(&spec);
        prop_assert_eq!(encode(&word), encode(&word));
        let (w, l) = (word.clone(), lontara.clone());
        let other = std::thread::spawn(move || (encode(&w), decode(&l))).join().expect("thread did not panic");
        prop_assert_eq!(other.0, encode(&word));
        prop_assert_eq!(other.1, decode(&lontara));
    }

    /// P4 output alphabet: encoded Lontara has only characters of the Buginese block.
    #[test]
    fn p4_output_alphabet(spec in word_spec()) {
        let (word, _) = build(&spec);
        if let Some(lontara) = encode(&word).lontara {
            prop_assert!(lontara.chars().all(|c| ('\u{1A00}'..='\u{1A1F}').contains(&c)), "{lontara:?}");
        }
    }

    /// P5 normalization is idempotent, and composed and decomposed forms give the same result.
    #[test]
    fn p5_normalization(spec in word_spec()) {
        let (word, _) = build(&spec);
        let decomposed: String = word.nfd().collect();
        let composed: String = word.nfc().collect();
        match canonical_latin(&word) {
            Ok(canonical) => {
                prop_assert_eq!(canonical_latin(&canonical).ok(), Some(canonical.clone()));
                prop_assert_eq!(canonical_latin(&decomposed).ok(), Some(canonical.clone()));
                prop_assert_eq!(canonical_latin(&composed).ok(), Some(canonical.clone()));
                prop_assert_eq!(encode(&decomposed).lontara, encode(&word).lontara);
                prop_assert_eq!(encode(&composed).lontara, encode(&word).lontara);
            }
            Err(_) => {
                prop_assert_eq!(encode(&decomposed).lontara, None);
            }
        }
    }

    /// P6 ordering and uniqueness, with evidence: no duplicates, at most the cap, and non-decreasing under the key
    /// (more evidence strength, fewer inserted consonants, Latin string ascending).
    #[test]
    fn p6_order_uniqueness_and_cap(
        lontara in lontara_word(),
        picks in prop::collection::vec((any::<u8>(), 0usize..5, 0usize..2, 0u8..3), 0..6),
        cap in 1usize..30,
    ) {
        let base = decode_with(&lontara, &DecodeOptions { max_candidates: 1000, evidence: &[] });
        prop_assume!(base.reason.is_none() && !base.candidates.is_empty());
        let statuses = [LontaraStatus::Agree, LontaraStatus::Resolved, LontaraStatus::ResolvedByLatin, LontaraStatus::OneModel, LontaraStatus::Unresolved];
        let mut evidence: Vec<EvidenceReading> = picks
            .iter()
            .enumerate()
            .map(|(n, (pick, status, conf, _))| EvidenceReading {
                entry_id: format!("e{}", n % 3),
                ordinal: n as u32,
                latin: base.candidates[*pick as usize % base.candidates.len()].latin.clone(),
                latin_confidence: if *conf == 0 { LatinConfidence::High } else { LatinConfidence::Low },
                lontara_status: statuses[*status],
            })
            .collect();
        evidence.push(EvidenceReading {
            entry_id: "noise".into(), ordinal: 0, latin: "fa".into(),
            latin_confidence: LatinConfidence::High, lontara_status: LontaraStatus::Agree,
        });
        let result = decode_with(&lontara, &DecodeOptions { max_candidates: cap, evidence: &evidence });
        prop_assert!(result.candidates.len() <= cap);
        prop_assert_eq!(result.truncated, result.total_candidates > cap as u64);
        let mut seen = std::collections::HashSet::new();
        prop_assert!(result.candidates.iter().all(|c| seen.insert(c.latin.clone())), "duplicate candidate");
        for pair in result.candidates.windows(2) {
            let key = |c: &lagaligo_engine::Candidate| (std::cmp::Reverse(c.evidence_strength), c.inserted_codas, c.latin.clone());
            prop_assert!(key(&pair[0]) <= key(&pair[1]), "{:?} before {:?}", pair[0].latin, pair[1].latin);
        }
        prop_assert!(result.skipped_evidence.iter().any(|s| s.latin == "fa"), "unusable evidence is named, not dropped");
        prop_assert_eq!(result.verification_failures, 0);
    }

    /// P7 information loss: dropping a coda that Lontara does not write, or the final ng, gives a word with the
    /// same Lontara, and its normalized form is among the candidates of that Lontara.
    #[test]
    fn p7_information_loss_is_exactly_the_codas(spec in word_spec()) {
        let table = MappingTable::embedded();
        let (word, used) = build(&spec);
        let encoded = encode(&word);
        prop_assume!(encoded.lontara.is_some() && encoded.syllables.len() == spec.syllables.len());
        let p = pools();
        let mut reduced = String::new();
        let mut changed = false;
        for (i, (_, v, _)) in spec.syllables.iter().enumerate() {
            let rule = &used[i];
            let position = if i == 0 { Position::Initial } else { Position::Medial };
            let top = &table.cluster_rules(position, &rule.run).expect("rule from the table")[0];
            // only a run that the engine reads with this very rule, and that has a coda to drop
            if top.rule_id == rule.rule_id && !rule.coda.is_empty() {
                reduced.push_str(&rule.onset);
                changed = true;
            } else {
                reduced.push_str(&rule.run);
            }
            reduced.push_str(&p.vowels[*v as usize % p.vowels.len()].nucleus);
        }
        // the final ng is not written in Lontara
        if spec.final_kind != 0 { changed = true; }
        prop_assume!(changed);
        let lontara = encoded.lontara.unwrap();
        let again = encode(&reduced);
        prop_assert_eq!(again.lontara.as_deref(), Some(lontara.as_str()), "{} became {}", word, reduced);
        let canonical = canonical_latin(&reduced).expect("reduced word is in scope");
        let decoded = decode_with(&lontara, &DecodeOptions { max_candidates: 100_000, evidence: &[] });
        prop_assert!(decoded.candidates.iter().any(|c| c.latin == canonical), "{canonical:?} missing");
    }

    /// P8 tier: a result that uses a flagged rule is never proven; evidence never changes a tier and is always
    /// flagged.
    #[test]
    fn p8_tiers(spec in word_spec(), lontara in lontara_word(), statuses in prop::collection::vec(any::<bool>(), 0..8)) {
        let (word, _) = build(&spec);
        let encoded = encode(&word);
        prop_assert_ne!(encoded.tier, Tier::Proven);
        let plain = decode_with(&lontara, &DecodeOptions { max_candidates: 50, evidence: &[] });
        if plain.reason.is_none() {
            let evidence: Vec<EvidenceReading> = plain
                .candidates
                .iter()
                .enumerate()
                .map(|(n, c)| EvidenceReading {
                    entry_id: format!("e{n}"), ordinal: 0, latin: c.latin.clone(),
                    latin_confidence: LatinConfidence::High, lontara_status: LontaraStatus::Agree,
                })
                .collect();
            let with = decode_with(&lontara, &DecodeOptions { max_candidates: 50, evidence: &evidence });
            prop_assert_eq!(with.tier, plain.tier);
            let tiers_of = |r: &lagaligo_engine::DecodeResult| {
                let mut v: Vec<(String, &'static str)> =
                    r.candidates.iter().map(|c| (c.latin.clone(), c.tier.code())).collect();
                v.sort();
                v
            };
            prop_assert_eq!(tiers_of(&with), tiers_of(&plain));
            for c in &with.candidates {
                prop_assert!(c.evidence.iter().all(|e| e.tier() == Tier::Flagged));
                prop_assert_ne!(c.tier, Tier::Proven, "derived rules stay flagged");
            }
        }
        let list: Vec<RuleStatus> = statuses.iter().map(|p| if *p { RuleStatus::Proven } else { RuleStatus::Flagged }).collect();
        let tier = Tier::from_statuses(list.clone());
        if list.contains(&RuleStatus::Flagged) || list.is_empty() {
            prop_assert_eq!(tier, Tier::Flagged);
        } else {
            prop_assert_eq!(tier, Tier::Proven);
        }
    }

    /// P9 totality: any text gives a result or an out-of-scope reason, and never a panic.
    #[test]
    fn p9_totality(text in noisy_text()) {
        let encoded = encode(&text);
        prop_assert_eq!(encoded.lontara.is_none(), encoded.reason.is_some());
        prop_assert_eq!(encoded.tier == Tier::OutOfScope, encoded.reason.is_some());
        let decoded = decode(&text);
        prop_assert_eq!(decoded.reason.is_some(), decoded.tier == Tier::OutOfScope);
        prop_assert_eq!(decoded.reason.is_some(), decoded.candidates.is_empty());
        prop_assert_eq!(decoded.verification_failures, 0);
        let _ = canonical_latin(&text);
        let _ = parse_word(MappingTable::embedded(), &text);
        let _ = split_words(&text);
        let _ = decode_text(MappingTable::embedded(), &text, 5, &none);
    }

    /// P10 an unmapped symbol put into a valid word makes the word out of scope and the symbol is named.
    #[test]
    fn p10_unmapped_symbol(spec in word_spec(), at in any::<u8>(), which in 0usize..9) {
        let (word, _) = build(&spec);
        prop_assume!(encode(&word).lontara.is_some());
        let inserted = ['f', 'q', 'x', 'z', '3', '-', ' ', '.', '\u{df}'][which];
        let nfc: Vec<char> = word.nfc().collect();
        let position = at as usize % (nfc.len() + 1);
        let mut chars = nfc.clone();
        chars.insert(position, inserted);
        let damaged: String = chars.into_iter().collect();
        let result = encode(&damaged);
        prop_assert_eq!(result.tier, Tier::OutOfScope, "{:?}", damaged);
        prop_assert!(result.lontara.is_none());
        match result.reason.expect("a reason") {
            lagaligo_engine::OutOfScopeReason::NonLetter(c) => prop_assert_eq!(c, inserted),
            lagaligo_engine::OutOfScopeReason::UnmappedSymbol { symbol, .. } => {
                // The piece is named in NFC. An inserted letter that took a combining mark becomes one
                // composed character (x + dot is U+1E8B), so look for the letter in the decomposed form.
                prop_assert!(symbol.nfd().any(|c| c == inserted), "{:?} does not name {:?} in {:?}", symbol, inserted, damaged)
            }
            other => prop_assert!(false, "unexpected reason {:?} for {:?}", other, damaged),
        }
    }

    /// P11 independence of words: several words give the results of each word, in order.
    #[test]
    fn p11_word_independence(a in lontara_word(), b in lontara_word(), sep in 0usize..4) {
        let separator = [" ", "\u{1A1E}", "\u{1A1F}", " \u{1A1E} "][sep];
        let joined = decode_text(MappingTable::embedded(), &format!("{a}{separator}{b}"), 50, &none);
        prop_assert_eq!(joined, vec![decode(&a), decode(&b)]);
    }

    /// P12 cap honesty: a cut list is a prefix of the full ranked list, `truncated` is set exactly when candidates
    /// were cut, and the total does not depend on the cap.
    #[test]
    fn p12_cap_honesty(lontara in lontara_word(), cap in 1usize..8) {
        let full = decode_with(&lontara, &DecodeOptions { max_candidates: 100_000, evidence: &[] });
        let cut = decode_with(&lontara, &DecodeOptions { max_candidates: cap, evidence: &[] });
        if full.reason.is_some() {
            prop_assert_eq!(cut, full);
        } else {
            prop_assert_eq!(cut.total_candidates, full.total_candidates);
            prop_assert_eq!(cut.truncated, full.total_candidates > cap as u64);
            prop_assert!(!full.truncated);
            let keep = cap.min(full.candidates.len());
            prop_assert_eq!(&cut.candidates[..], &full.candidates[..keep]);
        }
    }
}
