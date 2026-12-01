/** Types of the backend API (POST /api/encode and POST /api/decode) and a small client. */

export type Tier = "proven" | "flagged" | "out_of_scope";

/** An out-of-scope reason. `code` is always present. The other fields depend on the code. */
export interface Reason {
  code: string;
  piece?: "run" | "vowel" | "mark" | "final";
  symbol?: string;
  key?: string;
  max?: number;
  found?: number;
  count?: number;
  syllables?: number;
  letter?: string;
  position?: "initial" | "medial";
}

export type OmittedKind = "final" | "geminate" | "nasal" | "other";

export interface Omitted {
  kind: OmittedKind;
  text: string;
  before_syllable: number | null;
}

export interface EncodeSyllable {
  index: number;
  run: string;
  nucleus: string;
  letter: string;
  sign: string;
  lontara: string;
  run_variable: boolean;
  vowel_variable: boolean;
  letter_tier: Tier;
}

export interface EncodeAlternative {
  syllable: number;
  source: "run" | "vowel";
  rule_id: string;
  lontara: string;
  support: number;
  total: number;
  share: number;
}

/** How a typed Latin spelling was matched to the dictionary. The first level that finds something wins. */
export type MatchLevel = "matthes" | "matthes_folded" | "modern" | "modern_loose";

/** One piece of a cut word: a prefix or a tail (suffix or clitic) and every rule that has this form. */
export interface AffixPiece {
  position: "prefix" | "tail";
  form: string;
  rules: { rule_id: string; kind: "prefix" | "suffix" | "clitic"; meaning_en: string; meaning_id: string; source: string; status: string }[];
}

export interface LookupSplit {
  pieces: AffixPiece[];
  stem: string;
  /** True when the vowel that the prefix took was put back in front of the stem (ma + anre is written manre). */
  carrier: boolean;
  level: MatchLevel;
  candidates: Candidate[];
  tier: Tier;
}

/** What a typed Latin word means: the entries of the whole word, or the splits with a stem that has entries. */
export interface Lookup {
  status: "ok" | "unavailable";
  level?: MatchLevel | null;
  candidates?: Candidate[];
  truncated?: boolean;
  splits_status?: "ok" | "not_needed" | "capped";
  splits?: LookupSplit[];
  splits_total?: number;
  entries?: Record<string, EntryInfo>;
}

export interface EncodeWord {
  input: string;
  tier: Tier;
  lontara: string | null;
  syllables: EncodeSyllable[];
  omitted: Omitted[];
  alternatives: EncodeAlternative[];
  reason: Reason | null;
  lookup?: Lookup;
}

export interface Evidence {
  entry_id: string;
  ordinal: number;
  weight: number;
  tier: Tier;
  latin_raw: string | null;
  latin_confidence: string | null;
  lontara_status: string | null;
  stored_lontara: string | null;
}

export interface Candidate {
  /** The spelling of Matthes (normalized). Always shown. */
  latin: string;
  /** The modern spelling from the engine table, or null when a piece has no rule. Flagged: not reviewed by a reader. */
  modern?: string | null;
  tier: Tier;
  inserted_codas: number;
  reencode: "exact" | "via_alternative";
  omitted: Omitted[];
  evidence: Evidence[];
  evidence_strength: number;
  order_reason: "lexicon_evidence" | "fixed_rule";
}

export interface EntryInfo {
  headword_nl: string;
  printed_page: number;
  note: string | null;
  gloss_en: string | null;
  gloss_id: string | null;
  gloss_unsure: boolean;
}

export interface LontaraSyllable {
  index: number;
  text: string;
  letter: string;
  sign: string;
  key: string;
  roman_draft: string;
  /** The romanization without the note of letters.csv, for display. */
  roman: string;
  /** letters.csv marks the romanization as not confirmed by a reader of Lontara. */
  roman_unconfirmed: boolean;
  tier: Tier;
}

export interface SkippedEvidence {
  entry_id: string;
  ordinal: number;
  latin: string;
  reason: Reason;
}

export interface EvidenceState {
  status: "ok" | "unavailable" | "not_applicable";
  readings_found?: number;
  truncated?: boolean;
  limit?: number;
}

export interface DecodeWord {
  input: string;
  tier: Tier;
  letter_tier: Tier;
  reason: Reason | null;
  syllables: LontaraSyllable[];
  candidates: Candidate[];
  total_candidates: number;
  truncated: boolean;
  order_is_fixed_rule_only: boolean;
  entries: Record<string, EntryInfo>;
  skipped_evidence: SkippedEvidence[];
  evidence: EvidenceState;
  verification_failures: number;
}

export interface Health {
  status: string;
  service_version: string;
  engine_version: string;
  build_id: string;
  schema_version: string | null;
  db: string;
  lexicon?: { entries: number; readings: number } | null;
}

