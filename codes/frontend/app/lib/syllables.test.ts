/**
 * Tests of the syllables that the sound is made of: the cut of a Lontara text, the sequence of clips, the marks on the text,
 * and the real page. The letter table is the real `letters.csv` with the real manifest, as the backend sends it.
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { LetterCell, LettersData } from "./api";
import {
  MISSING_PAUSE_MS,
  SYLLABLE_PAUSE_MS,
  WORD_PAUSE_MS,
  buildIndex,
  buildSequence,
  markSyllables,
  parseSyllables,
  singleSequence,
  syllableName,
} from "./syllables";

const SOURCES = process.env.SOURCES_DIR ?? "/sources";
const LETTERS = join(SOURCES, "resources/lontara-letters");

/** The syllables as `/api/letters` gives them, read from the real files. */
function realCells(without: string[] = []): LetterCell[] {
  const manifest = new Set(
    readFileSync(join(LETTERS, "audio_manifest.csv"), "utf8").replace(/^\uFEFF/, "").split(/\r?\n/).slice(1).map((l) => l.split(",")[0]).filter(Boolean),
  );
  const rows = readFileSync(join(LETTERS, "letters.csv"), "utf8").replace(/^\uFEFF/, "").split(/\r?\n/).slice(1).filter(Boolean);
  return rows
    .map((line) => line.split(","))
    .filter((f) => f[1] === "syllable")
    .map((f) => ({
      key: f[0],
      text: f[2],
      consonant: f[5],
      vowel: f[6],
      roman: f[7].replace(" (to confirm)", ""),
      roman_unconfirmed: f[7].endsWith("(to confirm)"),
      sign: f[6],
      tier: "flagged" as const,
      audio: manifest.has(f[0]) && !without.includes(f[0]),
    }));
}
const data = (without: string[] = []): Pick<LettersData, "syllables"> => ({ syllables: realCells(without) });
const MA_NRE = "\u1a06\u1a0b\u1a19"; // ma, nra + e

describe("the letter table", () => {
  it("has the 138 syllables, 23 letters and 5 vowel signs, all with a clip", () => {
    const cells = realCells();
    expect(cells).toHaveLength(138);
    expect(cells.every((c) => c.audio)).toBe(true);
    const index = buildIndex({ syllables: cells });
    expect(index.letters.size).toBe(23);
    expect(index.signs.size).toBe(5);
    expect(index.byText.size).toBe(138);
  });
});

describe("the cut of a Lontara text", () => {
  const index = buildIndex(data());

  it("cuts ma and nre from the word of the owner, as the engine does", () => {
    const tokens = parseSyllables(MA_NRE, index);
    expect(tokens.map((t) => t.key)).toEqual(["ma_a", "nra_e"]);
    expect(tokens.map((t) => t.roman)).toEqual(["ma", "nre"]);
    expect(tokens.every((t) => t.reason === "ok")).toBe(true);
  });

  it("cuts the examples of the engine tests the same way", () => {
    // KA, KA + i, NRA + o
    expect(parseSyllables("\u1a00\u1a00\u1a17\u1a0b\u1a1a", index).map((t) => t.key)).toEqual(["ka_a", "ka_i", "nra_o"]);
  });

  it("gives every one of the 138 syllables back as itself, alone and all in a row", () => {
    const cells = realCells();
    for (const cell of cells) {
      const tokens = parseSyllables(cell.text, index);
      expect(tokens.map((t) => t.key), cell.key).toEqual([cell.key]);
    }
    const all = parseSyllables(cells.map((c) => c.text).join(""), index);
    expect(all.map((t) => t.key)).toEqual(cells.map((c) => c.key));
  });

  it("leaves white space and the marks out and reports everything else that it cannot sound", () => {
    expect(parseSyllables(`${MA_NRE} ${MA_NRE}`, index)).toHaveLength(4);
    expect(parseSyllables(`\u1a06\u1a1e\u1a0b\u1a1f`, index).map((t) => t.key)).toEqual(["ma_a", "nra_a"]);
    // a vowel sign without a letter, and a character that is not Lontara
    const odd = parseSyllables("\u1a19x", index);
    expect(odd.map((t) => [t.text, t.key, t.reason])).toEqual([
      ["\u1a19", null, "unknown"],
      ["x", null, "unknown"],
    ]);
  });

  it("reports a syllable that has no clip, and does not give it a key", () => {
    const without = buildIndex(data(["nra_e"]));
    const tokens = parseSyllables(MA_NRE, without);
    expect(tokens.map((t) => [t.key, t.reason])).toEqual([
      ["ma_a", "ok"],
      [null, "no_clip"],
    ]);
    expect(tokens[1].roman).toBe("nre");
  });
});

