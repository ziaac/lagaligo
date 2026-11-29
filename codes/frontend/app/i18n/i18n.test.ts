import { describe, expect, it } from "vitest";
import en from "./en.json";
import id from "./id.json";
import { langCookie, resolveLanguage, switchPath, t } from "./index";

const EM_DASH = String.fromCharCode(0x2014);
const placeholders = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

describe("translation files", () => {
  const enKeys = Object.keys(en).sort();
  const idKeys = Object.keys(id).sort();

  it("have exactly the same keys in both languages", () => {
    const missingInId = enKeys.filter((k) => !idKeys.includes(k));
    const missingInEn = idKeys.filter((k) => !enKeys.includes(k));
    expect({ missingInId, missingInEn }).toEqual({ missingInId: [], missingInEn: [] });
  });

  it("have no empty values", () => {
    for (const [lang, file] of [["en", en], ["id", id]] as const) {
      for (const [key, value] of Object.entries(file)) {
        expect(value.trim().length, `${lang}:${key}`).toBeGreaterThan(0);
      }
    }
  });

  it("use the same placeholders in both languages", () => {
    for (const key of enKeys) {
      const a = (en as Record<string, string>)[key];
      const b = (id as Record<string, string>)[key];
      if (b === undefined) continue; // reported by the key test
      expect(placeholders(a), key).toEqual(placeholders(b));
    }
  });

  it("contain no em dash", () => {
    for (const file of [en, id]) {
      for (const [key, value] of Object.entries(file)) {
        expect(value.includes(EM_DASH), key).toBe(false);
      }
    }
  });
});

describe("t", () => {
  it("returns the text of the requested language", () => {
    expect(t("en", "nav.home")).toBe("Home");
    expect(t("id", "nav.home")).toBe("Beranda");
  });
});

describe("resolveLanguage", () => {
  it("defaults to English without a cookie", () => {
    expect(resolveLanguage(null)).toBe("en");
    expect(resolveLanguage("")).toBe("en");
  });
  it("uses the remembered language", () => {
    expect(resolveLanguage("a=1; lang=id; b=2")).toBe("id");
  });
  it("ignores an unknown value", () => {
    expect(resolveLanguage("lang=fr")).toBe("en");
  });
  it("builds a cookie that round-trips", () => {
    expect(resolveLanguage(langCookie("id"))).toBe("id");
  });
});

describe("switchPath", () => {
  it("swaps the language prefix and keeps the query", () => {
    expect(switchPath("/en/translate", "?text=abc", "id")).toBe("/id/translate?text=abc");
  });
  it("works on the language home", () => {
    expect(switchPath("/id", "", "en")).toBe("/en");
  });
  it("adds a prefix when the path has none", () => {
    expect(switchPath("/", "", "id")).toBe("/id/");
  });
});