/** Error codes that the UI has a message for. Anything else becomes `unknown`. */
export const API_ERROR_CODES = [
  "invalid_json",
  "input_too_large",
  "empty_text",
  "too_many_words",
  "invalid_max_candidates",
  "letters_unavailable",
  "network",
  "server",
  "unknown",
] as const;
export type ApiErrorCode = (typeof API_ERROR_CODES)[number];

export class ApiError extends Error {
  constructor(public readonly code: ApiErrorCode) {
    super(code);
  }
}

export function normalizeErrorCode(code: unknown): ApiErrorCode {
  return (API_ERROR_CODES as readonly string[]).includes(String(code)) ? (code as ApiErrorCode) : "unknown";
}

async function post<T>(path: string, body: unknown, signal?: AbortSignal): Promise<T> {
  let response: Response;
  try {
    response = await fetch(path, {
      method: "POST",
      headers: { "content-type": "application/json", accept: "application/json" },
      body: JSON.stringify(body),
      signal,
    });
  } catch (error) {
    if (signal?.aborted) throw error;
    console.error("api request failed", path, error);
    throw new ApiError("network");
  }
  let payload: unknown = null;
  try {
    payload = await response.json();
  } catch (error) {
    console.error("api answer is not JSON", path, response.status, error);
  }
  if (response.ok && payload && typeof payload === "object" && "words" in payload) {
    return payload as T;
  }
  const code = (payload as { error?: { code?: string } } | null)?.error?.code;
  if (response.status >= 500) throw new ApiError("server");
  throw new ApiError(normalizeErrorCode(code));
}

export function encodeText(text: string, signal?: AbortSignal) {
  return post<{ words: EncodeWord[] }>("/api/encode", { text }, signal);
}

/** How a searched word matched the meanings of the lexicon: as a whole word, only inside longer words, or not at all. */
export type SearchMatch = "whole" | "partial" | "none";
/** A Bugis word of the lexicon with the Lontara that the engine writes for its spelling (null when it cannot). */
export interface SearchCandidate extends Candidate {
  lontara: string | null;
}
/** The answer for one searched word: the Bugis words of the entries whose meaning has the word, strongest first. */
export interface SearchWord {
  input: string;
  match: SearchMatch;
  entries_found: number;
  candidates: SearchCandidate[];
  total_candidates: number;
  truncated: boolean;
  tier: Tier;
  entries: Record<string, EntryInfo>;
}
/** Search the lexicon by the meaning of each word, in Indonesian (`id`) or English (`en`). */
export function searchText(text: string, lang: "id" | "en", signal?: AbortSignal) {
  return post<{ words: SearchWord[] }>("/api/search", { text, lang }, signal);
}
export function decodeText(text: string, signal?: AbortSignal) {
  return post<{ words: DecodeWord[] }>("/api/decode", { text }, signal);
}
/** One syllable of the letters and sounds page. The tier is the one that the engine gives. */
export interface LetterCell {
  key: string;
  text: string;
  /** The Lontara letter name, such as KA or NGKA. */
  consonant: string;
  vowel: string;
  roman: string;
  /** letters.csv marks the romanization as not confirmed by a reader of Lontara. */
  roman_unconfirmed: boolean;
  sign: string;
  tier: Tier;
  /** False when the clip is missing or does not match the manifest. The cell is then shown without sound. */
  audio: boolean;
}
export interface LetterSpeaker {
  speaker_code: string;
  audio_source: string;
  reviewed: boolean;
  reviewer: string;
  review_date: string;
  review_note: string;
  clips: number;
}
export interface LettersData {
  vowels: string[];
  consonants: string[];
  syllables: LetterCell[];
  speakers: LetterSpeaker[];
  clips: number;
  clipped: number;
}
/** The address of the clip of a syllable. The browser loads it only when a person presses the cell. */
export function letterAudioUrl(key: string): string {
  return `/api/letters/audio/${key}`;
}
export async function fetchLetters(signal?: AbortSignal): Promise<LettersData> {
  let response: Response;
  try {
    response = await fetch("/api/letters", { headers: { accept: "application/json" }, signal });
  } catch (error) {
    if (signal?.aborted) throw error;
    console.error("api request failed", "/api/letters", error);
    throw new ApiError("network");
  }
  let payload: unknown = null;
  try {
    payload = await response.json();
  } catch (error) {
    console.error("api answer is not JSON", "/api/letters", response.status, error);
  }
  if (response.ok && payload && typeof payload === "object" && "syllables" in payload) return payload as LettersData;
  const code = (payload as { error?: { code?: string } } | null)?.error?.code;
  if (response.status >= 500 && code !== "letters_unavailable") throw new ApiError("server");
  throw new ApiError(normalizeErrorCode(code));
}