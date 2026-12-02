/** Tests of the pages of volume 1 on the manuscript page: the number in the address, the way through, the status line, the reasons. */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { PageNav } from "~/components/PageNav";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import en from "~/i18n/en.json";
import id from "~/i18n/id.json";
import routes from "~/routes";
import { readIndex } from "./manuscript";
import { createElement as h } from "react";
import Disclaimer from "~/routes/disclaimer";
import type { VolumeEntry } from "./manuscript";
import { neighbours, noTextReason, pageHref, pageNumber, pageRuns, typedPage, volumeFacts } from "./volume";

const SOURCES = process.env.SOURCES_DIR ?? "/sources";
const INDEX = join(SOURCES, "resources/manuscript/vol1/index.json");
const render = (lang: Lang, node: ReturnType<typeof createElement>) =>
  renderToStaticMarkup(createElement(MemoryRouter, null, createElement(LangProvider, { value: lang }, node)));

describe("the number in the address", () => {
  it("is page 1 when there is none, and a page of the volume otherwise", () => {
    expect(pageNumber(undefined, 184)).toBe(1);
    expect(pageNumber("", 184)).toBe(1);
    expect(pageNumber("1", 184)).toBe(1);
    expect(pageNumber("47", 184)).toBe(47);
    expect(pageNumber("184", 184)).toBe(184);
  });

  it("is not a page when it is outside the volume or not a plain number", () => {
    for (const bad of ["0", "185", "-1", "01", "1.5", "abc", "1e2", " 2", "99999"]) expect(pageNumber(bad, 184), bad).toBeNull();
    expect(pageNumber(undefined, 0)).toBeNull();
  });

  it("is written in the address of every page, in the language of the page", () => {
    expect(pageHref("en", 2)).toBe("/en/manuscript/2");
    expect(pageHref("id", 184)).toBe("/id/manuscript/184");
  });

  it("is a route of its own, and /manuscript stays page 1", () => {
    const text = JSON.stringify(routes);
    expect(text).toContain('"path":"manuscript/:n"');
    expect(text).toContain('"path":"manuscript"');
  });
});

describe("the way through the pages", () => {
  it("has no page before the first and none after the last", () => {
    expect(neighbours(1, 184)).toEqual({ previous: null, next: 2 });
    expect(neighbours(100, 184)).toEqual({ previous: 99, next: 101 });
    expect(neighbours(184, 184)).toEqual({ previous: 183, next: null });
  });

  it("takes a typed number only when it is a page of the volume", () => {
    expect(typedPage(" 47 ", 184)).toBe(47);
    expect(typedPage("", 184)).toBeNull();
    expect(typedPage("185", 184)).toBeNull();
    expect(typedPage("x", 184)).toBeNull();
  });

  it("shows the page before and after as links, and the ends as steps that cannot be taken, in both languages", () => {
    for (const lang of LANGS) {
      const middle = render(lang, createElement(PageNav, { n: 100, total: 184, onGo: () => undefined }));
      expect(middle, lang).toContain(`href="/${lang}/manuscript/99"`);
      expect(middle, lang).toContain(`href="/${lang}/manuscript/101"`);
      expect(middle, lang).toContain(t(lang, "viewer.nav.of_total", { total: 184 }));
      expect(middle, lang).toContain('value="100"');
      const first = render(lang, createElement(PageNav, { n: 1, total: 184, onGo: () => undefined }));
      expect(first, lang).not.toContain(`href="/${lang}/manuscript/0"`);
      expect(first, lang).toContain('aria-disabled="true"');
      const last = render(lang, createElement(PageNav, { n: 184, total: 184, onGo: () => undefined }));
      expect(last, lang).not.toContain(`href="/${lang}/manuscript/185"`);
    }
  });

  it("explains the arrow keys in the (i), not under the navigation, and uses no native select", () => {
    const html = render("en", createElement(PageNav, { n: 2, total: 184, onGo: () => undefined }));
    expect(html).toContain(t("en", "viewer.nav.tip"));
    expect(html).toContain('class="info-tip-button"');
    expect(html).not.toContain("<select");
  });
});

