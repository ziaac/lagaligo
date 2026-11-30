/**
 * WCAG 2.2 contrast of the text colors of the site, read from the color tokens in app.css, so a token change is
 * checked. Lines (borders, the hairline) are not text and are not checked.
 */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const css = readFileSync("app/app.css", "utf8");
const root = /:root\s*\{([\s\S]*?)\}/.exec(css)?.[1] ?? "";
const tokens = Object.fromEntries([...root.matchAll(/--([a-z0-9-]+):\s*(#[0-9a-fA-F]{6})/g)].map((m) => [m[1], m[2]]));

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: string, b: string): number {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

/** Text tokens and the backgrounds they are used on. 4.5 is the AA level for normal text. */
const TEXT = ["ink", "muted", "accent", "ok", "warn", "bad"];
const BACKGROUNDS = ["bg", "panel", "panel-2"];

describe("text contrast", () => {
  it("reads every token it checks from app.css", () => {
    for (const name of [...TEXT, ...BACKGROUNDS]) expect(tokens[name], name).toMatch(/^#[0-9a-fA-F]{6}$/);
  });

  it("meets WCAG AA (4.5:1) for every text color on every background", () => {
    const rows = TEXT.flatMap((text) => BACKGROUNDS.map((bg) => ({ pair: `${text} on ${bg}`, ratio: contrast(tokens[text], tokens[bg]) })));
    rows.sort((a, b) => a.ratio - b.ratio);
    console.log("lowest pairs:", rows.slice(0, 4).map((r) => `${r.pair} ${r.ratio.toFixed(2)}`).join(", "));
    expect(rows.filter((r) => r.ratio < 4.5).map((r) => `${r.pair} ${r.ratio.toFixed(2)}`)).toEqual([]);
  });

  it("meets AA for the dark text on the accent button", () => {
    expect(contrast("#1b1208", tokens.accent)).toBeGreaterThanOrEqual(4.5);
  });

  it("keeps the hairline close to the backgrounds (a line, not text)", () => {
    if (!tokens.hairline) return;
    for (const bg of BACKGROUNDS) expect(contrast(tokens.hairline, tokens[bg]), bg).toBeLessThan(1.6);
  });
});
