/** Tests of the ui-polish spec: tier icons once per card, fewer (i), no data note in the UI, the logo, the home page. */
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { DecodedResults, DecodeResultView, READINGS_TIP_KEYS } from "~/components/DecodeResultView";
import { EncodeResultView } from "~/components/EncodeResultView";
import { StatusDialog } from "~/components/StatusDialog";
import { LANGS, t, type Lang } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import Home, { LOGO_PATH } from "~/routes/home";
import type { DecodeWord, EncodeWord, Tier } from "./api";
import { inheritedTier } from "./reasons";

const SOURCES = process.env.SOURCES_DIR ?? "/sources";
const TIERS: Tier[] = ["proven", "flagged", "out_of_scope"];

const render = (lang: Lang, node: ReturnType<typeof createElement>) =>
  renderToStaticMarkup(createElement(MemoryRouter, null, createElement(LangProvider, { value: lang }, node)));

/** A decoded word as the API gives it, with the note of letters.csv on its first syllable. */
function decodeFixture(over: Partial<{ candidateTier: Tier; evidenceTier: Tier }> = {}): DecodeWord {
  return {
    input: "\u1a12\u1a19\u1a0b\u1a1a",
    tier: "flagged",
    letter_tier: "flagged",
    reason: null,
    syllables: [
      { index: 0, text: "\u1a12\u1a19", letter: "LA", sign: "e", key: "la_e", roman_draft: "le (to confirm)", roman: "le", roman_unconfirmed: true, tier: "flagged" },
      { index: 1, text: "\u1a0b\u1a1a", letter: "RA", sign: "o", key: "ra_o", roman_draft: "ro", roman: "ro", roman_unconfirmed: false, tier: "flagged" },
    ],
    candidates: [
      {
        latin: "l\u00ean\u0303ro\u00f1g",
        tier: over.candidateTier ?? "flagged",
        inserted_codas: 1,
        reencode: "exact",
        omitted: [{ kind: "final", text: "ng", before_syllable: null }],
        evidence: [
          {
            entry_id: "e1",
            ordinal: 1,
            weight: 4,
            tier: over.evidenceTier ?? "flagged",
            latin_raw: "l\u00ean\u0303ro\u00f1g",
            latin_confidence: "high",
            lontara_status: "agree",
            stored_lontara: "\u1a12\u1a19\u1a0b\u1a1a",
          },
        ],
        evidence_strength: 4,
        order_reason: "lexicon_evidence",
      },
      { latin: "l\u00eanr\u00f4", tier: "flagged", inserted_codas: 0, reencode: "exact", omitted: [], evidence: [], evidence_strength: 0, order_reason: "fixed_rule" },
    ],
    total_candidates: 2,
    truncated: false,
    order_is_fixed_rule_only: false,
    entries: { e1: { headword_nl: "Aal", printed_page: 914, note: null, gloss_en: "eel", gloss_id: "belut", gloss_unsure: true } },
    skipped_evidence: [],
    evidence: { status: "ok", readings_found: 1, truncated: false, limit: 200 },
    verification_failures: 0,
  } as unknown as DecodeWord;
}

const count = (html: string, pattern: RegExp) => html.match(pattern)?.length ?? 0;

