/**
 * Checks of the Disclaimer page and the Privacy page against their sources.
 * The source files are mounted read only into the test container (docker-compose.yml, service frontend-test).
 * A missing source fails the test on purpose, so an unchecked page never looks clean.
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { SiteFooter } from "~/components/SiteFooter";
import { LangProvider } from "~/i18n/context";
import en from "~/i18n/en.json";
import id from "~/i18n/id.json";
import { LANG_COOKIE_MAX_AGE, langCookie } from "~/i18n";
import { ATTEMPT_HOURS, FEEDBACK_FIELDS } from "~/lib/limits";
import { SECTIONS } from "~/routes/disclaimer";

const SOURCES = process.env.SOURCES_DIR ?? "/sources";

/** The documents that the Disclaimer page may draw statements and numbers from (design section 7.6). */
const DISCLAIMER_SOURCES = [
  "docs/engine-known-limits.md",
  "docs/engine-measurements.md",
  "docs/modern-spelling.md",
  "docs/affix-rules.md",
  "resources/README.md",
  "resources/manuscript/vol1/page-001.json",
  ".kiro/steering/product.md",
  "README.md",
  "docs/disclaimer-sources.md",
];

function source(path: string): string {
  const full = join(SOURCES, path);
  if (!existsSync(full)) {
    throw new Error(`source file ${path} is not mounted at ${full}`);
  }
  return readFileSync(full, "utf8");
}

/** Numbers in a text, with thousands and decimal separators removed, so "8,598" (en) and "8.598" (id) are equal. */
function numbers(text: string): string[] {
  return [...text.matchAll(/\d+(?:[.,]\d+)*/g)].map((m) => m[0].replace(/[.,]/g, ""));
}

const disclaimerKeys = (file: Record<string, string>) => Object.keys(file).filter((k) => k.startsWith("disclaimer.") || k.startsWith("home.claim"));

describe("Disclaimer page", () => {
  it("states only numbers that appear in its sources", () => {
    const known = new Set(DISCLAIMER_SOURCES.flatMap((path) => numbers(source(path))));
    const unknown: string[] = [];
    for (const key of disclaimerKeys(en)) {
      for (const n of numbers((en as Record<string, string>)[key])) {
        if (!known.has(n)) unknown.push(`${key}: ${n}`);
      }
    }
    expect(unknown).toEqual([]);
  });

  it("states the same numbers in both languages", () => {
    for (const key of disclaimerKeys(en)) {
      const a = numbers((en as Record<string, string>)[key]);
      const b = numbers((id as Record<string, string>)[key] ?? "");
      expect(b, key).toEqual(a);
    }
  });

  it("does not name the models that were tested on the page", () => {
    for (const file of [en, id]) {
      for (const key of disclaimerKeys(file)) {
        expect((file as Record<string, string>)[key], key).not.toMatch(/gemini|opus|gpt|hydrogen|claude/i);
      }
    }
  });

  it("does not say that a reader of Lontara reviewed anything", () => {
    // Every sentence that speaks of a review or a check must say that it did not happen.
    for (const key of disclaimerKeys(en)) {
      for (const sentence of (en as Record<string, string>)[key].split(/(?<=\.)\s+/)) {
        const review = /\b(reviewed|checked|confirmed|validated|audited)\b/i.test(sentence);
        const byPerson = /\b(reader|person|human)\b/i.test(sentence);
        if (review && byPerson) {
          expect(sentence, key).toMatch(/\b(not|no|never)\b/i);
        }
      }
    }
  });

  it("has its sections in the order of the spec and uses every disclaimer key", () => {
    expect(SECTIONS.map((s) => s.title)).toEqual([
      "disclaimer.app.title",
      "disclaimer.data.title",
      "disclaimer.unvalidated.title",
      "disclaimer.claims.title",
      "disclaimer.markers.title",
    ]);
    const used = new Set<string>([
      ...SECTIONS.flatMap((s) => [s.title, ...s.items]),
      // Keys rendered from the Page file data in the same page.
      "disclaimer.data.image",
      "disclaimer.data.text",
      "disclaimer.data.citation_label",
      "disclaimer.data.produced",
      "disclaimer.data.page_unavailable",
      // Keys rendered from the index of the volume in the same page.
      "disclaimer.data.citation_pages",
      "disclaimer.pages.checked",
      "disclaimer.pages.unchecked",
      "disclaimer.pages.no_text",
    ]);
    expect(disclaimerKeys(en).filter((k) => !used.has(k) && !k.startsWith("home."))).toEqual([]);
  });
});

describe("Privacy page", () => {
  it("lists exactly the columns that the feedback table stores", () => {
    const sql = source("codes/backend/migrations/0003_feedback.sql");
    const table = /CREATE TABLE IF NOT EXISTS feedback \(([\s\S]*?)\n\);/.exec(sql)?.[1];
    expect(table, "feedback table in the migration").toBeDefined();
    const columns = (table ?? "")
      .split("\n")
      .map((line) => /^\s*([a-z_]+)\s/.exec(line)?.[1])
      .filter((name): name is string => !!name && name !== "id");
    expect([...columns].sort()).toEqual([...FEEDBACK_FIELDS].sort());
  });

  it("states the attempt window that the backend uses", () => {
    const rust = source("codes/backend/src/feedback.rs");
    expect(rust).toContain(`interval '${ATTEMPT_HOURS} hours'`);
  });

  it("states the lifetime of the language cookie", () => {
    expect(langCookie("en")).toContain(`Max-Age=${LANG_COOKIE_MAX_AGE}`);
    expect(LANG_COOKIE_MAX_AGE / 86400).toBe(365);
  });
});

describe("SiteFooter", () => {
  it("links the Disclaimer, Privacy and Feedback pages in the language of the URL", () => {
    for (const lang of ["en", "id"] as const) {
      const html = renderToStaticMarkup(
        createElement(MemoryRouter, null, createElement(LangProvider, { value: lang }, createElement(SiteFooter, { lang }))),
      );
      expect(html).toContain(`href="/${lang}/disclaimer"`);
      expect(html).toContain(`href="/${lang}/privacy"`);
      expect(html).toContain(`href="/${lang}/feedback"`);
      expect(html).toMatch(/<button[^>]*aria-haspopup="dialog"[^>]*>Status<\/button>/);
    }
  });
});
