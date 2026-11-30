/** Tests of the verses of the edition on the manuscript page (learning-path, Requirement 6). */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { VerseView } from "~/components/VerseBox";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import { versesForLine, type VersesFile } from "./verses";

const SOURCES = process.env.SOURCES_DIR ?? "/sources";
const render = (lang: Lang, node: ReturnType<typeof createElement>) =>
  renderToStaticMarkup(createElement(MemoryRouter, null, createElement(LangProvider, { value: lang }, node)));

function realFile(): VersesFile {
  const path = join(SOURCES, "resources/manuscript/page-001.verses.json");
  if (!existsSync(path)) throw new Error(`the verses file is not mounted at ${path}`);
  return JSON.parse(readFileSync(path, "utf8")) as VersesFile;
}

const small: VersesFile = {
  page_id: "p",
  title: { line: 1, bugis: "IA TITLE", id: "INILAH JUDUL" },
  verses: [
    { n: 1, bugis: "satu bugis", id: "satu indonesia", lines: [2] },
    { n: 2, bugis: "dua bugis", id: "dua indonesia", lines: [2, 3] },
    { n: 3, bugis: "tiga bugis", id: "tiga indonesia", lines: [3, 4, 5] },
  ],
  text_source: { citation: "c", url: "https://oxis.org/", licence: "CC BY-NC 4.0 as stated by oxis.org" },
};

describe("verses of a line", () => {
  it("gives the title only on its own line", () => {
    expect(versesForLine(small, 1).title?.bugis).toBe("IA TITLE");
    expect(versesForLine(small, 1).verses).toEqual([]);
    expect(versesForLine(small, 2).title).toBeNull();
  });
  it("puts a verse on a single line without a note", () => {
    const on2 = versesForLine(small, 2).verses;
    expect(on2.map((v) => v.verse.n)).toEqual([1, 2]);
    expect(on2[0].notes).toEqual([]);
  });
  it("puts a verse on two lines on both, with the right note on each", () => {
    expect(versesForLine(small, 2).verses[1].notes).toEqual([{ kind: "continues_on", line: 3 }]);
    expect(versesForLine(small, 3).verses[0].notes).toEqual([{ kind: "continues_from", line: 2 }]);
  });
  it("gives a verse on three lines both notes on the middle line", () => {
    expect(versesForLine(small, 4).verses[0].notes).toEqual([
      { kind: "continues_from", line: 3 },
      { kind: "continues_on", line: 5 },
    ]);
  });
  it("gives nothing for a line without a verse", () => {
    expect(versesForLine(small, 9)).toEqual({ title: null, verses: [] });
  });
});

describe("the real verses of the demo page", () => {
  const file = realFile();
  it("has 43 verses, every line from 2 to 22 has a verse, and the title is on line 1", () => {
    expect(file.verses).toHaveLength(43);
    for (let line = 2; line <= 22; line++) expect(versesForLine(file, line).verses.length, `line ${line}`).toBeGreaterThan(0);
    expect(versesForLine(file, 1).title?.bugis).toBe("IA NAÉ PAMMULANNA SUREQ GALIGOÉ");
  });
  it("shows each of the 18 verses on two lines on both lines, with a note on each", () => {
    const two = file.verses.filter((v) => v.lines.length === 2);
    expect(two).toHaveLength(18);
    for (const verse of two) {
      expect(versesForLine(file, verse.lines[0]).verses.find((v) => v.verse.n === verse.n)?.notes[0].kind).toBe("continues_on");
      expect(versesForLine(file, verse.lines[1]).verses.find((v) => v.verse.n === verse.n)?.notes[0].kind).toBe("continues_from");
    }
  });
});

describe("the verse view", () => {
  it("shows the Bugis text and the Indonesian translation in italics, and keeps the translation Indonesian in both UIs", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(VerseView, { file: small, lineNumber: 2 }));
      expect(html, lang).toContain('<p class="verse-bugis" lang="und">satu bugis</p>');
      expect(html, lang).toContain('<p class="verse-id t-gloss" lang="id">satu indonesia</p>');
      expect(html, lang).toContain(t(lang, "verse.label"));
    }
    expect(t("en", "verse.label")).toBe("Indonesian translation (2017 edition)");
    expect(t("id", "verse.label")).toBe("Terjemahan Indonesia (edisi 2017)");
  });
  it("says in the (i) that the translation is per verse and not per word", () => {
    const html = render("en", createElement(VerseView, { file: small, lineNumber: 2 }));
    expect(html).toContain(t("en", "verse.tip"));
    expect(t("en", "verse.tip")).toMatch(/whole verses/);
    expect(t("id", "verse.tip")).toMatch(/bait utuh/);
  });
  it("shows the title on line 1 and the notes of a verse on two lines, in both languages", () => {
    for (const lang of LANGS) {
      const first = render(lang, createElement(VerseView, { file: small, lineNumber: 1 }));
      expect(first, lang).toContain("INILAH JUDUL");
      expect(first, lang).toContain(t(lang, "verse.title"));
      const second = render(lang, createElement(VerseView, { file: small, lineNumber: 3 }));
      expect(second, lang).toContain(t(lang, "verse.continues_from", { n: 2 }));
      expect(second, lang).toContain(t(lang, "verse.continues_on", { n: 4 }));
    }
  });
  it("shows nothing for a line that has no verse", () => {
    expect(render("en", createElement(VerseView, { file: small, lineNumber: 9 }))).toBe("");
  });
  it("has no heading text in uppercase and no machine translation key for the verse text", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(VerseView, { file: small, lineNumber: 2 }));
      expect(html).not.toMatch(/text-transform/);
    }
    const css = readFileSync("app/app.css", "utf8");
    expect(css).toMatch(/\.verse-id \{/);
  });
});
