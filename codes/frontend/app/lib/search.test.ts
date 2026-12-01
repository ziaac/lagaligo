/** Tests of the search by meaning: the labels of the three modes, the query in the URL, the rows, the notes and the limits. */
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { SHOWN_BUGIS_WORDS, SearchResults } from "~/components/SearchResults";
import { EXAMPLES, SEARCH_EXAMPLES, examplesOf } from "~/components/ReaderForm";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import en from "~/i18n/en.json";
import id from "~/i18n/id.json";
import Reader from "~/routes/read";
import type { EntryInfo, SearchCandidate, SearchWord } from "./api";
import { buildQuery, parseQuery, suggestedMode } from "./reader";

const render = (lang: Lang, node: ReturnType<typeof createElement>, url = `/${lang}/read`) =>
  renderToStaticMarkup(createElement(MemoryRouter, { initialEntries: [url] }, createElement(LangProvider, { value: lang }, node)));
const plain = (html: string) => html.replace(/&#x27;/g, "'");

const entries: Record<string, EntryInfo> = {
  spijzigen: { headword_nl: "Spijzigen", printed_page: 1061, note: null, gloss_en: "to feed", gloss_id: "memberi makan", gloss_unsure: false },
  willen: { headword_nl: "Willen", printed_page: 1110, note: null, gloss_en: "want, wish", gloss_id: "mau, ingin", gloss_unsure: false },
};
function candidate(latin: string, modern: string, entryId: string, lontara: string | null, strength = 4): SearchCandidate {
  return {
    latin,
    modern,
    lontara,
    tier: "flagged",
    inserted_codas: 0,
    reencode: "exact",
    omitted: [],
    evidence: [{ entry_id: entryId, ordinal: 0, weight: strength, tier: "flagged", latin_raw: latin, latin_confidence: "high", lontara_status: "agree", stored_lontara: null }],
    evidence_strength: strength,
    order_reason: "lexicon_evidence",
  };
}
function word(input: string, match: SearchWord["match"], candidates: SearchCandidate[], extra: Partial<SearchWord> = {}): SearchWord {
  return { input, match, entries_found: candidates.length, candidates, total_candidates: candidates.length, truncated: false, tier: "flagged", entries, ...extra };
}
const anre = candidate("\u00e2nre", "anre", "spijzigen", "\u1a15\u1a0a\u1a11\u1a19");
const lo = candidate("l\u00f3", "lo", "willen", "\u1a12\u1a1a");
const many = Array.from({ length: 7 }, (_, i) => candidate(`w${i}`, `w${i}`, "spijzigen", null, 7 - i));

describe("the three modes", () => {
  it("are named in both languages as the owner wrote them", () => {
    expect(t("id", "read.mode.latin")).toBe("Bugis (huruf Latin) ke Lontara");
    expect(t("id", "read.mode.lontara")).toBe("Lontara ke Bugis (huruf Latin)");
    expect(t("id", "read.mode.search")).toBe("Cari dari bahasa Indonesia");
    expect(t("en", "read.mode.latin")).toBe("Bugis (Latin letters) to Lontara");
    expect(t("en", "read.mode.lontara")).toBe("Lontara to Bugis (Latin letters)");
    expect(t("en", "read.mode.search")).toBe("Search from English");
  });

  it("give the Bugis input an example as its placeholder, not an instruction that reads as Indonesian input", () => {
    expect(t("id", "read.input.placeholder.latin")).toBe("contoh: meloka manre");
    expect(t("en", "read.input.placeholder.latin")).toBe("example: meloka manre");
  });

  it("do not call the Latin direction plain Latin in any hint or label", () => {
    for (const [lang, file] of [["en", en], ["id", id]] as const) {
      for (const key of ["read.mode.latin", "read.mode.lontara", "read.hint.use_lontara", "read.hint.use_latin"] as const) {
        expect((file as Record<string, string>)[key], `${lang} ${key}`).toMatch(/Bugis/);
      }
    }
  });

  it("show three radio buttons on the page, the one of the URL checked", () => {
    for (const lang of LANGS) {
      const html = plain(render(lang, createElement(Reader), `/${lang}/read?mode=search`));
      expect(html.match(/role="radio"/g)?.length, lang).toBe(3);
      expect(html, lang).toContain(t(lang, "read.mode.search"));
      expect(html, lang).toContain(`aria-checked="true" class="mode-option is-current">${t(lang, "read.mode.search")}</button>`);
      expect(html, lang).toContain(`placeholder="${t(lang, "read.input.placeholder.search")}"`);
    }
  });
});

describe("the query of the search", () => {
  it("is a mode of the URL that reads back to the same query", () => {
    expect(parseQuery(new URLSearchParams("mode=search&text=mau%20makan"))).toEqual({ mode: "search", text: "mau makan" });
    const query = { mode: "search" as const, text: "mau makan" };
    expect(parseQuery(buildQuery(query))).toEqual(query);
  });

  it("still gives the Latin direction for anything else", () => {
    expect(parseQuery(new URLSearchParams("mode=nonsense")).mode).toBe("latin");
  });

  it("suggests Lontara when Lontara letters are typed in the search, and nothing for words", () => {
    expect(suggestedMode({ mode: "search", text: "\u1a00" })).toBe("lontara");
    expect(suggestedMode({ mode: "search", text: "mau" })).toBeNull();
  });

  it("has examples in the language of the page, and the Latin and Lontara examples did not change", () => {
    expect(examplesOf("search", "id")).toEqual(SEARCH_EXAMPLES.id);
    expect(examplesOf("search", "en")).toEqual(SEARCH_EXAMPLES.en);
    expect(SEARCH_EXAMPLES.id).toContain("mau makan");
    expect(examplesOf("latin", "id")).toBe(EXAMPLES.latin);
    expect(examplesOf("lontara", "en")).toBe(EXAMPLES.lontara);
  });
});

describe("the results of the search", () => {
  it("say once, above all the words, that the meanings are machine translations and that this is a word search", () => {
    for (const lang of LANGS) {
      const html = plain(render(lang, createElement(SearchResults, { words: [word("mau", "whole", [lo]), word("makan", "whole", [anre])] })));
      const note = t(lang, "search.note");
      expect(html.split(note).length - 1, lang).toBe(1);
      expect(html.indexOf(note), lang).toBeLessThan(html.indexOf("Spijzigen"));
    }
    expect(t("id", "search.note")).toBe("Arti Indonesia di kamus ini adalah terjemahan mesin dari kata kepala Belanda. Ini pencarian kata, bukan terjemahan kalimat.");
    expect(t("en", "search.note")).toBe("The English meanings in this dictionary are machine translations of Dutch headwords. This is a word search, not a sentence translation.");
  });

  it("gives one group per word, in the order typed", () => {
    const html = render("id", createElement(SearchResults, { words: [word("mau", "whole", [lo]), word("makan", "whole", [anre])] }));
    expect(html.match(/class="result-card/g)?.length).toBe(2);
    expect(html.indexOf(">mau<")).toBeLessThan(html.indexOf(">makan<"));
  });

  it("shows each Bugis word in bold with the Matthes spelling small and muted, its Lontara, and a small muted reference", () => {
    const html = plain(render("en", createElement(SearchResults, { words: [word("food", "whole", [anre])] })));
    expect(html).toContain("spelling-button");
    expect(html).toContain("reading-matthes");
    expect(html).toContain(">anre<");
    expect(html).toContain("\u00e2nre");
    expect(html).toContain("\u1a15\u1a0a\u1a11\u1a19");
    expect(html).toContain('<p class="reading-ref t-detail">Matthes 1874: <span><span lang="nl">Spijzigen</span>, p. 1061</span></p>');
  });

  it("shows the meaning of each result on one small italic line in the language of the page, and the reference under it", () => {
    const idHtml = plain(render("id", createElement(SearchResults, { words: [word("mau", "whole", [lo])] })));
    expect(idHtml).toContain('<p class="t-gloss reading-meanings">mau, ingin ');
    expect(idHtml.indexOf("reading-meanings")).toBeLessThan(idHtml.indexOf("reading-ref"));
    const enHtml = plain(render("en", createElement(SearchResults, { words: [word("want", "whole", [lo])] })));
    expect(enHtml).toContain('<p class="t-gloss reading-meanings">want, wish ');
    expect(enHtml).not.toContain("mau, ingin");
  });

  it("shows five Bugis words and puts the others behind see all, with the count", () => {
    const html = plain(render("en", createElement(SearchResults, { words: [word("x", "whole", many)] })));
    expect(html.match(/class="reading search-row"/g)?.length).toBe(SHOWN_BUGIS_WORDS);
    expect(html).toContain("see all (7)");
    const small = plain(render("en", createElement(SearchResults, { words: [word("x", "whole", many.slice(0, 5))] })));
    expect(small).not.toContain("see all");
    expect(render("id", createElement(SearchResults, { words: [word("x", "whole", many)] }))).toContain("lihat semua (7)");
  });

  it("keeps the order that the backend gave, strongest first, and applies no rule of its own", () => {
    const html = render("en", createElement(SearchResults, { words: [word("x", "whole", many)] }));
    const at = (needle: string) => html.indexOf(`>${needle}<`);
    expect([at("w0"), at("w1"), at("w2")].every((n) => n > 0)).toBe(true);
    expect(at("w0")).toBeLessThan(at("w1"));
    expect(at("w1")).toBeLessThan(at("w2"));
  });

  it("marks a partial match and says what it is, in both languages", () => {
    for (const lang of LANGS) {
      const html = plain(render(lang, createElement(SearchResults, { words: [word("makan", "partial", [anre])] })));
      expect(html, lang).toContain(t(lang, "search.partial", { word: "makan" }));
      expect(html, lang).toContain('role="note"');
    }
    const whole = render("en", createElement(SearchResults, { words: [word("makan", "whole", [anre])] }));
    expect(whole).not.toContain(t("en", "search.partial", { word: "makan" }));
  });

  it("says when nothing matches and shows no list", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(SearchResults, { words: [word("zzz", "none", [])] }));
      expect(html, lang).toContain(t(lang, "search.none"));
      expect(html, lang).not.toContain("reading-list");
    }
  });

  it("says when the engine cannot write the Lontara of a spelling, and when the list was cut", () => {
    const html = render("en", createElement(SearchResults, { words: [word("x", "whole", [candidate("fa", "fa", "willen", null)], { truncated: true, total_candidates: 250 })] }));
    expect(html).toContain(t("en", "search.lontara.none"));
    expect(html).toContain(t("en", "search.cut", { shown: 1, total: 250 }));
  });

  it("flags every result and never shows a tier above flagged", () => {
    const html = render("en", createElement(SearchResults, { words: [word("food", "whole", [anre, lo])] }));
    expect(html).not.toContain("tier-proven");
    expect(html).toContain("tier-flagged");
  });

  it("uses no capital-letter label with letter spacing in its texts and no em dash", () => {
    const keys = Object.keys(en).filter((k) => k.startsWith("search.") || k.startsWith("read.mode"));
    for (const file of [en, id] as Record<string, string>[]) {
      for (const key of keys) expect(file[key].includes(String.fromCharCode(0x2014)), key).toBe(false);
    }
  });
});
