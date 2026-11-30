import { describe, expect, it } from "vitest";
import { LANGS, t } from "~/i18n";
import en from "~/i18n/en.json";
import id from "~/i18n/id.json";
import { API_ERROR_CODES, normalizeErrorCode, type Reason } from "./api";
import { pickGloss } from "./gloss";
import {
  LATIN_CONFIDENCES,
  LONTARA_STATUSES,
  REASON_CODES,
  latinConfidenceKey,
  lontaraStatusKey,
  omittedKey,
  reasonMessage,
  reasonText,
  tierKey,
  tierTipKey,
} from "./reasons";
import { buildQuery, hasLontara, parseQuery, percent, suggestedMode } from "./translate";

describe("pickGloss", () => {
  const both = { gloss_en: "eel", gloss_id: "belut", gloss_unsure: false };

  it("uses the selected language", () => {
    expect(pickGloss(both, "en")).toEqual({ text: "eel", language: "en", fallback: false, unsure: false });
    expect(pickGloss(both, "id")).toEqual({ text: "belut", language: "id", fallback: false, unsure: false });
  });

  it("falls back to the other language and says so", () => {
    const onlyId = { gloss_en: null, gloss_id: "belut", gloss_unsure: false };
    expect(pickGloss(onlyId, "en")).toEqual({ text: "belut", language: "id", fallback: true, unsure: false });
    const onlyEn = { gloss_en: "eel", gloss_id: null, gloss_unsure: false };
    expect(pickGloss(onlyEn, "id")).toEqual({ text: "eel", language: "en", fallback: true, unsure: false });
  });

  it("treats an empty or blank gloss as missing", () => {
    expect(pickGloss({ gloss_en: "  ", gloss_id: "belut", gloss_unsure: false }, "en").fallback).toBe(true);
    expect(pickGloss({ gloss_en: "", gloss_id: "", gloss_unsure: false }, "en").text).toBeNull();
  });

  it("never invents a gloss when there is none", () => {
    const none = pickGloss({ gloss_en: null, gloss_id: null, gloss_unsure: false }, "id");
    expect(none).toEqual({ text: null, language: null, fallback: false, unsure: false });
  });

  it("carries the uncertain mark in every case", () => {
    expect(pickGloss({ ...both, gloss_unsure: true }, "en").unsure).toBe(true);
    expect(pickGloss({ gloss_en: null, gloss_id: "belut", gloss_unsure: true }, "en").unsure).toBe(true);
    expect(pickGloss({ gloss_en: null, gloss_id: null, gloss_unsure: true }, "en").unsure).toBe(true);
  });
});

describe("the query in the URL", () => {
  it("reads the direction and the text, with Latin to Lontara as the default", () => {
    expect(parseQuery(new URLSearchParams(""))).toEqual({ mode: "latin", text: "" });
    expect(parseQuery(new URLSearchParams("mode=lontara&text=%E1%A8%80"))).toEqual({ mode: "lontara", text: "\u1a00" });
    expect(parseQuery(new URLSearchParams("mode=nonsense"))).toEqual({ mode: "latin", text: "" });
  });

  it("builds a link that reads back to the same query", () => {
    const query = { mode: "lontara" as const, text: "\u1a12\u1a19 \u1a0b\u1a1a" };
    expect(parseQuery(buildQuery(query))).toEqual(query);
    expect(parseQuery(buildQuery({ mode: "latin", text: "l\u00ea\u00f1ro\u00f1g" })).text).toBe("l\u00ea\u00f1ro\u00f1g");
  });

  it("leaves the text out when it is blank", () => {
    expect(buildQuery({ mode: "latin", text: "   " }).has("text")).toBe(false);
  });

  it("recognizes Lontara letters and suggests the direction that fits", () => {
    expect(hasLontara("\u1a00")).toBe(true);
    expect(hasLontara("ka")).toBe(false);
    expect(suggestedMode({ mode: "latin", text: "\u1a00" })).toBe("lontara");
    expect(suggestedMode({ mode: "lontara", text: "ka" })).toBe("latin");
    expect(suggestedMode({ mode: "latin", text: "ka" })).toBeNull();
    expect(suggestedMode({ mode: "lontara", text: "" })).toBeNull();
  });

  it("formats a share with one decimal", () => {
    expect(percent(0.8054)).toBe("80.5");
    expect(percent(0.2)).toBe("20.0");
  });
});

