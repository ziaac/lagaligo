/** Tests of ui-polish revision 2: the line summary, at most 3 readings, meanings, references, line matching, CSS. */
import { readFileSync } from "node:fs";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { DecodedResults, DecodeResultView } from "~/components/DecodeResultView";
import { LineMatchView } from "~/components/LineMatchBox";
import { LineSummary, sharedTier } from "~/components/LineSummary";
import { ReadingList } from "~/components/ReadingList";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import type { Candidate, DecodeWord, EntryInfo, Tier } from "./api";
import { type PageText, lineHref, matchLine, pageNumber } from "./lineMatch";
import { MAX_MEANINGS, MAX_SHOWN_READINGS, glossTexts, notWrittenLine, readingForms, readingText, references, splitReadings, summaryMeanings } from "./reading";

const render = (lang: Lang, node: ReturnType<typeof createElement>) =>
  renderToStaticMarkup(createElement(MemoryRouter, null, createElement(LangProvider, { value: lang }, node)));
const count = (html: string, pattern: RegExp) => html.match(pattern)?.length ?? 0;

function entry(id: string, over: Partial<EntryInfo> = {}): [string, EntryInfo] {
  return [id, { headword_nl: `Head ${id}`, printed_page: 100 + Number(id.replace(/\D/g, "") || 0), note: null, gloss_en: `en ${id}`, gloss_id: `id ${id}`, gloss_unsure: false, ...over }];
}

/** A candidate. `entryIds` are the entries that support it, strongest first (weights 4, 3, 2, ...). */
function candidate(latin: string, entryIds: string[] = [], over: Partial<Candidate> = {}): Candidate {
  return {
    latin,
    tier: "flagged",
    inserted_codas: 0,
    reencode: "exact",
    omitted: [],
    evidence: entryIds.map((id, i) => ({
      entry_id: id,
      ordinal: 1,
      weight: Math.max(4 - i, 1),
      tier: "flagged" as Tier,
      latin_raw: latin,
      latin_confidence: "high",
      lontara_status: "agree",
      stored_lontara: null,
    })),
    evidence_strength: entryIds.length > 0 ? 4 : 0,
    order_reason: entryIds.length > 0 ? "lexicon_evidence" : "fixed_rule",
    ...over,
  } as Candidate;
}

function word(input: string, candidates: Candidate[], entryIds: string[] = [], over: Partial<DecodeWord> = {}): DecodeWord {
  return {
    input,
    tier: "flagged",
    letter_tier: "flagged",
    reason: null,
    syllables: [{ index: 0, text: input, letter: "NA", sign: "a", key: "na_a", roman_draft: "na", roman: "na", roman_unconfirmed: false, tier: "flagged" }],
    candidates,
    total_candidates: candidates.length,
    truncated: false,
    order_is_fixed_rule_only: candidates.every((c) => c.evidence.length === 0),
    entries: Object.fromEntries(entryIds.map((id) => entry(id))),
    skipped_evidence: [],
    evidence: { status: "ok", readings_found: 0, truncated: false, limit: 200 },
    verification_failures: 0,
    ...over,
  } as unknown as DecodeWord;
}

const ids = (n: number) => Array.from({ length: n }, (_, i) => `e${i + 1}`);

