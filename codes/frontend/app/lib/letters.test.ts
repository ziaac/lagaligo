/** Tests of the letters and sounds page: the table, the buttons, the tiers, the sound source, and that nothing plays by itself. */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { SoundSource } from "~/components/SoundSource";
import { SyllableTable } from "~/components/SyllableTable";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import Letters from "~/routes/letters";
import type { LetterCell, LettersData } from "./api";
import { cellName, letterRows, onlySpeaker, withoutSound } from "./letters";

const render = (lang: Lang, node: ReturnType<typeof createElement>) =>
  renderToStaticMarkup(createElement(MemoryRouter, null, createElement(LangProvider, { value: lang }, node)));
const plain = (html: string) => html.replace(/&#x27;/g, "'");

const VOWELS = ["a", "i", "u", "e", "o", "ae"];
const CONSONANTS = ["KA", "GA", "NGA", "NGKA", "PA", "BA", "MA", "MPA", "TA", "DA", "NA", "NRA", "CA", "JA", "NYA", "NCA", "YA", "RA", "LA", "VA", "SA", "A", "HA"];
const SIGN_TEXT: Record<string, string> = { a: "", i: "\u1a17", u: "\u1a18", e: "\u1a19", o: "\u1a1a", ae: "\u1a1b" };

/** The 138 syllables as the backend gives them: the e and ae columns are flagged and unconfirmed, VA is flagged, the rest proven. */
function fixture(over: (cell: LetterCell) => LetterCell = (c) => c): LettersData {
  const syllables = CONSONANTS.flatMap((consonant, row) =>
    VOWELS.map((vowel) => {
      const unconfirmed = vowel === "e" || vowel === "ae";
      return over({
        key: `${consonant.toLowerCase()}_${vowel}`,
        text: String.fromCodePoint(0x1a00 + (row % 22)) + SIGN_TEXT[vowel],
        consonant,
        vowel,
        roman: `${consonant.toLowerCase()}${vowel === "a" ? "" : vowel}`,
        roman_unconfirmed: unconfirmed,
        sign: vowel,
        tier: unconfirmed || consonant === "VA" ? "flagged" : "proven",
        audio: true,
      });
    }),
  );
  return {
    vowels: VOWELS,
    consonants: CONSONANTS,
    syllables,
    speakers: [{ speaker_code: "A", audio_source: "human", reviewed: true, reviewer: "A", review_date: "2026-11-25", review_note: "speaker listened to all 138 clips in order, none reported wrong", clips: 138 }],
    clips: 138,
    clipped: 114,
  };
}

const table = (lang: Lang, data: LettersData, playing: string | null = null) =>
  plain(render(lang, createElement(SyllableTable, { data, playing, onPlay: () => undefined })));

describe("the table", () => {
  it("has a row for each of the 23 letters and a column for each of the 6 vowels, and a cell for every one of the 138 syllables", () => {
    const rows = letterRows(fixture());
    expect(rows).toHaveLength(23);
    expect(rows.every((r) => r.cells.length === 6 && r.cells.every((c) => c !== null))).toBe(true);
    const html = table("en", fixture());
    expect(html.match(/class="syllable-button/g)?.length).toBe(138);
    expect(html.match(/<tr>/g)?.length).toBe(24);
    for (const vowel of VOWELS) expect(html).toContain(`scope="col" class="t-detail">${vowel}</th>`);
  });

  it("keeps the order of the columns a, i, u, e, o, ae in every row", () => {
    for (const row of letterRows(fixture())) expect(row.cells.map((c) => c?.vowel)).toEqual(VOWELS);
  });

  it("shows a cell that the backend did not send as empty, and never drops the row", () => {
    const data = fixture();
    data.syllables = data.syllables.filter((s) => s.key !== "ka_i");
    const rows = letterRows(data);
    expect(rows[0].cells[1]).toBeNull();
    expect(rows).toHaveLength(23);
    expect(table("en", data).match(/class="syllable-button/g)?.length).toBe(137);
  });

  it("makes every cell a button named with the syllable and its romanization", () => {
    const html = table("en", fixture());
    for (const cell of fixture().syllables) expect(html).toContain(`aria-label="${cellName(cell)}"`);
    expect(cellName({ text: "\u1a00", roman: "ka" })).toBe("\u1a00 ka");
    expect(html).not.toContain("autoplay");
  });

  it("shows the tier of every cell, and a flagged icon for each e and ae cell with the reason in its explanation, not as text", () => {
    for (const lang of LANGS) {
      const html = table(lang, fixture());
      expect(html.match(/data-tier="proven"/g)?.length, lang).toBe(138 - 23 * 2 - 4);
      expect(html.match(/data-tier="flagged"/g)?.length, lang).toBe(23 * 2 + 4);
      expect(html, lang).not.toContain("to confirm");
      expect(html, lang).toContain(t(lang, "decode.roman.unconfirmed", { sign: "ae" }));
      expect(html, lang).toContain(t(lang, "decode.roman.unconfirmed", { sign: "e" }));
    }
  });

  it("shows a syllable without a clip as a disabled button that says so", () => {
    const data = fixture((c) => (c.key === "ka_u" ? { ...c, audio: false } : c));
    for (const lang of LANGS) {
      const html = table(lang, data);
      const cell = data.syllables.find((s) => s.key === "ka_u")!;
      expect(html, lang).toContain(`aria-label="${t(lang, "letters.cell.nosound", { name: cellName(cell) })}"`);
      expect(html.match(/disabled=""/g)?.length, lang).toBe(1);
    }
    expect(withoutSound(data).map((c) => c.key)).toEqual(["ka_u"]);
  });

  it("marks the cell that plays", () => {
    const html = table("en", fixture(), "ka_a");
    expect(html.match(/is-playing/g)?.length).toBe(1);
    expect(html).toContain('aria-pressed="true"');
  });
});

describe("where the sound comes from", () => {
  it("says who spoke, that the speaker listened to every clip, that no second reader confirmed it, and how many clips are clipped, in both languages", () => {
    for (const lang of LANGS) {
      const html = plain(render(lang, createElement(SoundSource, { data: fixture() })));
      expect(html, lang).toContain(t(lang, "letters.source.speaker", { clips: 138, code: "A", source: t(lang, "letters.source.human") }));
      expect(html, lang).toContain(t(lang, "letters.source.reviewed", { clips: 138, date: "2026-11-25" }));
      expect(html, lang).toContain(t(lang, "letters.source.second_reader"));
      expect(html, lang).toContain(t(lang, "letters.source.clipped", { n: 114, total: 138 }));
      expect(html, lang).not.toContain(t(lang, "letters.source.not_reviewed"));
    }
    expect(t("en", "letters.source.second_reader")).toBe("No second reader has confirmed the pronunciation.");
  });

  it("says when the speaker did not review the clips and when several speakers are named", () => {
    const data = fixture();
    data.speakers = [{ ...data.speakers[0], reviewed: false }];
    expect(plain(render("en", createElement(SoundSource, { data })))).toContain(t("en", "letters.source.not_reviewed"));
    data.speakers = [data.speakers[0], { ...data.speakers[0], speaker_code: "B" }];
    expect(onlySpeaker(data)).toBeNull();
    expect(plain(render("en", createElement(SoundSource, { data })))).toContain(t("en", "letters.source.many", { n: 2 }));
  });

  it("names the syllables that have no sound, so that nothing is silent without a reason", () => {
    const data = fixture((c) => (c.key === "ka_a" ? { ...c, audio: false } : c));
    expect(plain(render("en", createElement(SoundSource, { data })))).toContain(t("en", "letters.source.missing", { n: 1, list: "ka" }));
  });
});

describe("the page", () => {
  it("shows a skeleton of the table while it loads, with the title, the breadcrumb and the (i), in both languages", () => {
    for (const lang of LANGS) {
      const html = plain(render(lang, createElement(Letters)));
      expect(html, lang).toContain(`<h1>${t(lang, "letters.title")} `);
      expect(html, lang).toContain("skeleton-letters");
      expect(html, lang).toContain(t(lang, "letters.tip"));
      expect(html, lang).toContain('aria-label="' + t(lang, "nav.breadcrumb") + '"');
      expect(html, lang).not.toContain("spinner");
    }
  });

  it("has a flagged statement that the vowel signs and the name Tappu are unconfirmed, in both languages", () => {
    for (const lang of LANGS) expect(t(lang, "disclaimer.unvalidated.letters")).toContain("Tappu");
  });
});

/** All source files of the app, without tests. */
function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(ts|tsx)$/.test(name) && !/\.test\.ts$/.test(name) ? [path] : [];
  });
}

describe("no sound starts by itself", () => {
  const files = sources(fileURLToPath(new URL("..", import.meta.url)));
  it("has no autoplay in any source file", () => {
    for (const file of files) expect(readFileSync(file, "utf8").toLowerCase(), file).not.toContain("autoplay");
  });

  const read = (name: string) => readFileSync(files.find((f) => f.endsWith(name))!, "utf8");
  const names = (list: string[]) => list.map((f) => f.split(/[\\/]/).pop());

  it("starts a clip in one place only: the player of the app", () => {
    const elementPlay = files.filter((f) => /\baudio\.play\(/.test(readFileSync(f, "utf8")));
    expect(names(elementPlay)).toEqual(["audio-player.ts"]);
    const asks = files.filter((f) => /\bplayer\.play\(/.test(readFileSync(f, "utf8")));
    expect(names(asks).sort()).toEqual(["SoundControl.tsx", "use-syllable-audio.ts"]);
  });

  it("asks the player only from the press of a button, never from an effect or from the render", () => {
    const button = read("SyllableButton.tsx");
    expect(button).toContain("onClick={() => onPlay(cell.key)}");
    const control = read("SoundControl.tsx");
    expect(control).toContain("onClick={press}");
    expect(control).not.toMatch(/useEffect\(/);
    // `start` is only reached from `press`
    expect(control.match(/\bstart\(/g)?.length).toBe(1);
    expect(control).toMatch(/loadIndex\(\)\.then\(start,/);
    expect(read("use-syllable-audio.ts")).not.toMatch(/useEffect\(/);
    // the page, the table and the text only hand things down
    for (const name of ["SyllableTable.tsx", "letters.tsx", "SoundingText.tsx", "WordButton.tsx"]) {
      expect(read(name), name).not.toMatch(/\.play\(|useEffect\(/);
    }
  });

  it("keeps one audio object, so that a new clip stops the one that plays", () => {
    const player = read("audio-player.ts");
    expect(player.match(/new Audio\(/g)?.length).toBe(1);
    expect(player).toMatch(/this\.audio\?\.pause\(\);/);
    expect(files.filter((f) => /new Audio\(/.test(readFileSync(f, "utf8"))).map((f) => f.split(/[\\/]/).pop())).toEqual(["audio-player.ts"]);
  });
});
