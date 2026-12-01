/**
 * Data and pure helpers of the manuscript viewer. Nothing here decides a tier: every tier comes from the backend
 * (`reading.marker_tier`, decided in backend `marker.rs`) and is passed through as it is.
 */
import type { Lang } from "~/i18n";
import type { Reason, Tier } from "./api";
import { feedbackHref, type FeedbackKind } from "./feedback";
import { MAX_CONTEXT_WORDS } from "./limits";
import type { PageSource, TextSource, Transcription } from "./manuscript";
import { buildQuery } from "./reader";

export type MarkerReason = "engine" | "draft_text" | "edition_aligned" | "uncertain_word" | "not_transcribed";
export const MARKER_REASONS: MarkerReason[] = ["engine", "draft_text", "edition_aligned", "uncertain_word", "not_transcribed"];

/** The summary that the backend computes for a word. Only `marker_tier` and `marker_reason` are always present. */
export type WordReading = {
  marker_tier: Tier;
  marker_reason: MarkerReason;
  engine_tier?: Tier;
  decoded_text?: string;
  joined_with?: string | null;
  candidate_count?: number;
  truncated?: boolean;
  order_basis?: "evidence" | "fixed_rule" | "none";
  out_of_scope_reason?: Reason | null;
  evidence?: string;
};

export type ViewerWord = {
  id: string;
  kind?: "word" | "mark";
  lontara: string | null;
  box: [number, number, number, number];
  legibility: "clear" | "uncertain" | "unreadable";
  note?: string;
  edition_latin?: string;
  split?: "start" | "end";
  box_approximate?: boolean;
  /** Absent for a mark. */
  reading?: WordReading;
};

export type ViewerLine = { id: string; number: number; box: [number, number, number, number]; words: ViewerWord[] };

export type ViewerPage = {
  page_id: string;
  format_version: number;
  source: PageSource;
  image: { file: string; width: number; height: number; alt: { en: string; id: string } };
  transcription: Transcription;
  text_source?: TextSource;
  lines: ViewerLine[];
};

export type PageAnswer = {
  page: ViewerPage;
  image_url: string;
  image_sha256: string;
  marker_counts: { proven: number; flagged: number; out_of_scope: number; words: number; marks: number };
  evidence_unavailable_words: number;
};

export const isMark = (word: ViewerWord) => word.kind === "mark";

/** Lines in the order of their number (the order of reading). */
export function orderedLines(page: ViewerPage): ViewerLine[] {
  return [...page.lines].sort((a, b) => a.number - b.number);
}

/** Every word in reading order, with its line. */
export function wordsInOrder(page: ViewerPage): { word: ViewerWord; line: ViewerLine; index: number }[] {
  return orderedLines(page).flatMap((line) => line.words.map((word, index) => ({ word, line, index })));
}

/** Counts of the listed words per marker tier, as received. Marks have no marker and are counted apart. */
export function countMarkers(page: ViewerPage): { proven: number; flagged: number; out_of_scope: number; words: number; marks: number } {
  const counts = { proven: 0, flagged: 0, out_of_scope: 0, words: 0, marks: 0 };
  for (const { word } of wordsInOrder(page)) {
    if (isMark(word) || !word.reading) {
      if (isMark(word)) counts.marks += 1;
      continue;
    }
    counts[word.reading.marker_tier] += 1;
    counts.words += 1;
  }
  return counts;
}

export type Selection = { line: ViewerLine; words: ViewerWord[] };

/** The selection kept in the URL as word ids (?sel=a,b). Unknown ids, or ids of more than one line, give none. */
export function parseSelection(param: string | null, page: ViewerPage): Selection | undefined {
  if (!param) return undefined;
  const ids = param.split(",").filter((id) => /^[a-z0-9-]{1,24}$/.test(id)).slice(0, MAX_CONTEXT_WORDS);
  if (ids.length === 0) return undefined;
  const line = page.lines.find((l) => l.words.some((w) => w.id === ids[0]));
  if (!line) return undefined;
  const words = line.words.filter((w) => ids.includes(w.id));
  if (words.length !== new Set(ids).size) return undefined;
  return { line, words };
}

export function selectionParam(selection: { words: ViewerWord[] }): string {
  return selection.words.map((w) => w.id).join(",");
}

/** The selection grown by the previous or the next word of the same line, or undefined when there is none. */
export function extendSelection(selection: Selection, direction: "previous" | "next"): Selection | undefined {
  const positions = selection.words.map((w) => selection.line.words.indexOf(w));
  const first = Math.min(...positions);
  const last = Math.max(...positions);
  const index = direction === "previous" ? first - 1 : last + 1;
  const word = selection.line.words[index];
  if (!word || selection.words.length >= MAX_CONTEXT_WORDS) return undefined;
  const words = selection.line.words.slice(Math.min(first, index), Math.max(last, index) + 1);
  return { line: selection.line, words };
}