describe("messages for the answers of the backend", () => {
  it("has a message in both languages for every reason code", () => {
    const sample: Record<string, Reason> = {
      empty_input: { code: "empty_input" },
      too_long: { code: "too_long", max: 64, found: 70 },
      non_letter: { code: "non_letter", symbol: "-" },
      non_lontara: { code: "non_lontara", symbol: "a" },
      malformed_syllable: { code: "malformed_syllable", symbol: "x" },
      no_vowel: { code: "no_vowel" },
      unmapped_symbol: { code: "unmapped_symbol", piece: "run", symbol: "f" },
      unmapped_final: { code: "unmapped_final", piece: "final", symbol: "k" },
      missing_letter_data: { code: "missing_letter_data", key: "ka_a" },
      no_segmentation: { code: "no_segmentation", syllables: 30, max: 24 },
      too_many_readings: { code: "too_many_readings", count: 200000, max: 100000 },
      no_reading_for_letter: { code: "no_reading_for_letter", letter: "NRA", position: "initial" },
    };
    expect(Object.keys(sample).sort()).toEqual([...REASON_CODES].sort());
    for (const lang of LANGS) {
      for (const reason of Object.values(sample)) {
        const text = reasonText(lang, reason);
        expect(text.length, `${lang} ${reason.code}`).toBeGreaterThan(0);
        expect(text, `${lang} ${reason.code}`).not.toMatch(/\{\w+\}/); // no placeholder is left open
      }
    }
  });

  it("names the piece of an unmapped symbol and the kind of piece", () => {
    expect(reasonText("en", { code: "unmapped_symbol", piece: "vowel", symbol: "u" })).toContain("vowel u");
    expect(reasonText("id", { code: "unmapped_symbol", piece: "vowel", symbol: "u" })).toContain("Vokal u");
    expect(reasonMessage({ code: "unmapped_symbol", piece: "mark", symbol: "k" }).key).toBe("reason.unmapped_symbol.mark");
  });

  it("translates the position word of a letter that has no rule there", () => {
    const reason: Reason = { code: "no_reading_for_letter", letter: "NRA", position: "initial" };
    expect(reasonText("en", reason)).toContain("start");
    expect(reasonText("id", reason)).toContain("awal");
    expect(reasonText("en", { ...reason, position: "medial" })).toContain("inside");
  });

  it("gives an unknown code a message that names the code", () => {
    expect(reasonText("en", { code: "from_a_newer_backend" })).toContain("from_a_newer_backend");
    expect(reasonText("id", { code: "from_a_newer_backend" })).toContain("from_a_newer_backend");
  });

  it("has a message in both languages for every API error code", () => {
    for (const code of API_ERROR_CODES) {
      expect(Object.keys(en), code).toContain(`error.api.${code}`);
      expect(Object.keys(id), code).toContain(`error.api.${code}`);
    }
    expect(normalizeErrorCode("too_many_words")).toBe("too_many_words");
    expect(normalizeErrorCode("something_else")).toBe("unknown");
    expect(normalizeErrorCode(undefined)).toBe("unknown");
  });

  it("has a name and an explanation for every level, and a message for every kind of omitted consonant", () => {
    for (const tier of ["proven", "flagged", "out_of_scope"] as const) {
      for (const lang of LANGS) {
        expect(t(lang, tierKey(tier)).length).toBeGreaterThan(0);
        expect(t(lang, tierTipKey(tier)).length).toBeGreaterThan(0);
      }
    }
    for (const kind of ["final", "geminate", "nasal", "other"] as const) {
      for (const lang of LANGS) expect(t(lang, omittedKey(kind), { text: "ng" })).toContain("ng");
    }
  });

  it("has a message for every status of the lexicon", () => {
    for (const status of LONTARA_STATUSES) expect(lontaraStatusKey(status), status).not.toBeNull();
    for (const confidence of LATIN_CONFIDENCES) expect(latinConfidenceKey(confidence), confidence).not.toBeNull();
    expect(lontaraStatusKey("made_up")).toBeNull();
  });

  it("states the honesty notes in both languages", () => {
    for (const lang of LANGS) {
      const text = [t(lang, "disclaimer.data.lexicon"), t(lang, "disclaimer.claims.gloss"), t(lang, "gloss.tip"), t(lang, "disclaimer.claims.final")].join(" ");
      expect(text.length).toBeGreaterThan(200);
    }
    expect(t("en", "gloss.tip")).toContain("machine translation of the Dutch headword");
    expect(t("id", "gloss.tip")).toContain("Terjemahan mesin dari lema Belanda");
    expect(t("en", "disclaimer.claims.final")).toContain("glottal");
    expect(t("id", "disclaimer.claims.final")).toContain("hentian glotal");
  });
});
