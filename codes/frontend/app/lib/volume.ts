/** The pages of the volume on the manuscript page: the number in the address, the neighbours, and the reason of a page without text. */
import { type Lang, type MessageKey, t as translate } from "~/i18n";
import type { VolumeEntry } from "./manuscript";

/** The page number of the address, or null when it is not a page of the volume. No number is page 1. */
export function pageNumber(param: string | undefined, total: number): number | null {
  if (param === undefined || param === "") return total > 0 ? 1 : null;
  if (!/^[1-9][0-9]{0,3}$/.test(param)) return null;
  const n = Number(param);
  return n >= 1 && n <= total ? n : null;
}

/** The address of a page. Page 1 is also /manuscript, but the number is always written so that a link says which page it is. */
export function pageHref(lang: Lang, n: number): string {
  return `/${lang}/manuscript/${n}`;
}

/** The page before and after, or null at the ends. */
export function neighbours(n: number, total: number): { previous: number | null; next: number | null } {
  return { previous: n > 1 ? n - 1 : null, next: n < total ? n + 1 : null };
}

/** The page number that a person typed, or null when it is not a page of the volume. */
export function typedPage(text: string, total: number): number | null {
  const value = text.trim();
  return value === "" ? null : pageNumber(value, total);
}

/**
 * The reason of a page without text, in the language of the page. The index states it in English, from the script that built the
 * pages. Known reasons are written in both languages. Any other reason is said to be recorded in the index, never shown in English
 * on an Indonesian page and never made up.
 */
export function noTextReason(lang: Lang, reason: string | undefined): string {
  const counts = /^verse counts differ: Bugis (\d+), translation (\d+)$/.exec(reason ?? "");
  if (counts) return translate(lang, "viewer.notext.verse_counts", { bugis: counts[1], translation: counts[2] });
  const marker = /^marker \[(\d+)\] not found$/.exec(reason ?? "");
  if (marker) return translate(lang, "viewer.notext.marker", { page: marker[1] });
  return translate(lang, "viewer.notext.other");
}

/** The line under the title: whether a person compared the lines with the scan. */
export function statusKey(entry: Pick<VolumeEntry, "checked" | "status">): MessageKey {
  if (entry.status === "no_text") return "viewer.status.no_text";
  return entry.checked ? "viewer.status.checked" : "viewer.status.unchecked";
}