describe("at most 3 readings per word", () => {
  it("shows the readings with evidence, at most 3, and puts the rest behind the expander", () => {
    const list = [candidate("a1", ["e1"]), candidate("a2", ["e2"]), candidate("a3", ["e3"]), candidate("a4", ["e4"]), candidate("b1"), candidate("b2")];
    const { shown, others } = splitReadings(list);
    expect(MAX_SHOWN_READINGS).toBe(3);
    expect(shown.map((c) => c.latin)).toEqual(["a1", "a2", "a3"]);
    expect(others.map((c) => c.latin)).toEqual(["a4", "b1", "b2"]);
    expect(shown.length + others.length).toBe(list.length);
  });
  it("shows only the top reading when nothing has evidence, and keeps the others", () => {
    const list = [candidate("x1"), candidate("x2"), candidate("x3")];
    const { shown, others } = splitReadings(list);
    expect(shown.map((c) => c.latin)).toEqual(["x1"]);
    expect(others.map((c) => c.latin)).toEqual(["x2", "x3"]);
  });
  it("renders at most 3 readings and a button with the number of the others, in both languages", () => {
    const w = word("na", [candidate("a1", ["e1"]), candidate("a2", ["e2"]), candidate("a3", ["e3"]), candidate("a4", ["e4"]), candidate("b1"), candidate("b2")], ids(4));
    for (const lang of LANGS) {
      const html = render(lang, createElement(ReadingList, { word: w }));
      expect(count(html, /<li class="reading"/g), lang).toBe(3);
      expect(html, lang).toContain(t(lang, "decode.others.many", { n: 3 }));
      expect(html, lang).toContain('aria-expanded="false"');
      // Closed: the other readings are not in the page.
      expect(html, lang).not.toContain("b1");
    }
  });
  it("shows the other readings in one comma-separated line when opened", () => {
    const w = word("na", [candidate("a1", ["e1"]), candidate("b1"), candidate("b2"), candidate("b3")], ids(1));
    const html = render("en", createElement(ReadingList, { word: w, initiallyOpen: true }));
    expect(html).toContain("b1, b2, b3");
    expect(html).toContain('aria-expanded="true"');
    expect(count(html, /<li class="reading"/g)).toBe(1);
  });
  it("uses the singular for one other reading", () => {
    const w = word("na", [candidate("x1"), candidate("x2")]);
    expect(render("id", createElement(ReadingList, { word: w }))).toContain(t("id", "decode.others.one"));
  });
  it("says a cut by the cap, outside the button", () => {
    const w = word("na", [candidate("x1"), candidate("x2")], [], { truncated: true, total_candidates: 90 });
    const html = render("en", createElement(ReadingList, { word: w }));
    expect(html).toContain(t("en", "decode.shown.cut", { shown: 2, total: 90 }));
  });
});

