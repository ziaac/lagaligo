/** Tests of the meaning of a typed Latin word: the entries of the spelling, the cut into a stem and affixes, the examples. */
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { EXAMPLES } from "~/components/ReaderForm";
import { EncodeResultView } from "~/components/EncodeResultView";
import { LookupView, SHOWN_SPLITS } from "~/components/LookupView";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import type { AffixPiece, Candidate, EncodeWord, EntryInfo, Lookup, LookupSplit } from "./api";
import { pieceMeaning, pieceText } from "./lookup";

const render = (lang: Lang, node: ReturnType<typeof createElement>) =>
  renderToStaticMarkup(createElement(MemoryRouter, null, createElement(LangProvider, { value: lang }, node)));

const entry = (headword: string, page: number, en: string, id: string): EntryInfo => ({
  headword_nl: headword,
  printed_page: page,
  note: null,
  gloss_en: en,
  gloss_id: id,
  gloss_unsure: false,
});

function candidate(latin: string, modern: string, entryId: string): Candidate {
  return {
    latin,
    modern,
    tier: "flagged",
    inserted_codas: 0,
    reencode: "exact",
    omitted: [],
    evidence: [{ entry_id: entryId, ordinal: 0, weight: 4, tier: "flagged", latin_raw: latin, latin_confidence: "high", lontara_status: "agree", stored_lontara: null }],
    evidence_strength: 4,
    order_reason: "lexicon_evidence",
  } as Candidate;
}

const entries = { food: entry("Spijs", 1061, "food", "makanan"), want: entry("Willen", 1110, "to want", "mau") };

const ma: AffixPiece = { position: "prefix", form: "ma", rules: [{ rule_id: "aff-p01", kind: "prefix", meaning_en: "forms verbs or adjectives", meaning_id: "pembentuk kata kerja atau sifat", source: "convention", status: "flagged" }] };
const ka: AffixPiece = {
  position: "tail",
  form: "ka",
  rules: [
    { rule_id: "aff-c01", kind: "clitic", meaning_en: "I", meaning_id: "saya", source: "convention", status: "flagged" },
    { rule_id: "aff-c02", kind: "clitic", meaning_en: "I", meaning_id: "saya", source: "convention", status: "flagged" },
  ],
};

const manre: LookupSplit = { pieces: [ma], stem: "anre", carrier: true, level: "matthes_folded", candidates: [candidate("anr\u00ea", "anr\u00e9", "food")], tier: "flagged" };
const meloka: LookupSplit = { pieces: [ka], stem: "melo", carrier: false, level: "modern_loose", candidates: [candidate("m\u00ealo", "m\u00e9lo", "want")], tier: "flagged" };

const whole: Lookup = {
  status: "ok",
  level: "modern",
  candidates: [candidate("s\u00fbr\u00ea", "sure", "food")],
  splits_status: "not_needed",
  splits: [],
  entries,
};

describe("the pieces of a cut word", () => {
  it("writes a prefix with a hyphen after it and a tail with a hyphen before it", () => {
    expect(pieceText(ma)).toBe("ma-");
    expect(pieceText(ka)).toBe("-ka");
  });
  it("gives each distinct meaning once, in the selected language", () => {
    expect(pieceMeaning("en", ka)).toBe("I");
    expect(pieceMeaning("id", ka)).toBe("saya");
    const two: AffixPiece = { ...ka, rules: [...ka.rules, { ...ka.rules[0], meaning_en: "second", meaning_id: "kedua" }] };
    expect(pieceMeaning("en", two)).toBe("I / second");
  });
});

describe("the meaning of the whole typed word", () => {
  it("says how it was matched, shows the reading with its meaning and its reference, and flags it", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(LookupView, { lookup: whole }));
      expect(html, lang).toContain(t(lang, "lookup.title"));
      expect(html, lang).toContain(t(lang, "lookup.level.modern"));
      expect(html, lang).toContain(lang === "en" ? "food" : "makanan");
      expect(html, lang).toContain("Spijs</span>, " + (lang === "en" ? "p. 1061" : "h. 1061"));
      expect(html, lang).toContain('data-tier="flagged"');
      // The modern spelling is bold with the Matthes spelling beside it.
      expect(html, lang).toContain(">sure</button>");
    }
  });
  it("has a sentence for each of the four levels, in both languages", () => {
    for (const level of ["matthes", "matthes_folded", "modern", "modern_loose"] as const) {
      for (const lang of LANGS) expect(render(lang, createElement(LookupView, { lookup: { ...whole, level } })), `${lang} ${level}`).toContain(t(lang, `lookup.level.${level}`));
    }
    expect(t("en", "lookup.level.modern")).toMatch(/q ignored/);
    expect(t("id", "lookup.level.modern_loose")).toMatch(/e dengan é dianggap sama/);
  });
});

