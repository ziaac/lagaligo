import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { PageViewer } from "~/components/PageViewer";
import { TextToggle } from "~/components/TextToggle";
import { LangProvider } from "~/i18n/context";
import { LANGS, t, type MessageKey } from "~/i18n";
import type { Tier } from "./api";
import { parseFeedbackQuery } from "./feedback";
import { tierKey } from "./reasons";
import {
  boxStyle,
  countMarkers,
  decodeTexts,
  lontaraWidthEm,
  readShowText,
  writeShowText,
  extendSelection,
  neighbour,
  parseSelection,
  selectionFeedbackHref,
  selectionParam,
  readerHref,
  wholeLine,
  type MarkerReason,
  type ViewerPage,
  type ViewerWord,
} from "./viewer";

const SOURCES = process.env.SOURCES_DIR ?? "/sources";
function source(path: string): string {
  const full = join(SOURCES, path);
  if (!existsSync(full)) throw new Error(`source file ${path} is not mounted at ${full}`);
  return readFileSync(full, "utf8");
}

const reading = (tier: Tier, reason: MarkerReason, text?: string, joined?: string) => ({
  marker_tier: tier,
  marker_reason: reason,
  ...(text ? { decoded_text: text, joined_with: joined ?? null } : {}),
});

const word = (id: string, over: Partial<ViewerWord> = {}): ViewerWord => ({
  id,
  lontara: "\u1a00",
  box: [0, 0, 10, 10],
  legibility: "clear",
  reading: reading("flagged", "edition_aligned", `\u1a00${id}`),
  ...over,
});

/** An invented page: line 2 is listed before line 1 on purpose, the order of reading follows the number. */
const page: ViewerPage = {
  page_id: "fake",
  format_version: 2,
  source: { manuscript: "m", holder: "h", folio: "f", url: "https://x.invalid", rights: "r", retrieved_on: "2026-01-01" },
  image: { file: "x.png", width: 100, height: 100, alt: { en: "a", id: "a" } },
  transcription: { status: "edition_aligned", produced_by: "p", produced_on: "2026-01-01", reviewed_by: null, reviewed_on: null },
  lines: [
    {
      id: "b",
      number: 2,
      box: [0, 20, 100, 10],
      words: [word("b1", { split: "end", reading: reading("flagged", "uncertain_word", "JOINED", "a3") }), word("b2", { reading: reading("out_of_scope", "engine", "\u1a03") })],
    },
    {
      id: "a",
      number: 1,
      box: [0, 0, 100, 10],
      words: [
        word("a1"),
        word("m1", { kind: "mark", lontara: "\u1a1e", reading: undefined }),
        word("a2", { lontara: null, legibility: "unreadable", reading: reading("out_of_scope", "not_transcribed") }),
        word("a3", { split: "start", reading: reading("flagged", "uncertain_word", "JOINED", "b1") }),
      ],
    },
  ],
};