describe("the sequence of clips", () => {
  const index = buildIndex(data());

  it("sounds ma and then nre, one clip for each syllable, with a short pause between and none at the end", () => {
    const sequence = buildSequence("w", [{ group: "g", text: MA_NRE }], index);
    expect(sequence.items.map((i) => i.key)).toEqual(["ma_a", "nra_e"]);
    expect(sequence.items.map((i) => i.pauseAfter)).toEqual([SYLLABLE_PAUSE_MS, 0]);
    expect(sequence.items.map((i) => [i.group, i.index])).toEqual([["g", 0], ["g", 1]]);
    expect(sequence.missing).toEqual([]);
  });

  it("puts a longer pause between words, and keeps the group and the place of every syllable", () => {
    const sequence = buildSequence("line", [{ group: "a", text: MA_NRE }, { group: "b", text: MA_NRE }], index);
    expect(sequence.items.map((i) => i.pauseAfter)).toEqual([SYLLABLE_PAUSE_MS, WORD_PAUSE_MS, SYLLABLE_PAUSE_MS, 0]);
    expect(sequence.items.map((i) => `${i.group}${i.index}`)).toEqual(["a0", "a1", "b0", "b1"]);
  });

  it("skips a syllable without a clip with a pause, and names it", () => {
    const sequence = buildSequence("w", [{ group: "g", text: MA_NRE }], buildIndex(data(["ma_a"])), {});
    expect(sequence.items.map((i) => i.key)).toEqual([null, "nra_e"]);
    expect(sequence.items[0].pauseAfter).toBe(MISSING_PAUSE_MS);
    expect(sequence.missing.map(syllableName)).toEqual(["\u1a06 ma"]);
  });

  it("has an empty sequence for a text without syllables, and the pauses can be set", () => {
    expect(buildSequence("w", [{ group: "g", text: " " }], index).items).toEqual([]);
    const row = buildSequence("row", [{ group: "a", text: "\u1a00" }, { group: "b", text: "\u1a00\u1a17" }], index, { wordPause: 250 });
    expect(row.items.map((i) => i.pauseAfter)).toEqual([250, 0]);
  });

  it("is one clip for a cell that is pressed alone", () => {
    const one = singleSequence("ka_ae", "");
    expect(one.items.map((i) => i.key)).toEqual(["ka_ae"]);
    expect(one.id).toBe("cell:ka_ae");
  });
});

describe("the marks on a text", () => {
  const index = buildIndex(data());

  it("lights the syllable that sounds and marks the ones that have no clip", () => {
    expect(markSyllables(MA_NRE, index, 1, new Set())).toEqual([
      { text: "\u1a06", mark: null },
      { text: "\u1a0b\u1a19", mark: "lit" },
    ]);
    expect(markSyllables(MA_NRE, index, -1, new Set([0])).map((m) => m.mark)).toEqual(["missing", null]);
    expect(markSyllables(MA_NRE, index, 0, new Set([0])).map((m) => m.mark)).toEqual(["lit", null]);
  });

  it("keeps every character of the text", () => {
    expect(markSyllables(MA_NRE, index, 0, new Set()).map((m) => m.text).join("")).toBe(MA_NRE);
  });
});

type Page = { lines: { number: number; words: { id: string; kind?: string; lontara?: string | null }[] }[] };

describe("the real page", () => {
  const file = join(SOURCES, "resources/manuscript/vol1/page-001.json");
  const index = buildIndex(data());

  it.skipIf(!existsSync(file))("sounds every word of every line, and reports the syllables that have no clip (none today)", () => {
    const page = JSON.parse(readFileSync(file, "utf8")) as Page;
    let words = 0;
    let syllables = 0;
    const used = new Set<string>();
    const problems: string[] = [];
    for (const line of page.lines) {
      for (const word of line.words) {
        if (word.kind === "mark" || !word.lontara) continue;
        words += 1;
        for (const token of parseSyllables(word.lontara, index)) {
          syllables += 1;
          if (token.key) used.add(token.key);
          else problems.push(`${word.id} ${token.text} (${token.reason})`);
        }
      }
    }
    // The measurement is printed (run with --nocapture): words, syllables, distinct clips, and every syllable without a clip.
    console.log(`page-001: ${words} words, ${syllables} syllables, ${used.size} different clips, ${problems.length} syllables without a clip`);
    for (const problem of problems) console.log(`  no clip: ${problem}`);
    expect(words).toBeGreaterThan(200);
    expect(problems).toEqual([]);
  });

  it.skipIf(!existsSync(file))("sounds line 2 of the page in full, one group for each word", () => {
    const page = JSON.parse(readFileSync(file, "utf8")) as Page;
    const line = page.lines.find((l) => l.number === 2)!;
    const parts = line.words.filter((w) => w.lontara && w.kind !== "mark").map((w) => ({ group: w.id, text: w.lontara! }));
    const sequence = buildSequence("line2", parts, index);
    expect(parts.length).toBeGreaterThan(5);
    expect(sequence.items.length).toBeGreaterThan(parts.length);
    expect(sequence.missing).toEqual([]);
    expect(new Set(sequence.items.map((i) => i.group)).size).toBe(parts.length);
  });
});
