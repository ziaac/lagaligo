/** Tests of the Words and sentences page: the new name, the redirect of the old address, the visible note, the box of a line. */
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { LineMatchView } from "~/components/LineMatchBox";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import en from "~/i18n/en.json";
import id from "~/i18n/id.json";
import routes, { LANG_PAGES, RETIRED_PAGES } from "~/routes";
import Reader from "~/routes/read";
import { loader as redirectLoader } from "~/routes/translate-redirect";
import type { LineMatch } from "./lineMatch";
import type { VersesFile } from "./verses";

const render = (lang: Lang, node: ReturnType<typeof createElement>, url = `/${lang}/read`) =>
  renderToStaticMarkup(createElement(MemoryRouter, { initialEntries: [url] }, createElement(LangProvider, { value: lang }, node)));

describe("the name of the page", () => {
  it("is Words and sentences in both languages, in every place that names it", () => {
    for (const key of ["nav.reader", "read.title", "home.reader", "viewer.menu.reader", "viewer.result.full"] as const) {
      expect(t("en", key), key).toMatch(/Words and sentences/);
      expect(t("id", key), key).toMatch(/Kata dan kalimat/);
    }
  });
  it("is never called a translator in the UI", () => {
    for (const [lang, file] of [["en", en], ["id", id]] as const) {
      for (const [key, value] of Object.entries(file as Record<string, string>)) {
        expect(value, `${lang} ${key}`).not.toMatch(/\btranslator\b|penerjemah/i);
      }
    }
  });
  it("has no key left under the old prefix", () => {
    for (const file of [en, id]) {
      expect(Object.keys(file).filter((k) => k.startsWith("translate.") || k === "nav.translator" || k === "home.translate")).toEqual([]);
    }
  });
});

describe("the old address", () => {
  const answer = (lang: string, search: string): Response => {
    const result = (() => {
      try {
        return redirectLoader({ params: { lang }, request: new Request(`http://localhost/${lang}/translate${search}`) } as never) as unknown as Response;
      } catch (thrown) {
        return thrown as Response;
      }
    })();
    return result;
  };
  it("redirects for good to the new address and keeps the query, in both languages", () => {
    for (const lang of LANGS) {
      const response = answer(lang, "?mode=lontara&text=%E1%A8%95");
      expect(response.status).toBe(301);
      expect(response.headers.get("Location")).toBe(`/${lang}/read?mode=lontara&text=%E1%A8%95`);
    }
    expect(answer("en", "").headers.get("Location")).toBe("/en/read");
  });
  it("does not redirect an unknown language", () => {
    expect(() => redirectLoader({ params: { lang: "xx" }, request: new Request("http://localhost/xx/translate") } as never)).toThrow();
  });
  it("is a retired page of the route table, and the new page is a page", () => {
    expect(RETIRED_PAGES).toEqual({ translate: "read" });
    expect(LANG_PAGES).toContain("read");
    expect(LANG_PAGES).not.toContain("translate");
    const files = JSON.stringify(routes);
    expect(files).toContain("routes/translate-redirect.tsx");
    expect(files).toContain("routes/read.tsx");
  });
});

describe("what the reader says about itself", () => {
  it("states in a visible note, in both languages, that it shows how to read and does not translate sentences", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(Reader), `/${lang}/read`).replace(/&#x27;/g, "'");
      expect(html, lang).toContain(`role="note"`);
      expect(html, lang).toContain(t(lang, "read.note"));
      expect(html, lang).toContain(t(lang, "read.note.tip"));
    }
    expect(t("en", "read.note")).toMatch(/does not translate sentences/);
    expect(t("id", "read.note")).toMatch(/tidak menerjemahkan kalimat/);
  });
  it("puts the long explanation in the (i) and not as a second text under the title", () => {
    const html = render("en", createElement(Reader), "/en/read");
    expect(html.match(/class="info-tip-button"/g)?.length).toBe(2);
  });
});

describe("the box of a matching line", () => {
  const match: LineMatch = { lineId: "l03", number: 3, page: "1", edition: "ri Senrijawa", wordIds: ["l03w01", "l03w02"] };
  const verses: VersesFile = {
    page_id: "p",
    title: { line: 1, bugis: "T", id: "J" },
    verses: [
      { n: 2, bugis: "napappaq baja ri Senrijawa,", id: "keesokan paginya di Senrijawa,", lines: [2, 3] },
      { n: 3, bugis: "pajaneng ompoq", id: "jelas bersinar Sang Surya", lines: [3] },
    ],
    text_source: { citation: "c", url: "https://oxis.org/", licence: "CC BY-NC 4.0 as stated by oxis.org" },
  };
  it("shows the verses of the line with their translation, the note of a verse on two lines, and the link", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(LineMatchView, { match, verses }));
      expect(html, lang).toContain(t(lang, "match.title", { page: "1", line: 3 }));
      expect(html, lang).toContain(t(lang, "verse.label"));
      expect(html, lang).toContain('lang="id">keesokan paginya di Senrijawa,</p>');
      expect(html, lang).toContain('lang="id">jelas bersinar Sang Surya</p>');
      expect(html, lang).toContain(t(lang, "verse.continues_from", { n: 2 }));
      expect(html, lang).toContain(`href="/${lang}/manuscript?sel=l03w01,l03w02"`);
    }
  });
  it("shows the box without the verses when they are not available, with no message in its place", () => {
    const html = render("en", createElement(LineMatchView, { match, verses: null }));
    expect(html).toContain(t("en", "match.title", { page: "1", line: 3 }));
    expect(html).not.toContain(t("en", "verse.label"));
  });
  it("does not say that the typed words are translated word by word", () => {
    expect(t("en", "verse.tip")).toMatch(/not of single words/);
    expect(t("id", "verse.tip")).toMatch(/bukan untuk kata per kata/);
  });
});
