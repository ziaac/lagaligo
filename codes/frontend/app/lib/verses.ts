/**
 * The verses of the edition for a manuscript line (learning-path, Requirement 6). Pure, so that each rule is tested
 * without a browser. The text is shown as stored: nothing here changes, shortens or translates it.
 */
export type Verse = { n: number; bugis: string; id: string; lines: number[] };
export type VerseTitle = { line: number; bugis: string; id: string };
export type VersesFile = {
  page_id: string;
  title: VerseTitle;
  verses: Verse[];
  method?: string;
  text_source: { citation: string; url: string; licence: string };
};

/** Where a verse goes on, when it is on more than one line. `line` is the other line. */
export type VerseNote = { kind: "continues_on" | "continues_from"; line: number };
export type LineVerse = { verse: Verse; notes: VerseNote[] };

/**
 * The title (only on its own line) and the verses that fall on a line. A verse on two lines appears on both, with a
 * note on each that says where it goes on or where it began, so that the reader sees that it is one verse.
 */
export function versesForLine(file: VersesFile, lineNumber: number): { title: VerseTitle | null; verses: LineVerse[] } {
  const verses: LineVerse[] = [];
  for (const verse of file.verses) {
    const at = verse.lines.indexOf(lineNumber);
    if (at < 0) continue;
    const notes: VerseNote[] = [];
    if (at > 0) notes.push({ kind: "continues_from", line: verse.lines[at - 1] });
    if (at < verse.lines.length - 1) notes.push({ kind: "continues_on", line: verse.lines[at + 1] });
    verses.push({ verse, notes });
  }
  return { title: file.title.line === lineNumber ? file.title : null, verses };
}