describe("markers", () => {
  it("counts the listed words by the tier they received, and marks apart", () => {
    expect(countMarkers(page)).toEqual({ proven: 0, flagged: 3, out_of_scope: 2, words: 5, marks: 1 });
  });

  it("have a short tooltip of at most 8 words for every combination the backend gives", () => {
    const combinations: [Tier, MarkerReason][] = [
      ["proven", "engine"],
      ["flagged", "engine"],
      ["flagged", "draft_text"],
      ["flagged", "edition_aligned"],
      ["flagged", "uncertain_word"],
      ["out_of_scope", "engine"],
      ["out_of_scope", "not_transcribed"],
    ];
    for (const lang of LANGS) {
      for (const [tier, reason] of combinations) {
        const tip = t(lang, "viewer.marker.tip", { tier: t(lang, tierKey(tier)), reason: t(lang, `viewer.reason.${reason}` as MessageKey) });
        expect(tip.split(/\s+/).length, `${lang}: ${tip}`).toBeLessThanOrEqual(8);
      }
    }
  });

  it("are never decided by the viewer code: no file of the viewer assigns a tier or reads the Engine tier", () => {
    const files = [
      "app/lib/viewer.ts",
      "app/routes/manuscript.tsx",
      "app/components/PageViewer.tsx",
      "app/components/WordButton.tsx",
      "app/components/WordMarker.tsx",
      "app/components/ReadingMenu.tsx",
      "app/components/SelectionResult.tsx",
      "app/components/ViewerLegend.tsx",
      "app/components/EdLatin.tsx",
      "app/components/TextToggle.tsx",
    ];
    for (const file of files) {
      const code = readFileSync(file, "utf8");
      expect(code, file).not.toMatch(/(marker_tier|tier)\s*[:=]\s*["'](proven|flagged|out_of_scope)["']/);
      // engine_tier may be declared in the type, but no display code reads it.
      const uses = code.split("\n").filter((line) => line.includes("engine_tier") && !/^\s*engine_tier\?: Tier;/.test(line));
      expect(uses, file).toEqual([]);
    }
  });
});

describe("selection", () => {
  it("comes from word ids in the URL and stays inside one line", () => {
    expect(parseSelection("a1,a3", page)?.words.map((w) => w.id)).toEqual(["a1", "a3"]);
    expect(parseSelection("a1,b1", page)).toBeUndefined();
    expect(parseSelection("zz", page)).toBeUndefined();
    expect(parseSelection("<b>", page)).toBeUndefined();
    expect(parseSelection(null, page)).toBeUndefined();
    expect(selectionParam(wholeLine(page.lines[1]))).toBe("a1,m1,a2,a3");
  });

  it("grows by the previous or next word of the same line, and not past its ends", () => {
    const one = parseSelection("m1", page)!;
    expect(extendSelection(one, "previous")?.words.map((w) => w.id)).toEqual(["a1", "m1"]);
    expect(extendSelection(one, "next")?.words.map((w) => w.id)).toEqual(["m1", "a2"]);
    expect(extendSelection(parseSelection("a1", page)!, "previous")).toBeUndefined();
    expect(extendSelection(parseSelection("a3", page)!, "next")).toBeUndefined();
  });

  it("moves with the arrow keys in the order of reading", () => {
    expect(neighbour(page, "a3", "ArrowRight")).toBe("b1");
    expect(neighbour(page, "b1", "ArrowLeft")).toBe("a3");
    expect(neighbour(page, "a1", "ArrowDown")).toBe("b1");
    expect(neighbour(page, "a3", "ArrowDown")).toBe("b2");
    expect(neighbour(page, "b2", "ArrowUp")).toBe("m1");
    expect(neighbour(page, "a1", "ArrowUp")).toBeUndefined();
  });
});

describe("links of the menu", () => {
  it("send each Engine text once, the joined word of a split word, and never marks or unreadable words", () => {
    expect(decodeTexts(wholeLine(page.lines[1]).words)).toEqual(["\u1a00a1", "JOINED"]);
    expect(decodeTexts([...page.lines[1].words, ...page.lines[0].words])).toEqual(["\u1a00a1", "JOINED", "\u1a03"]);
    expect(decodeTexts([page.lines[1].words[1], page.lines[1].words[2]])).toEqual([]);
  });

  it("open the Words and sentences page in Lontara mode in the same language", () => {
    const href = readerHref("id", wholeLine(page.lines[1]).words)!;
    const url = new URL(href, "http://x");
    expect(url.pathname).toBe("/id/read");
    expect(url.searchParams.get("mode")).toBe("lontara");
    expect(url.searchParams.get("text")).toBe("\u1a00a1 JOINED");
    expect(readerHref("en", [page.lines[1].words[1]])).toBeUndefined();
  });

  it("open the Feedback page with the ids, and the report action with the kind line_reading", () => {
    const selection = parseSelection("a1,m1", page)!;
    const feedback = new URL(selectionFeedbackHref("en", page, selection), "http://x");
    expect(parseFeedbackQuery(feedback.searchParams)).toEqual({ kind: undefined, context: { page_id: "fake", line_id: "a", word_ids: ["a1", "m1"] } });
    const report = new URL(selectionFeedbackHref("en", page, selection, "line_reading"), "http://x");
    expect(parseFeedbackQuery(report.searchParams).kind).toBe("line_reading");
  });
});

describe("the text on the image", () => {
  const render = (showText: boolean, lang: "en" | "id" = "en") =>
    renderToStaticMarkup(
      createElement(
        LangProvider,
        { value: lang },
        createElement(PageViewer, {
          page,
          imageUrl: "/x.png",
          zoom: 100,
          onImageError: () => {},
          showText,
          selectedIds: [],
          activeId: "a1",
          onOpen: () => {},
          onSelectLine: () => {},
          onKeyDown: () => {},
        }),
      ),
    );

  it("is hidden at first: no text is drawn, every word stays a button", () => {
    const html = render(false);
    expect(html).toContain("text-hidden");
    expect(html).not.toContain("word-text");
    expect(html.match(/class="word-button/g)?.length).toBe(6);
  });

  it("is drawn when shown", () => {
    const html = render(true);
    expect(html).toContain("text-shown");
    expect(html.match(/class="word-text/g)?.length).toBe(5);
  });

  it("is hidden unless it was shown earlier in the session", () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readShowText(undefined)).toBe(false);
    expect(readShowText(storage)).toBe(false);
    writeShowText(storage, true);
    expect(readShowText(storage)).toBe(true);
    writeShowText(storage, false);
    expect(readShowText(storage)).toBe(false);
    const broken = {
      getItem: () => {
        throw new Error("blocked");
      },
    };
    expect(readShowText(broken)).toBe(false);
  });

  it("has one switch with the same label in both states, its state in aria-pressed", () => {
    for (const lang of LANGS) {
      for (const shown of [false, true]) {
        const html = renderToStaticMarkup(createElement(LangProvider, { value: lang }, createElement(TextToggle, { shown, onToggle: () => {} })));
        expect(html).toContain(`aria-pressed="${shown}"`);
        expect(html).toContain(t(lang, "viewer.text.show"));
      }
    }
    expect(t("en", "viewer.text.show")).toBe("Show text");
    expect(t("id", "viewer.text.show")).toBe("Tampilkan teks");
  });

  it("gets a size at which its estimated width fits the box", () => {
    const wide = boxStyle([0, 0, 50, 20], page, "\u1a00\u1a01\u1a02\u1a03\u1a04\u1a05");
    const size = parseFloat(wide["--word-size"]);
    // 6 letters of about 0.8 em must fit 50 percent of the width (in cqw).
    expect(size * lontaraWidthEm("\u1a00\u1a01\u1a02\u1a03\u1a04\u1a05")).toBeLessThanOrEqual(50);
    const short = boxStyle([0, 0, 50, 10], page, "\u1a00");
    expect(parseFloat(short["--word-size"])).toBeCloseTo(10 * 0.62, 3);
  });
});

describe("the real page", () => {
  it("names its edition 2017, as the short label of the Edition Latin does", () => {
    const real = JSON.parse(source("resources/manuscript/vol1/page-001.json")) as { text_source: { citation: string } };
    expect(real.text_source.citation).toContain("2017");
    for (const lang of LANGS) expect(t(lang, "viewer.edition.label")).toContain("2017");
  });

  it("can select every split pair and every whole line", () => {
    const real = JSON.parse(source("resources/manuscript/vol1/page-001.json")) as ViewerPage;
    for (const line of real.lines) {
      const selection = parseSelection(selectionParam(wholeLine(line)), real);
      expect(selection?.words.length, line.id).toBe(line.words.length);
    }
  });
});
