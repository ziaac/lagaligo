import type { Lang } from "~/i18n";

export interface GlossSource {
  gloss_en: string | null;
  gloss_id: string | null;
  gloss_unsure: boolean;
}

export interface PickedGloss {
  /** The text to show, or null when the entry has no gloss at all. Never made up. */
  text: string | null;
  /** The language of `text`. Null when there is no text. */
  language: Lang | null;
  /** True when the text is in the other language because the selected one is empty. */
  fallback: boolean;
  unsure: boolean;
}

function clean(value: string | null | undefined): string | null {
  const text = value?.trim();
  return text ? text : null;
}

/**
 * The gloss in the selected language. If that one is empty, the other language with `fallback` set, so that the
 * page can say so. If both are empty there is no text. A translation is never invented.
 */
export function pickGloss(entry: GlossSource, lang: Lang): PickedGloss {
  const own = clean(lang === "en" ? entry.gloss_en : entry.gloss_id);
  const other = clean(lang === "en" ? entry.gloss_id : entry.gloss_en);
  const otherLang: Lang = lang === "en" ? "id" : "en";
  if (own) return { text: own, language: lang, fallback: false, unsure: entry.gloss_unsure };
  if (other) return { text: other, language: otherLang, fallback: true, unsure: entry.gloss_unsure };
  return { text: null, language: null, fallback: false, unsure: entry.gloss_unsure };
}
