/** What the letters and sounds page shows, as pure functions so that each rule is tested without a browser. */
import type { LetterCell, LetterSpeaker, LettersData } from "./api";

export interface LetterRow {
  /** The Lontara letter name, for example KA. */
  consonant: string;
  /** The Lontara letter on its own (the syllable with the vowel a), as the head of the row. */
  head: string;
  /** One cell for each vowel, in the order of the columns. A missing cell is null and is shown as such, never dropped. */
  cells: (LetterCell | null)[];
}

/** The table: one row for each letter, one column for each vowel, in the order the backend gave. */
export function letterRows(data: Pick<LettersData, "consonants" | "vowels" | "syllables">): LetterRow[] {
  return data.consonants.map((consonant) => {
    const cells = data.vowels.map((vowel) => data.syllables.find((s) => s.consonant === consonant && s.vowel === vowel) ?? null);
    const head = cells[0]?.text ?? "";
    return { consonant, head, cells };
  });
}

/** The name of a cell button: the syllable and its romanization, for example "\u1a00 ka". */
export function cellName(cell: Pick<LetterCell, "text" | "roman">): string {
  return `${cell.text} ${cell.roman}`;
}

/** The syllables that have no clip. They are said on the page, and their cells are shown without sound. */
export function withoutSound(data: Pick<LettersData, "syllables">): LetterCell[] {
  return data.syllables.filter((s) => !s.audio);
}

/** The one speaker of the clips, or null when the manifest names more than one (the page then says so without a name). */
export function onlySpeaker(data: Pick<LettersData, "speakers">): LetterSpeaker | null {
  return data.speakers.length === 1 ? data.speakers[0] : null;
}
