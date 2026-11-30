/**
 * Finds the line of the demo page that a typed text equals (ui-polish, Requirement 10.2). Pure, so that each rule is
 * tested without a browser. The match is the whole word sequence of a line: part of a line never matches.
 */
import type { Lang } from "~/i18n";
import { MAX_CONTEXT_WORDS } from "./limits";
import type { Mode } from "./translate";

/** The stored text of a page as the text endpoint gives it (no Engine reading). */
export type PageTextWord = { id: string; kind?: "word" | "mark"; lontara: string | null; edition_latin?: string; split?: "start" | "end" };
export type PageTextLine = { id: string; number: number; words: PageTextWord[] };
export type PageText = { page_id: string; source: { folio: string }; lines: PageTextLine[] };

export type LineMatch = {
  lineId: string;
  /** Line number on the page, as stored. */
  number: number;
  /** The page number from the folio ("pencil page number 1"), or the folio text as stored when it has none. */
  page: string;
  /** The reading of the 2017 edition for this line, as stored. */
  edition: string;
  wordIds: string[];
};

const nfc = (text: string) => text.normalize("NFC");
const tokens = (text: string) => text.split(/\s+/).filter(Boolean);

/** The page number in the folio text, or the folio text itself when there is no such number. */
export function pageNumber(folio: string): string {
  return /page number (\d+)/.exec(folio)?.[1] ?? folio;
}

/**
 * The first line whose words equal the typed words. Lontara mode compares the Lontara of each word. Latin mode compares
 * the edition spelling, ignoring case. A mark is not a word and is not compared.
 */
export function matchLine(mode: Mode, text: string, page: PageText): LineMatch | null {
  const typed = tokens(text);
  if (typed.length === 0) return null;
  const wanted = mode === "lontara" ? typed.map(nfc) : typed.map((w) => nfc(w).toLowerCase());
  for (const line of page.lines) {
    const words = line.words.filter((w) => w.kind !== "mark");
    const have = words.map((w) => (mode === "lontara" ? nfc(w.lontara ?? "") : nfc(w.edition_latin ?? "").toLowerCase()));
    if (have.length === wanted.length && have.every((w, i) => w !== "" && w === wanted[i])) {
      return {
        lineId: line.id,
        number: line.number,
        page: pageNumber(page.source.folio),
        edition: words.map((w) => w.edition_latin ?? "").join(" "),
        wordIds: words.map((w) => w.id),
      };
    }
  }
  return null;
}

/** The link to the line on the manuscript page, in the same language. The selection is capped like the page caps it. */
export function lineHref(lang: Lang, match: LineMatch): string {
  return `/${lang}/manuscript?sel=${match.wordIds.slice(0, MAX_CONTEXT_WORDS).join(",")}`;
}
