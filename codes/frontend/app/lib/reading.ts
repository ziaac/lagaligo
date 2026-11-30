/**
 * What a word card and the line summary show (ui-polish, Requirement 10). Pure functions, so that each rule is tested
 * without a browser. Nothing here decides a tier: the tier is passed through as received.
 */
import { type Lang, type MessageKey, t as translate } from "~/i18n";
import type { Candidate, DecodeWord, EntryInfo, Evidence, Omitted } from "./api";
import { pickGloss } from "./gloss";
import { latinConfidenceKey, lontaraStatusKey } from "./reasons";

type Params = Record<string, string | number>;
const tr = (lang: Lang, key: MessageKey, params: Params = {}) => translate(lang, key, params);

/** The most readings that a word card shows. The others are behind "N other spellings". */
export const MAX_SHOWN_READINGS = 3;
/** The most meanings on the meaning line of a reading before "see all". */
export const MAX_MEANINGS = 5;
/** The most meanings in one column of the line summary. */
export const MAX_SUMMARY_MEANINGS = 2;

/**
 * The readings that are shown and the ones behind the expander. Shown: the readings with lexicon evidence, in the
 * order the engine gave them, at most 3. When none has evidence, only the top reading. Nothing is dropped: every
 * other reading is in `others`.
 */
export function splitReadings(candidates: Candidate[]): { shown: Candidate[]; others: Candidate[] } {
  const withEvidence = candidates.filter((c) => c.order_reason === "lexicon_evidence");
  const shown = withEvidence.length > 0 ? withEvidence.slice(0, MAX_SHOWN_READINGS) : candidates.slice(0, 1);
  const others = candidates.filter((c) => !shown.includes(c));
  return { shown, others };
}

const NOT_WRITTEN: Record<Omitted["kind"], MessageKey> = {
  final: "decode.notwritten.final",
  geminate: "decode.notwritten.geminate",
  nasal: "decode.notwritten.nasal",
  other: "decode.notwritten.other",
};

/** The letters that Lontara does not write, as one line ("Not written: doubled m before syllable 2"), or null. */
export function notWrittenLine(lang: Lang, omitted: Omitted[]): string | null {
  if (omitted.length === 0) return null;
  const phrases = omitted.map((item) => {
    const phrase = tr(lang, NOT_WRITTEN[item.kind], { text: item.text });
    return item.before_syllable !== null ? `${phrase} ${tr(lang, "omitted.before", { n: item.before_syllable + 1 })}` : phrase;
  });
  return `${tr(lang, "decode.notwritten.label")} ${phrases.join(", ")}`;
}

/**
 * The two spellings of a reading. The modern one is the main text and the Matthes one is small beside it. When there is
 * no modern spelling (a piece has no rule, the cause is in the log of the backend) the Matthes spelling is the main text
 * alone, with no message. The Matthes spelling is never hidden: when it equals the modern one it is the main text.
 */
export function readingForms(candidate: Pick<Candidate, "latin" | "modern">): { main: string; matthes: string | null; modern: boolean } {
  const modern = candidate.modern ?? null;
  if (modern === null || modern === "") return { main: candidate.latin, matthes: null, modern: false };
  const same = modern.normalize("NFC") === candidate.latin.normalize("NFC");
  return { main: modern, matthes: same ? null : candidate.latin, modern: true };
}

/** A reading as plain text for a list: "modern (Matthes)". */
export function readingText(candidate: Pick<Candidate, "latin" | "modern">): string {
  const f = readingForms(candidate);
  return f.matthes ? `${f.main} (${f.matthes})` : f.main;
}

/** Evidence from the strongest entry down. The sort is stable, so equal weights keep the order of the engine. */
function byWeight(evidence: Evidence[]): Evidence[] {
  return [...evidence].sort((a, b) => b.weight - a.weight);
}

/**
 * The glosses of the entries that support a reading, in the selected language, strongest entry first, without
 * repeats. A gloss of the other language keeps its label, and an uncertain gloss keeps its mark.
 */