describe("what the Disclaimer says about the pages", () => {
  const source = { citation: "", url: "https://oxis.org/", licence: "CC BY-NC 4.0 as stated by oxis.org" };
  const stem = "La Galigo menurut naskah NBG 188, jilid 1, ed. 2. Jakarta, 2017";
  const entry = (n: number, status: VolumeEntry["status"], checked: boolean, pp?: string): VolumeEntry => ({
    n,
    page_id: `p${n}`,
    status,
    checked,
    ...(pp ? { text_source: { ...source, citation: `${stem}, pp. ${pp}` } } : {}),
  });

  it("writes page numbers as short runs", () => {
    expect(pageRuns([1, 2, 3, 5, 7, 8])).toBe("1-3, 5, 7-8");
    expect(pageRuns([47, 155, 180, 184])).toBe("47, 155, 180, 184");
    expect(pageRuns([])).toBe("");
  });

  it("names the checked pages, the pages made by script, the pages without text, and the range of the edition over the volume", () => {
    const facts = volumeFacts([entry(1, "ok", true, "62-65"), entry(2, "ok", true, "65-69"), entry(3, "ok", false, "69-72"), entry(4, "no_text", false)]);
    expect(facts.checked).toEqual([1, 2]);
    expect(facts.unchecked).toEqual([3]);
    expect(facts.noText).toEqual([4]);
    expect(facts.citation).toEqual({ stem, from: 62, to: 72, url: source.url, licence: source.licence });
  });

  it("has no citation when no page cites the edition", () => {
    expect(volumeFacts([entry(1, "no_text", false)]).citation).toBeNull();
  });

  it.skipIf(!existsSync(INDEX))("gives the real numbers of volume 1: 10 checked, 170 made by script, 4 without text", () => {
    const index = JSON.parse(readFileSync(INDEX, "utf8")) as { pages: VolumeEntry[] };
    const facts = volumeFacts(index.pages);
    expect([facts.checked.length, facts.unchecked.length, facts.noText.length]).toEqual([10, 170, 4]);
    expect(facts.noText).toEqual([47, 155, 180, 184]);
  });

  it("is shown on the Disclaimer page and not on the manuscript page", () => {
    const manuscript = readFileSync(new URL("../routes/manuscript.tsx", import.meta.url), "utf8");
    expect(manuscript).not.toMatch(/viewer\.status\.|text_source\.citation/);
    const html = render("id", h(Disclaimer));
    expect(html).toContain(t("id", "nav.disclaimer"));
  });

  it("says checked or made by script, as the owner wrote it, in both languages", () => {
    expect(t("id", "viewer.status.checked")).toBe("Diperiksa: posisi baris dan huruf awal/akhir dibandingkan dengan pindaian. Bukan pembacaan oleh pembaca Lontara.");
    expect(t("en", "viewer.status.checked")).toBe("Checked: line positions and first and last letters compared with the scan. Not a reading by a Lontara reader.");
    expect(t("id", "viewer.status.unchecked")).toBe("Dibuat otomatis, belum diperiksa. Baris dan teks bisa meleset.");
    expect(t("en", "viewer.status.unchecked")).toBe("Made by script, not checked. Lines and text can be off.");
    expect(t("id", "viewer.notext.title")).toBe("Teks halaman ini belum tersedia.");
  });

  it("never says that a Lontara reader reviewed a page", () => {
    for (const file of [en, id] as Record<string, string>[]) {
      for (const [key, value] of Object.entries(file).filter(([k]) => k.startsWith("viewer.status") || k.startsWith("viewer.notext"))) {
        expect(value, key).not.toMatch(/reviewed by a Lontara reader|ditinjau pembaca Lontara/);
      }
    }
  });
});

describe("the reason of a page without text", () => {
  it("is written in the language of the page for the reasons that the index has", () => {
    expect(noTextReason("id", "verse counts differ: Bugis 48, translation 47")).toBe(t("id", "viewer.notext.verse_counts", { bugis: 48, translation: 47 }));
    expect(noTextReason("en", "marker [185] not found")).toBe(t("en", "viewer.notext.marker", { page: 185 }));
  });

  it("is never shown in English on an Indonesian page and never made up", () => {
    expect(noTextReason("id", "something else")).toBe(t("id", "viewer.notext.other"));
    expect(noTextReason("id", undefined)).toBe(t("id", "viewer.notext.other"));
  });

  it.skipIf(!existsSync(INDEX))("covers every reason of the real index", () => {
    const index = JSON.parse(readFileSync(INDEX, "utf8")) as { pages: { n: number; status: string; reason?: string }[] };
    const without = index.pages.filter((p) => p.status === "no_text");
    expect(without.map((p) => p.n)).toEqual([47, 155, 180, 184]);
    for (const page of without) {
      for (const lang of LANGS) expect(noTextReason(lang, page.reason), `${page.n} ${lang}`).not.toBe(t(lang, "viewer.notext.other"));
    }
  });
});

describe("the index answer", () => {
  const ok = (n: number) => ({
    n,
    page_id: `p${n}`,
    status: "ok",
    checked: n < 3,
    line_count: 1,
    word_count: 1,
    mark_count: 0,
    source: { manuscript: "m", holder: "h", folio: "f", url: "u", rights: "r", retrieved_on: "d" },
    transcription: { status: "edition_aligned", produced_by: "s", produced_on: "d", reviewed_by: null, reviewed_on: null },
  });
  it("gives every page in order, and the first page with text for the pages that describe one page", () => {
    const read = readIndex({ pages: [{ n: 1, page_id: "p1", status: "no_text", checked: false, reason: "x" }, ok(2), ok(3)] });
    expect(read?.pages.map((p) => p.n)).toEqual([1, 2, 3]);
    expect(read?.page.page_id).toBe("p2");
  });
  it("is not an index when a page is malformed or none has text", () => {
    expect(readIndex({ pages: [{ n: 1 }] })).toBeNull();
    expect(readIndex({ pages: [] })).toBeNull();
    expect(readIndex({ pages: [{ n: 1, page_id: "p1", status: "no_text", checked: false }] })).toBeNull();
  });
});