describe("tier once per card", () => {
  it("hides an item tier only when it equals the card tier and has no note", () => {
    for (const card of TIERS) {
      for (const item of TIERS) {
        expect(inheritedTier(card, item), `${card}/${item}`).toBe(item === card ? undefined : item);
        expect(inheritedTier(card, item, true), `${card}/${item} with note`).toBe(item);
      }
    }
  });

  it("keeps the icon of every item whose tier differs, in both languages", () => {
    for (const lang of LANGS) {
      const same = render(lang, createElement(DecodeResultView, { word: decodeFixture(), index: 0 }));
      // Card head 1, the syllable with the unconfirmed note 1, and the one reading that has evidence 1.
      expect(count(same, /class="tier-icon-button/g), lang).toBe(3);
      const different = render(lang, createElement(DecodeResultView, { word: decodeFixture({ candidateTier: "proven", evidenceTier: "flagged" }), index: 0 }));
      // The proven reading shows its own tier, as received. The evidence has no icon: it is in the tooltip of the reading.
      expect(count(different, /class="tier-icon-button/g), lang).toBe(3);
      expect(different).toContain('data-tier="proven"');
    }
  });

  it("names the tier and its explanation in the accessible name of the icon", () => {
    const html = render("id", createElement(DecodeResultView, { word: decodeFixture(), index: 0 }));
    expect(html).toContain(`aria-label="${t("id", "tier.flagged")}: ${t("id", "tier.flagged.tip")}"`);
  });

  it("shows the word tier once for an encoded word whose syllables share it", () => {
    const word = {
      input: "ka",
      tier: "flagged",
      lontara: "\u1a00",
      reason: null,
      omitted: [],
      alternatives: [],
      syllables: [{ index: 0, run: "k", nucleus: "a", letter: "KA", sign: "a", lontara: "\u1a00", run_rule: "", vowel_rule: "", run_variable: false, vowel_variable: false, letter_tier: "flagged" }],
    } as unknown as EncodeWord;
    expect(count(render("en", createElement(EncodeResultView, { word, index: 0 })), /class="tier-icon-button/g)).toBe(1);
  });
});

describe("no note of the data in the UI", () => {
  it("shows the romanization without (to confirm), and says in the selected language that it is not confirmed", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(DecodeResultView, { word: decodeFixture(), index: 0 }));
      expect(html, lang).not.toContain("(to confirm)");
      expect(html, lang).not.toContain("to confirm");
      expect(html, lang).toContain("</span> le<");
      expect(html, lang).toContain(t(lang, "decode.roman.unconfirmed", { sign: "e" }));
    }
  });

  it("renders no bracket from data in the letter strip", () => {
    const html = render("en", createElement(DecodeResultView, { word: decodeFixture(), index: 0 }));
    const strip = /<p class="letters-line[^"]*"[^>]*>([\s\S]*?)<\/p>/.exec(html)?.[1] ?? "";
    const visible = strip.replace(/<[^>]+>/g, " ").replace(/aria-label="[^"]*"/g, "");
    expect(visible.replace(t("en", "decode.roman.unconfirmed", { sign: "e" }), "")).not.toMatch(/\(/);
  });
});

describe("fewer (i)", () => {
  it("has one (i) for all the cards of a decoded text, and none inside a word card", () => {
    const words = [decodeFixture(), decodeFixture()];
    const html = render("en", createElement(DecodedResults, { words }));
    expect(count(html, /class="info-tip-button"/g)).toBe(1);
    const cards = html.split('<article').slice(1);
    expect(cards).toHaveLength(2);
    for (const card of cards) expect(card).not.toContain("info-tip-button");
  });

  it("keeps every explanation that was removed from a small heading", () => {
    const removed = ["decode.strength.tip", "encode.omitted.tip", "gloss.tip", "gloss.unsure.tip", "evidence.tip", "evidence.audit"];
    for (const key of removed) expect(READINGS_TIP_KEYS, key).toContain(key);
    const html = render("en", createElement(DecodedResults, { words: [decodeFixture()] }));
    for (const key of READINGS_TIP_KEYS) expect(html.replace(/&#x27;/g, "'"), key).toContain(t("en", key));
  });
});

describe("home page", () => {
  it("shows the logo, the sentence with its source and two buttons, in both languages", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(Home));
      expect(html).toContain(`src="${LOGO_PATH}"`);
      expect(html).toContain(`alt="${t(lang, "home.logo.alt")}"`);
      expect(html).toContain(t(lang, "home.claim_source"));
    expect(html).toContain('href="https://www.unesco.org/en/memory-world/la-galigo"');
      expect(html).toContain(`href="/${lang}/read"`);
      expect(html).toContain(`href="/${lang}/manuscript"`);
      expect(html).toContain(`>${t(lang, "home.reader")}<`);
      // the order of the three ways in: letters and sounds first, then words and sentences, then the manuscript
      const order = ["letters", "read", "manuscript"].map((page) => html.indexOf(`href="/${lang}/${page}"`));
      expect(order.every((n) => n > 0) && order[0] < order[1] && order[1] < order[2]).toBe(true);
      expect(html).toContain(`>${t(lang, "home.learn")}<`);
      expect(html).not.toContain("facts");
    }
    expect(t("en", "home.reader")).toBe("Words and sentences");
    expect(t("id", "home.reader")).toBe("Kata dan kalimat");
    expect(t("en", "home.learn")).toBe("Learn from the manuscript");
    expect(t("id", "home.learn")).toBe("Belajar dari Naskah");
  });

  it("centres the logo: its box is centred in the page, checked in a real browser by scripts/shots/ui-check.ps1", () => {
    const css = readFileSync("app/app.css", "utf8");
    expect(css).toMatch(/\.home-logo \{[^}]*justify-content: center/);
  });

  it("serves the logo of assets/logo unchanged", () => {
    const original = join(SOURCES, "assets/logo/la-galigo-logo.svg");
    if (!existsSync(original)) throw new Error(`assets/logo is not mounted at ${original}`);
    const hash = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");
    expect(hash(`public${LOGO_PATH}`)).toBe(hash(original));
  });

  it("follows the wording of the source, not more", () => {
    expect(t("en", "home.claim")).toMatch(/possibly the most voluminous/);
    expect(t("en", "home.claim")).not.toMatch(/longest/i);
    expect(t("id", "home.claim")).toMatch(/mungkin karya sastra paling besar/);
    expect(t("id", "home.claim")).not.toMatch(/terpanjang/i);
  });
});

describe("status dialog", () => {
  it("is a dialog with a title and a close button, in both languages", () => {
    for (const lang of LANGS) {
      const html = render(lang, createElement(StatusDialog, { onClose: () => {} }));
      expect(html).toContain('role="dialog"');
      expect(html).toContain('aria-modal="true"');
      expect(html).toContain(t(lang, "status.title"));
      expect(html).toContain(`>${t(lang, "viewer.menu.close")}<`);
    }
  });
});

describe("the footer", () => {
  it("is centred, on every width", async () => {
    const { readFileSync } = await import("node:fs");
    const css = readFileSync(new URL("../app.css", import.meta.url), "utf8");
    expect(css).toMatch(/\.footer-links \{[^}]*justify-content: center;[^}]*text-align: center;/);
    expect(css).not.toMatch(/\.footer-links \{[^}]*justify-content: (flex-start|start|space-between)/);
  });
});