export function glossTexts(lang: Lang, candidate: Candidate, entries: Record<string, EntryInfo>): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const evidence of byWeight(candidate.evidence)) {
    const entry = entries[evidence.entry_id];
    if (!entry) continue;
    const gloss = pickGloss(entry, lang);
    if (gloss.text === null) continue;
    const marks: string[] = [];
    if (gloss.fallback && gloss.language) marks.push(tr(lang, `gloss.fallback.${gloss.language}`).toLowerCase());
    if (gloss.unsure) marks.push(tr(lang, "gloss.unsure"));
    const text = marks.length ? `${gloss.text} (${marks.join(", ")})` : gloss.text;
    if (!seen.has(text)) {
      seen.add(text);
      out.push(text);
    }
  }
  return out;
}

/** True when a candidate has evidence but no entry of it has a gloss, so that "no gloss" can be said. */
export function hasEvidenceWithoutGloss(lang: Lang, candidate: Candidate, entries: Record<string, EntryInfo>): boolean {
  return candidate.evidence.length > 0 && glossTexts(lang, candidate, entries).length === 0;
}

/** One item of the reference line: the Dutch headword and the printed page of the 1874 dictionary. */
export type Reference = { id: string; headword: string; page: number | null };

/** The references of a reading, one per entry, strongest first. */
export function references(candidate: Candidate, entries: Record<string, EntryInfo>): Reference[] {
  const out: Reference[] = [];
  const seen = new Set<string>();
  for (const evidence of byWeight(candidate.evidence)) {
    if (seen.has(evidence.entry_id)) continue;
    seen.add(evidence.entry_id);
    const entry = entries[evidence.entry_id];
    out.push({ id: evidence.entry_id, headword: entry?.headword_nl ?? evidence.entry_id, page: entry ? entry.printed_page : null });
  }
  return out;
}

/** The reference as text ("Doorn, p. 950"). The page is left out when the entry has none. */
export function referenceText(lang: Lang, ref: Reference): string {
  return ref.page !== null ? `${ref.headword}, ${tr(lang, "decode.ref.page", { page: ref.page })}` : ref.headword;
}

/** The meanings under one column of the line summary: the strongest distinct ones of the top reading. */
export function summaryMeanings(lang: Lang, word: DecodeWord): string[] {
  const top = word.candidates[0];
  if (word.reason || !top) return [];
  return glossTexts(lang, top, word.entries).slice(0, MAX_SUMMARY_MEANINGS);
}

/**
 * The sentences that go into the tooltip of the tier icon of a reading: the strength (or the fixed rule), the
 * sentence that the typed Lontara is one of several outcomes, one sentence per group of entries with the same record
 * of how the Lontara and the Latin were read, and the note that no person audited the lexicon.
 */
export function readingSentences(lang: Lang, candidate: Candidate): string[] {
  const out: string[] = [];
  out.push(
    candidate.order_reason === "lexicon_evidence"
      ? tr(lang, "decode.tip.strength", { strength: candidate.evidence_strength })
      : tr(lang, "decode.tip.fixed"),
  );
  if (candidate.reencode === "via_alternative") out.push(tr(lang, "decode.reencode.via_alternative"));
  const groups = new Map<string, { status: string; confidence: string | null; weight: number; count: number }>();
  for (const e of candidate.evidence) {
    const key = `${e.lontara_status}|${e.latin_confidence}|${e.weight}`;
    const group = groups.get(key) ?? { status: e.lontara_status ?? "", confidence: e.latin_confidence, weight: e.weight, count: 0 };
    group.count += 1;
    groups.set(key, group);
  }
  for (const g of [...groups.values()].sort((a, b) => b.weight - a.weight || b.count - a.count)) {
    const statusKey = g.status ? lontaraStatusKey(g.status) : null;
    const confidenceKey = g.confidence ? latinConfidenceKey(g.confidence) : null;
    const how = [statusKey ? tr(lang, statusKey) : g.status, confidenceKey ? tr(lang, confidenceKey) : null, tr(lang, "decode.tip.weight", { weight: g.weight })]
      .filter(Boolean)
      .join(", ");
    out.push(g.count === 1 ? tr(lang, "decode.tip.group.one", { how }) : tr(lang, "decode.tip.group.many", { n: g.count, how }));
  }
  if (candidate.evidence.length > 0) out.push(tr(lang, "evidence.audit"));
  return out;
}
