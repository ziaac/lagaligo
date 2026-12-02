/** The pages of the volume on the manuscript page: the number in the address, the neighbours, and the reason of a page without text. */
import { type Lang, t as translate } from "~/i18n";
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


/** Page numbers as short runs: [1, 2, 3, 5, 7, 8] gives "1-3, 5, 7-8". */
export function pageRuns(numbers: number[]): string {
  const sorted = [...new Set(numbers)].sort((a, b) => a - b);
  const runs: string[] = [];
  for (let i = 0; i < sorted.length; i += 1) {
    let j = i;
    while (j + 1 < sorted.length && sorted[j + 1] === sorted[j] + 1) j += 1;
    runs.push(i === j ? String(sorted[i]) : `${sorted[i]}-${sorted[j]}`);
    i = j;
  }
  return runs.join(", ");
}

export interface VolumeFacts {
  total: number;
  checked: number[];
  unchecked: number[];
  noText: number[];
  /** The citation of the edition without its pages, and the pages of the edition that the volume covers. Null without a citation. */
  citation: { stem: string; from: number; to: number; url: string; licence: string } | null;
}

/**
 * What the Disclaimer says about the pages of the volume: which were compared with the scan by a person, which were made by script
 * only, which have no text, and the citation of the edition with the range of its pages. Read from the index, nothing is made up.
 */
export function volumeFacts(pages: VolumeEntry[]): VolumeFacts {
  const withText = pages.filter((p) => p.status === "ok");
  const found: NonNullable<VolumeFacts["citation"]>[] = [];
  for (const page of withText) {
    const source = page.text_source;
    const match = source ? /^(.*), pp\. (\d+)-(\d+)$/.exec(source.citation) : null;
    if (!source || !match) continue;
    found.push({ stem: match[1], from: Number(match[2]), to: Number(match[3]), url: source.url, licence: source.licence });
  }
  const citation: VolumeFacts["citation"] =
    found.length === 0
      ? null
      : { ...found[0], from: Math.min(...found.map((c) => c.from)), to: Math.max(...found.map((c) => c.to)) };
  return {
    total: pages.length,
    checked: withText.filter((p) => p.checked).map((p) => p.n),
    unchecked: withText.filter((p) => !p.checked).map((p) => p.n),
    noText: pages.filter((p) => p.status === "no_text").map((p) => p.n),
    citation,
  };
}