import { type Lang, type MessageKey, t as translate } from "~/i18n";
import type { OmittedKind, Reason, Tier } from "./api";

/** Message key and parameters for an out-of-scope reason. A code that is not known still gets a key. */
export function reasonMessage(reason: Reason): { key: MessageKey; params: Record<string, string | number> } {
  const symbol = reason.symbol ?? "";
  switch (reason.code) {
    case "empty_input":
      return { key: "reason.empty_input", params: {} };
    case "too_long":
      return { key: "reason.too_long", params: { found: reason.found ?? 0, max: reason.max ?? 0 } };
    case "non_letter":
      return { key: "reason.non_letter", params: { symbol } };
    case "non_lontara":
      return { key: "reason.non_lontara", params: { symbol } };
    case "malformed_syllable":
      return { key: "reason.malformed_syllable", params: { symbol } };
    case "no_vowel":
      return { key: "reason.no_vowel", params: {} };
    case "unmapped_symbol":
      if (reason.piece === "vowel") return { key: "reason.unmapped_symbol.vowel", params: { symbol } };
      if (reason.piece === "mark") return { key: "reason.unmapped_symbol.mark", params: { symbol } };
      return { key: "reason.unmapped_symbol.run", params: { symbol } };
    case "unmapped_final":
      return { key: "reason.unmapped_final", params: { symbol } };
    case "missing_letter_data":
      return { key: "reason.missing_letter_data", params: { key: reason.key ?? "" } };
    case "no_segmentation":
      return { key: "reason.no_segmentation", params: { syllables: reason.syllables ?? 0, max: reason.max ?? 0 } };
    case "too_many_readings":
      return { key: "reason.too_many_readings", params: { count: reason.count ?? 0, max: reason.max ?? 0 } };
    case "no_reading_for_letter":
      // the position word is translated by the caller, because it is a message of its own
      return { key: "reason.no_reading_for_letter", params: { letter: reason.letter ?? "", position: reason.position ?? "initial" } };
    default:
      // A code from a newer backend. The message names the code. It is never empty and never a wrong message.
      return { key: "reason.unknown", params: { code: reason.code } };
  }
}

export const REASON_CODES = [
  "empty_input",
  "too_long",
  "non_letter",
  "non_lontara",
  "malformed_syllable",
  "no_vowel",
  "unmapped_symbol",
  "unmapped_final",
  "missing_letter_data",
  "no_segmentation",
  "too_many_readings",
  "no_reading_for_letter",
] as const;

export function tierKey(tier: Tier): "tier.proven" | "tier.flagged" | "tier.out_of_scope" {
  return `tier.${tier}` as const;
}

/**
 * The tier that an item inside a card shows: none when it has the tier of its card (the card shows it once), its own
 * tier otherwise. With a note (such as an unconfirmed romanization) the item always shows its tier, so the note has a
 * place. The tier is never changed, only whether it is shown again.
 */
export function inheritedTier(cardTier: Tier, itemTier: Tier, hasNote = false): Tier | undefined {
  return itemTier === cardTier && !hasNote ? undefined : itemTier;
}

export function tierTipKey(tier: Tier): "tier.proven.tip" | "tier.flagged.tip" | "tier.out_of_scope.tip" {
  return `tier.${tier}.tip` as const;
}

export function omittedKey(kind: OmittedKind): "omitted.final" | "omitted.geminate" | "omitted.nasal" | "omitted.other" {
  return `omitted.${kind}` as const;
}

export const LONTARA_STATUSES = ["agree", "resolved", "resolved_by_latin", "unresolved", "one_model", "missing"] as const;
export const LATIN_CONFIDENCES = ["high", "low"] as const;

const STATUS_KEYS: Record<string, MessageKey> = {
  agree: "evidence.lontara_status.agree",
  resolved: "evidence.lontara_status.resolved",
  resolved_by_latin: "evidence.lontara_status.resolved_by_latin",
  unresolved: "evidence.lontara_status.unresolved",
  one_model: "evidence.lontara_status.one_model",
  missing: "evidence.lontara_status.missing",
};
const CONFIDENCE_KEYS: Record<string, MessageKey> = {
  high: "evidence.latin_confidence.high",
  low: "evidence.latin_confidence.low",
};

/** The message key for a status of the lexicon, or null for one that the UI does not know. */
export function lontaraStatusKey(status: string): MessageKey | null {
  return STATUS_KEYS[status] ?? null;
}

export function latinConfidenceKey(confidence: string): MessageKey | null {
  return CONFIDENCE_KEYS[confidence] ?? null;
}

/** The text of an out-of-scope reason in a language. A position word is translated first. */
export function reasonText(lang: Lang, reason: Reason): string {
  const { key, params } = reasonMessage(reason);
  const filled = { ...params };
  if (reason.code === "no_reading_for_letter") {
    filled.position = translate(lang, reason.position === "medial" ? "reason.position.medial" : "reason.position.initial");
  }
  return translate(lang, key, filled);
}