export function wholeLine(line: ViewerLine): Selection {
  return { line, words: line.words.slice(0, MAX_CONTEXT_WORDS) };
}

/**
 * The texts that the Engine reads for a selection, in order, each once. A split word gives its joined word (from the
 * backend). Marks and unreadable words give nothing, so they are never sent.
 */
export function decodeTexts(words: ViewerWord[]): string[] {
  const texts: string[] = [];
  for (const word of words) {
    const text = word.reading?.decoded_text;
    if (!isMark(word) && text && !texts.includes(text)) texts.push(text);
  }
  return texts;
}

/** The Words and sentences page in Lontara mode with the texts of the selection, in the same language. */
export function readerHref(lang: Lang, words: ViewerWord[]): string | undefined {
  const texts = decodeTexts(words);
  if (texts.length === 0) return undefined;
  return `/${lang}/read?${buildQuery({ mode: "lontara", text: texts.join(" ") }).toString()}`;
}

/** The Feedback page with the place of the selection. */
export function selectionFeedbackHref(lang: Lang, page: ViewerPage, selection: Selection, kind?: FeedbackKind): string {
  return feedbackHref(lang, { page_id: page.page_id, line_id: selection.line.id, word_ids: selection.words.map((w) => w.id) }, kind);
}

/** The word that an arrow key moves to: left and right along the reading order, up and down between lines. */
export function neighbour(page: ViewerPage, id: string, key: "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown"): string | undefined {
  const lines = orderedLines(page);
  const all = wordsInOrder(page);
  const at = all.findIndex((x) => x.word.id === id);
  if (at < 0) return undefined;
  if (key === "ArrowLeft") return all[at - 1]?.word.id;
  if (key === "ArrowRight") return all[at + 1]?.word.id;
  const lineIndex = lines.indexOf(all[at].line);
  const target = lines[lineIndex + (key === "ArrowDown" ? 1 : -1)];
  if (!target || target.words.length === 0) return undefined;
  return target.words[Math.min(all[at].index, target.words.length - 1)].id;
}

/**
 * Width of a Lontara text in em, estimated from its code points: a letter (U+1A00 to U+1A16) takes about 0.8 em, a
 * vowel sign written beside the letter (e, o, ae, U+1A19 to U+1A1B) about 0.45 em, and the signs i and u (above and
 * below the letter) take no width. It is an estimate, used only to choose a text size that fits the box.
 */
export function lontaraWidthEm(text: string): number {
  let em = 0;
  for (const ch of text) {
    const code = ch.codePointAt(0) ?? 0;
    if (code >= 0x1a00 && code <= 0x1a16) em += 0.8;
    else if (code >= 0x1a19 && code <= 0x1a1b) em += 0.45;
    else if (code === 0x1a1e || code === 0x1a1f) em += 0.5;
  }
  return Math.max(em, 0.8);
}

/**
 * Position of a box in percent of the image, so that it scales with the image without a script. The text size is
 * the smaller of: a share of the box height, and the size at which the estimated width of the text fits the box.
 * Both are in units of the canvas width (container query units), so the text scales with the zoom.
 */
export function boxStyle(box: [number, number, number, number], page: ViewerPage, text?: string | null): Record<string, string> {
  const [x, y, w, h] = box;
  const { width, height } = page.image;
  const byHeight = (h / width) * 100 * 0.62;
  const byWidth = text ? ((w / width) * 100 * 0.94) / lontaraWidthEm(text) : byHeight;
  return {
    left: `${(x / width) * 100}%`,
    top: `${(y / height) * 100}%`,
    width: `${(w / width) * 100}%`,
    height: `${(h / height) * 100}%`,
    "--word-size": `${Math.min(byHeight, byWidth).toFixed(3)}cqw`,
  };
}

/** The key under which the text choice is remembered for the session of the browser. */
export const SHOW_TEXT_KEY = "lagaligo.viewer.showText";

/** The text on the image is hidden unless it was shown earlier in this session. */
export function readShowText(storage: Pick<Storage, "getItem"> | undefined): boolean {
  try {
    return storage?.getItem(SHOW_TEXT_KEY) === "1";
  } catch (error) {
    console.error("the text choice could not be read", error);
    return false;
  }
}

export function writeShowText(storage: Pick<Storage, "setItem"> | undefined, show: boolean): void {
  try {
    storage?.setItem(SHOW_TEXT_KEY, show ? "1" : "0");
  } catch (error) {
    console.error("the text choice could not be stored", error);
  }
}

export const ZOOM_LEVELS = [100, 150, 200, 300] as const;