describe("meanings, references and omitted letters of a reading", () => {
  const eight = ids(8);
  const w = word("na", [candidate("soera", eight, { omitted: [{ kind: "geminate", text: "m", before_syllable: 1 }] })], eight);
  it("lists distinct meanings strongest first, separated by semicolons", () => {
    const texts = glossTexts("en", w.candidates[0], w.entries);
    expect(texts).toEqual(eight.map((id) => `en ${id}`));
    const same = word("na", [candidate("x", ["e1", "e2"])], ["e1", "e2"]);
    same.entries.e2 = { ...same.entries.e2, gloss_en: "en e1" };
    expect(glossTexts("en", same.candidates[0], same.entries)).toEqual(["en e1"]);
  });
  it("shows 5 meanings and 'see all (N)' when there are more, and all of them when opened", () => {
    expect(MAX_MEANINGS).toBe(5);
    for (const lang of LANGS) {
      const closed = render(lang, createElement(ReadingList, { word: w }));
      expect(closed, lang).toContain([1, 2, 3, 4, 5].map((n) => `${lang} e${n}`).join("; "));
      expect(closed, lang).not.toContain(`${lang} e6`);
      expect(closed, lang).toContain(t(lang, "decode.meaning.all", { n: 8 }));
      const open = render(lang, createElement(ReadingList, { word: w, initiallyOpen: true }));
      expect(open, lang).toContain(`${lang} e8`);
      expect(open, lang).toContain(t(lang, "decode.meaning.less"));
    }
  });
  it("shows no 'see all' when there are 5 meanings or fewer", () => {
    const small = word("na", [candidate("x", ids(5))], ids(5));
    expect(render("en", createElement(ReadingList, { word: small }))).not.toContain(t("en", "decode.meaning.all", { n: 5 }));
  });
  it("keeps an uncertain gloss marked and a gloss of the other language labelled", () => {
    const x = word("na", [candidate("x", ["e1", "e2"])], ["e1", "e2"]);
    x.entries.e1 = { ...x.entries.e1, gloss_unsure: true };
    x.entries.e2 = { ...x.entries.e2, gloss_en: null, gloss_id: "hanya id" };
    const texts = glossTexts("en", x.candidates[0], x.entries);
    expect(texts[0]).toContain(t("en", "gloss.unsure"));
    expect(texts[1]).toContain("hanya id");
    expect(texts[1].toLowerCase()).toContain(t("en", "gloss.fallback.id").toLowerCase());
  });
  it("writes the reference line with the headword and the page, once per entry, strongest first", () => {
    const refs = references(w.candidates[0], w.entries);
    expect(refs.map((r) => r.id)).toEqual(eight);
    const html = render("id", createElement(ReadingList, { word: w }));
    expect(html).toContain(t("id", "decode.ref.label"));
    expect(html).toContain("Head e1</span>, h. 101");
    expect(render("en", createElement(ReadingList, { word: w }))).toContain("Head e1</span>, p. 101");
    expect(html).not.toContain("Head e8");
    expect(render("id", createElement(ReadingList, { word: w, initiallyOpen: true }))).toContain("Head e8");
  });
  it("writes the omitted letters as one small line, with where they belong", () => {
    expect(notWrittenLine("id", w.candidates[0].omitted)).toBe(`${t("id", "decode.notwritten.label")} rangkap m sebelum suku kata 2`);
    expect(notWrittenLine("en", [{ kind: "final", text: "ng", before_syllable: null }, { kind: "geminate", text: "m", before_syllable: 2 }])).toBe(
      "Not written: final ng, doubled m before syllable 3",
    );
    expect(notWrittenLine("en", [])).toBeNull();
    expect(render("en", createElement(ReadingList, { word: w }))).toContain("Not written: doubled m before syllable 2");
  });
  it("moves strength, the typed-Lontara sentence and how entries were read into the tooltip of the tier icon", () => {
    const via = word("na", [candidate("v", ["e1", "e2"], { reencode: "via_alternative", evidence_strength: 7 })], ids(2));
    const html = render("en", createElement(ReadingList, { word: via })).replace(/&#x27;/g, "'");
    expect(html).toContain(t("en", "decode.tip.strength", { strength: 7 }));
    expect(html).toContain(t("en", "decode.reencode.via_alternative"));
    expect(html).toContain(t("en", "decode.tip.group.one", { how: "two models agreed, Latin confidence high, weight 4" }));
    expect(html).toContain(t("en", "evidence.audit"));
    // And no longer as lines of the reading.
    expect(html).not.toContain('class="reading-meta');
    expect(html).not.toContain('class="reading-via');
    const fixed = render("en", createElement(ReadingList, { word: word("na", [candidate("f")]) }));
    expect(fixed).toContain(t("en", "decode.tip.fixed"));
  });
});

describe("line summary", () => {
  const words = [
    word("AA", [candidate("aa1")]),
    word("BB", [candidate("bb1", ["e1", "e2", "e3"]), candidate("bb2")], ids(3)),
    word("CC", [candidate("cc1", ["e1"])], ["e1"], { tier: "proven" as Tier }),
    word("DD", [], [], { tier: "out_of_scope" as Tier, reason: { code: "unmapped_symbol" } as unknown as DecodeWord["reason"] }),
  ];
  it("gives at most the two strongest meanings of the top reading, never a guess", () => {
    expect(summaryMeanings("en", words[1])).toEqual(["en e1", "en e2"]);
    expect(summaryMeanings("id", words[1])).toEqual(["id e1", "id e2"]);
    expect(summaryMeanings("en", words[0])).toEqual([]);
    expect(summaryMeanings("en", words[3])).toEqual([]);
  });
  it("has one column per word with the Lontara, the top reading and the meanings, and a dash where there is none", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(LineSummary, { words }));
      expect(count(html, /<li class="summary-column"/g), lang).toBe(4);
      expect(html, lang).toContain(`>${lang} e1; ${lang} e2<`);
      expect(html, lang).toContain(">aa1<");
      expect(html, lang).toContain(">cc1<");
      expect(html, lang).not.toContain("bb2");
      // AA has no evidence, DD is out of scope: both get the dash and its explanation.
      expect(count(html, new RegExp(`aria-label="${t(lang, "summary.none")}"`, "g")), lang).toBe(2);
      expect(html, lang).toContain(t(lang, "summary.note"));
    }
  });
  it("shows the tier icon once in the heading when all words share it, else once per column", () => {
    const same = [word("AA", [candidate("a")]), word("BB", [candidate("b")])];
    expect(sharedTier(same)).toBe("flagged");
    expect(count(render("en", createElement(LineSummary, { words: same })), /class="tier-icon-button/g)).toBe(1);
    expect(sharedTier(words)).toBeNull();
    expect(count(render("en", createElement(LineSummary, { words })), /class="tier-icon-button/g)).toBe(4);
    expect(render("en", createElement(LineSummary, { words }))).toContain('data-tier="proven"');
    expect(render("en", createElement(LineSummary, { words }))).toContain('data-tier="out_of_scope"');
  });
  it("is shown only for more than one word, and the order paragraph appears once, in the heading tooltip", () => {
    const one = render("en", createElement(DecodedResults, { words: [words[1]] }));
    expect(one).not.toContain("line-summary");
    const many = render("en", createElement(DecodedResults, { words: [words[0], words[1], words[2]] })).replace(/&#x27;/g, "'");
    expect(many).toContain("line-summary");
    expect(count(many, new RegExp(t("en", "decode.order.evidence").slice(0, 30), "g"))).toBe(1);
    expect(many).not.toContain("This is not a likelihood");
    expect(count(many, /Possible readings/g)).toBe(1);
  });
  it("does not say that the order is not a likelihood in either language, and does not repeat the order per word", () => {
    for (const lang of LANGS) {
      expect(t(lang, "decode.order.fixed")).not.toMatch(/likelihood|kemungkinan\./);
      const html = render(lang, createElement(DecodedResults, { words }));
      expect(count(html, new RegExp(t(lang, "decode.order.fixed").slice(0, 25), "g")) + count(html, new RegExp(t(lang, "decode.order.evidence").slice(0, 25), "g"))).toBe(1);
    }
  });
});

describe("one card per word, no card inside a card", () => {
  it("renders each word as one article and nothing with a card class inside it", () => {
    const html = render("en", createElement(DecodedResults, { words: [word("AA", [candidate("a", ["e1"])], ["e1"]), word("BB", [candidate("b")])] }));
    const cards = html.split("<article").slice(1);
    expect(cards).toHaveLength(2);
    for (const card of cards) {
      const body = card.slice(card.indexOf(">") + 1);
      expect(body).not.toMatch(/class="[^"]*(result-card|word-card|panel|card)[^"]*"/);
    }
  });
  it("shows the letters as one small line with an accessible name, and no heading or (i) for it", () => {
    const html = render("en", createElement(DecodeResultView, { word: word("AA", [candidate("a")]), index: 0 }));
    expect(html).toContain(`aria-label="${t("en", "decode.letters.title")}"`);
    expect(html).not.toContain(`>${t("en", "decode.letters.title")}<`);
    expect(html).not.toContain("info-tip-button");
  });
});

describe("matching a typed text to a line of the demo page", () => {
  const page: PageText = {
    page_id: "p1",
    source: { folio: "Vol. 1, scan 10 (pencil page number 1)" },
    lines: [
      {
        id: "l01",
        number: 1,
        words: [
          { id: "l01w01", kind: "word", lontara: "\u1a15\u1a17", edition_latin: "IA" },
          { id: "l01w02", kind: "word", lontara: "\u1a0a\u1a15\u1a19", edition_latin: "NA\u00c9" },
        ],
      },
      {
        id: "l02",
        number: 2,
        words: [
          { id: "l02w01", kind: "word", lontara: "\u1a11", edition_latin: "ri" },
          { id: "l02w02", kind: "mark", lontara: null },
          { id: "l02w03", kind: "word", lontara: "\u1a12", split: "start", edition_latin: "Mata" },
        ],
      },
    ],
  };
  it("matches the Lontara words of a line, as whole sequences", () => {
    const m = matchLine("lontara", "\u1a15\u1a17  \u1a0a\u1a15\u1a19", page);
    expect(m).toEqual({ lineId: "l01", number: 1, page: "1", edition: "IA NA\u00c9", wordIds: ["l01w01", "l01w02"] });
  });
  it("matches the edition spelling in Latin mode, ignoring case, and keeps the edition as stored", () => {
    const m = matchLine("latin", "ia na\u00e9", page);
    expect(m?.lineId).toBe("l01");
    expect(m?.edition).toBe("IA NA\u00c9");
    expect(matchLine("latin", "IA NAE", page)).toBeNull();
  });
  it("does not match part of a line, more than a line, another order, or an empty text", () => {
    expect(matchLine("lontara", "\u1a15\u1a17", page)).toBeNull();
    expect(matchLine("lontara", "\u1a15\u1a17 \u1a0a\u1a15\u1a19 \u1a11", page)).toBeNull();
    expect(matchLine("lontara", "\u1a0a\u1a15\u1a19 \u1a15\u1a17", page)).toBeNull();
    expect(matchLine("latin", "   ", page)).toBeNull();
  });
  it("ignores a mark inside a line and compares words only", () => {
    expect(matchLine("lontara", "\u1a11 \u1a12", page)?.lineId).toBe("l02");
  });
  it("reads the page number from the folio and falls back to the folio text as stored", () => {
    expect(pageNumber("Vol. 1, scan 10 (pencil page number 12)")).toBe("12");
    expect(pageNumber("Vol. 2, unnumbered")).toBe("Vol. 2, unnumbered");
  });
  it("links to the line on the manuscript page in the same language", () => {
    const m = matchLine("lontara", "\u1a15\u1a17 \u1a0a\u1a15\u1a19", page);
    expect(m && lineHref("id", m)).toBe("/id/manuscript?sel=l01w01,l01w02");
  });
  it("shows the line, the edition reading and the link, and no translation of the edition", () => {
    const m = matchLine("lontara", "\u1a15\u1a17 \u1a0a\u1a15\u1a19", page);
    if (!m) throw new Error("no match");
    for (const lang of LANGS) {
      const html = render(lang, createElement(LineMatchView, { match: m }));
      expect(html, lang).toContain(t(lang, "match.title", { page: "1", line: 1 }));
      expect(html, lang).toContain(t(lang, "match.edition"));
      expect(html, lang).toContain("IA NA\u00c9");
      expect(html, lang).toContain(`href="/${lang}/manuscript?sel=l01w01,l01w02"`);
    }
    expect(t("id", "match.title", { page: "1", line: 3 })).toBe("Baris ini ada di naskah NBG 188, halaman 1, baris 3.");
    expect(Object.keys(JSON.parse(readFileSync("app/i18n/id.json", "utf8"))).filter((k) => k.startsWith("match."))).toEqual(["match.title", "match.edition", "match.link"]);
  });
});

describe("style rules of the stylesheet", () => {
  const css = readFileSync("app/app.css", "utf8");
  it("has no uppercase and no letter spacing anywhere", () => {
    expect(css).not.toMatch(/text-transform/);
    expect(css).not.toMatch(/letter-spacing/);
  });
  it("limits a tooltip to 24 rem", () => {
    expect(css).toMatch(/\.info-tip-body \{[^}]*max-width: min\(24rem, 80vw\)/);
  });
  it("puts no border on the left of a box", () => {
    expect(css).not.toMatch(/border-left\s*:/);
  });
  it("has no rule for the removed classes", () => {
    for (const name of [".candidate-list", ".candidate ", ".evidence-card", ".reason-dot", ".syllable-strip"]) expect(css, name).not.toContain(name);
  });
});

describe("modern spelling next to the Matthes spelling", () => {
  const withModern = (latin: string, modern: string | null, ids: string[] = ["e1"]) => candidate(latin, ids, { modern } as Partial<Candidate>);
  it("makes the modern spelling the main text and keeps the Matthes spelling, also when they are equal", () => {
    expect(readingForms({ latin: "soera", modern: "sura" })).toEqual({ main: "sura", matthes: "soera", modern: true });
    expect(readingForms({ latin: "lalo", modern: "lalo" })).toEqual({ main: "lalo", matthes: null, modern: true });
    expect(readingText({ latin: "soera", modern: "sura" })).toBe("sura (soera)");
  });
  it("shows the Matthes spelling alone when there is no modern spelling, without any message", () => {
    expect(readingForms({ latin: "a-b", modern: null })).toEqual({ main: "a-b", matthes: null, modern: false });
    expect(readingForms({ latin: "a-b" })).toEqual({ main: "a-b", matthes: null, modern: false });
    const html = render("en", createElement(ReadingList, { word: word("na", [withModern("a-b", null)], ["e1"]) }));
    expect(html).toContain(">a-b<");
    expect(html).not.toContain(t("en", "decode.modern.tip"));
    expect(html).not.toContain("reading-matthes");
    expect(html).not.toMatch(/error|galat|gagal|failed/i);
  });
  it("shows the modern spelling in bold with the tooltip, and the Matthes spelling small and muted, in both languages", () => {
    const w = word("na", [withModern("soera", "sura")], ["e1"]);
    for (const lang of LANGS) {
      const html = render(lang, createElement(ReadingList, { word: w })).replace(/&#x27;/g, "'");
      expect(html, lang).toMatch(/<button[^>]*class="spelling-button t-latin reading-latin"[^>]*>sura<\/button>/);
      expect(html, lang).toMatch(/<span class="t-detail reading-matthes" lang="und">soera<\/span>/);
      expect(html, lang).toContain(`role="tooltip"`);
      expect(html, lang).toContain(t(lang, "decode.modern.tip"));
    }
    expect(t("id", "decode.modern.tip")).toBe(
      "Ejaan modern diturunkan dari ejaan Matthes dengan tabel aturan, belum ditinjau pembaca Lontara. Hamzah (q) tidak ditulis Matthes, jadi tidak muncul di sini.",
    );
    expect(t("en", "decode.modern.tip")).toMatch(/not yet reviewed by a reader of Lontara/);
    expect(t("en", "decode.modern.tip")).toMatch(/glottal stop \(q\) is not written by Matthes/);
  });
  it("writes the other readings with both spellings, and the summary column with the same component", () => {
    const w = word("na", [withModern("a1", "b1"), withModern("x1", "x1", []), withModern("y1", "z1", [])], ["e1"]);
    expect(render("en", createElement(ReadingList, { word: w, initiallyOpen: true }))).toContain("x1, z1 (y1)");
    const summary = render("en", createElement(LineSummary, { words: [w, w] }));
    expect(summary).toContain(">b1</button>");
    expect(summary).toContain(">a1</span>");
  });
  it("does not change the tier: the modern spelling is only a spelling", () => {
    const html = render("en", createElement(ReadingList, { word: word("na", [withModern("soera", "sura")], ["e1"]) }));
    expect(html).toContain('data-tier="flagged"');
  });
  it("is on the Disclaimer page with its numbers in both languages, and the reference to the document", () => {
    for (const lang of LANGS) {
      const text = t(lang, "disclaimer.claims.modern");
      expect(text, lang).toContain("docs/modern-spelling.md");
      for (const n of ["218", "54", "111", "49", "68", "61"]) expect(text, `${lang} ${n}`).toContain(n);
    }
  });
});