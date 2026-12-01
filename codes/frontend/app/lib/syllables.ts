/**
 * Cutting a Lontara text into the syllables that have a recording, and the sequence of clips that sounds them one after the
 * other. Pure, so that each rule is tested without a browser. The letters and the vowel signs come from the letter table that
 * the backend sends (`/api/letters`), never from code points typed here. The cut is the one of the engine (`parse_word`): a
 * letter, and the vowel sign that follows it if there is one.
 */
import type { LetterCell, LettersData } from "./api";

/** Pause after a syllable inside a word, after the last syllable of a word, and after a syllable that has no clip. */
export const SYLLABLE_PAUSE_MS = 120;
export const WORD_PAUSE_MS = 400;
export const MISSING_PAUSE_MS = 500;
/** The Lontara marks that the engine also cuts words at (U+1A1E and U+1A1F). They are not sounded and not reported. */
const MARKS = new Set(["\u1a1e", "\u1a1f"]);

export interface LettersIndex {
  /** The syllable text to its cell. */
  byText: Map<string, LetterCell>;
  /** The letters: the syllable with the vowel a is the letter alone. */
  letters: Set<string>;
  /** The vowel signs that follow a letter. */
  signs: Set<string>;
}

export function buildIndex(data: Pick<LettersData, "syllables">): LettersIndex {
  const byText = new Map<string, LetterCell>();
  const letters = new Set<string>();
  const signs = new Set<string>();
  const letterOf = new Map<string, string>();
  for (const cell of data.syllables) {
    byText.set(cell.text, cell);
    if (cell.vowel === "a") {
      letters.add(cell.text);
      letterOf.set(cell.consonant, cell.text);
    }
  }
  for (const cell of data.syllables) {
    const letter = letterOf.get(cell.consonant);
    if (cell.vowel !== "a" && letter && cell.text.startsWith(letter)) signs.add(cell.text.slice(letter.length));
  }
  return { byText, letters, signs };
}

/** Why a syllable has no sound: it has no recording, or the letter table does not know it. */
export type Reason = "ok" | "no_clip" | "unknown";

export interface Token {
  text: string;
  key: string | null;
  roman: string | null;
  reason: Reason;
}

/** The syllables of a Lontara text. White space and the marks are not sounded and are left out. Nothing else is left out. */
export function parseSyllables(text: string, index: LettersIndex): Token[] {
  const chars = [...text];
  const out: Token[] = [];
  for (let i = 0; i < chars.length; i += 1) {
    const c = chars[i];
    if (/\s/.test(c) || MARKS.has(c)) continue;
    if (!index.letters.has(c)) {
      // A vowel sign without a letter, or a character that is not Lontara: it has no clip, and it is said so.
      out.push({ text: c, key: null, roman: null, reason: "unknown" });
      continue;
    }
    let syllable = c;
    if (i + 1 < chars.length && index.signs.has(chars[i + 1])) {
      syllable += chars[i + 1];
      i += 1;
    }
    const cell = index.byText.get(syllable);
    if (!cell) out.push({ text: syllable, key: null, roman: null, reason: "unknown" });
    else out.push({ text: syllable, key: cell.audio ? cell.key : null, roman: cell.roman, reason: cell.audio ? "ok" : "no_clip" });
  }
  return out;
}

/** One clip of a sequence, or the place of a syllable that has none. */
export interface PlayItem {
  /** The key of the clip. Null when the syllable has no clip: it is skipped with a pause and reported. */
  key: string | null;
  text: string;
  roman: string | null;
  reason: Reason;
  /** The part of the sequence (a word, a cell) that this syllable belongs to, and its place in it. */
  group: string;
  index: number;
  /** The pause after it, in milliseconds. */
  pauseAfter: number;
}

export interface Sequence {
  id: string;
  items: PlayItem[];
  /** The items that have no clip. */
  missing: PlayItem[];
}

export interface Part {
  group: string;
  text: string;
}

export interface SequenceOptions {
  syllablePause?: number;
  wordPause?: number;
  missingPause?: number;
}

/**
 * The sequence for some parts (words), in the order given. One item for each syllable, with a short pause after it, a longer
 * one after the last syllable of a part, and the pause of a missing clip after a syllable that has none.
 */
export function buildSequence(id: string, parts: Part[], index: LettersIndex, options: SequenceOptions = {}): Sequence {
  const { syllablePause = SYLLABLE_PAUSE_MS, wordPause = WORD_PAUSE_MS, missingPause = MISSING_PAUSE_MS } = options;
  const items: PlayItem[] = [];
  for (const part of parts) {
    const tokens = parseSyllables(part.text, index);
    tokens.forEach((token, i) => {
      const last = i === tokens.length - 1;
      const pause = token.key === null ? missingPause : last ? wordPause : syllablePause;
      items.push({ key: token.key, text: token.text, roman: token.roman, reason: token.reason, group: part.group, index: i, pauseAfter: pause });
    });
  }
  // Nothing follows the last item, so it has no pause.
  if (items.length > 0) items[items.length - 1] = { ...items[items.length - 1], pauseAfter: 0 };
  return { id, items, missing: items.filter((item) => item.key === null) };
}

/** A sequence of one clip, for the press of one cell of the table. */
export function singleSequence(key: string, text: string): Sequence {
  return { id: `cell:${key}`, items: [{ key, text, roman: null, reason: "ok", group: key, index: 0, pauseAfter: 0 }], missing: [] };
}

/** A name for a syllable in a message: the Lontara and its romanization when it has one. */
export function syllableName(item: Pick<PlayItem, "text" | "roman">): string {
  return item.roman ? `${item.text} ${item.roman}` : item.text;
}

/** One syllable of a text as it is drawn: lit while it sounds, marked when it has no clip. */
export interface Mark {
  text: string;
  mark: "lit" | "missing" | null;
}

/** The syllables of a text with the one that sounds (its place, or -1) and the ones without a clip (their places). */
export function markSyllables(text: string, index: LettersIndex, sounding: number, missing: ReadonlySet<number>): Mark[] {
  return parseSyllables(text, index).map((token, i) => ({ text: token.text, mark: i === sounding ? "lit" : missing.has(i) ? "missing" : null }));
}