describe("the meaning of a word that is found through its stem", () => {
  const lookup: Lookup = { status: "ok", level: null, candidates: [], splits_status: "ok", splits: [manre], splits_total: 1, entries };
  it("shows the cut with the meaning of the prefix labelled as convention, the stem with its meaning, and a reference", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(LookupView, { lookup })).replace(/&#x27;/g, "'");
      expect(html, lang).toContain(t(lang, "split.title"));
      expect(html, lang).toContain("ma-");
      expect(html, lang).toContain(`(${lang === "en" ? "forms verbs or adjectives" : "pembentuk kata kerja atau sifat"}, ${t(lang, "split.convention")})`);
      expect(html, lang).toContain("(a)nre");
      expect(html, lang).toContain(lang === "en" ? "food" : "makanan");
      expect(html, lang).toContain("Spijs</span>, " + (lang === "en" ? "p. 1061" : "h. 1061"));
      expect(html, lang).toContain(t(lang, "split.tip"));
    }
  });
  it("flags every cut, never more", () => {
    const html = render("en", createElement(LookupView, { lookup: { ...lookup, splits: [manre, meloka] } }));
    expect(html.match(/data-tier="flagged"/g)?.length).toBeGreaterThanOrEqual(2);
    expect(html).not.toContain('data-tier="proven"');
  });
  it("puts a clitic after the stem, joined by a plus", () => {
    const html = render("en", createElement(LookupView, { lookup: { ...lookup, splits: [meloka] } }));
    expect(html).toContain("-ka");
    expect(html).toMatch(/melo<\/span><span> \+ /);
  });
  it("shows at most three cuts and says how many more there are", () => {
    expect(SHOWN_SPLITS).toBe(3);
    const many: Lookup = { ...lookup, splits: [manre, meloka, manre, meloka, manre], splits_total: 8 };
    const html = render("en", createElement(LookupView, { lookup: many }));
    expect(html.match(/class="split"/g)?.length).toBe(3);
    expect(html).toContain(t("en", "split.hidden", { n: 5 }));
    expect(render("id", createElement(LookupView, { lookup: many }))).toContain(t("id", "split.hidden", { n: 5 }));
  });
});

describe("when nothing is found or the lexicon cannot be read", () => {
  it("says that no entry was found, in both languages, and shows no meaning", () => {
    const none: Lookup = { status: "ok", level: null, candidates: [], splits: [], entries: {} };
    for (const lang of LANGS) expect(render(lang, createElement(LookupView, { lookup: none }))).toContain(t(lang, "lookup.none"));
  });
  it("says that the lexicon could not be read", () => {
    for (const lang of LANGS) expect(render(lang, createElement(LookupView, { lookup: { status: "unavailable" } }))).toContain(t(lang, "lookup.unavailable"));
  });
  it("shows nothing for an answer without a lookup", () => {
    expect(render("en", createElement(LookupView, { lookup: undefined }))).toBe("");
  });
});

describe("the result card of a typed Latin word", () => {
  const word = (over: Partial<EncodeWord>): EncodeWord =>
    ({ input: "manre", tier: "flagged", lontara: "\u1a06\u1a0b\u1a19", syllables: [], omitted: [], alternatives: [], reason: null, lookup: whole, ...over }) as EncodeWord;
  it("shows the meaning after the Lontara", () => {
    const html = render("en", createElement(EncodeResultView, { word: word({}), index: 0 }));
    expect(html.indexOf(t("en", "encode.lontara"))).toBeLessThan(html.indexOf(t("en", "lookup.title")));
  });
  it("shows the meaning also for a word that cannot be written in Lontara", () => {
    const html = render("en", createElement(EncodeResultView, { word: word({ lontara: null, reason: { code: "unmapped_symbol" } as EncodeWord["reason"] }), index: 0 }));
    expect(html).toContain(t("en", "lookup.title"));
  });
});

describe("the examples of the Latin direction", () => {
  it("are words that people type in the modern spelling, with a meaning in the lexicon, and no Matthes mark", () => {
    expect(EXAMPLES.latin).toEqual(["manre", "meloka manre", "mata", "lalo"]);
    for (const example of EXAMPLES.latin) expect(example).toMatch(/^[a-z ]+$/);
  });
});
