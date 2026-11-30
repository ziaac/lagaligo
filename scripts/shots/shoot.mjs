// Takes screenshots of the translator for a visual check. Run inside the Playwright image (see scripts/shots/shoot.ps1).
// BASE is the address of the app as seen from the container.
import fs from "node:fs";
import { chromium } from "playwright";

const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const OUT = process.env.OUT ?? "/out";
const LONTARA_AAL = "\u1a12\u1a19\u1a0b\u1a1a";

const en = JSON.parse(fs.readFileSync("/i18n/en.json", "utf8"));
const id = JSON.parse(fs.readFileSync("/i18n/id.json", "utf8"));
const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** Messages of the other language that appear on a page. A message that is identical in both languages is skipped. */
function foreignMessages(pageLang, text) {
  const own = pageLang === "en" ? en : id;
  const other = pageLang === "en" ? id : en;
  const hits = [];
  for (const [key, template] of Object.entries(other)) {
    if (template.length < 12 || own[key] === template) continue;
    const pattern = new RegExp(escape(template).replace(/\\\{\w+\\\}/g, ".+?"));
    if (pattern.test(text)) hits.push(key);
  }
  return hits;
}

let mixed = 0;
const browser = await chromium.launch();
const shots = [
  { name: "en-decode", url: `/en/translate?mode=lontara&text=${encodeURIComponent(LONTARA_AAL)}`, wait: ".candidate-list" },
  { name: "id-decode", url: `/id/translate?mode=lontara&text=${encodeURIComponent(LONTARA_AAL)}`, wait: ".candidate-list" },
  { name: "en-encode", url: `/en/translate?mode=latin&text=${encodeURIComponent("l\u00ea\u00f1ro\u00f1g g\u00e2m\u0303p\u00e5 fa")}`, wait: ".result-card" },
  { name: "id-fixed", url: `/id/translate?mode=lontara&text=${encodeURIComponent("\u1a00\u1a17\u1a08\u1a17 \u1a0b\u1a1a")}`, wait: ".result-card" },
  { name: "en-home", url: "/en", wait: ".facts" },
  { name: "en-disclaimer", url: "/en/disclaimer", wait: ".doc-citation" },
  { name: "id-disclaimer", url: "/id/disclaimer", wait: ".doc-citation" },
  { name: "en-privacy", url: "/en/privacy", wait: ".doc-section" },
  { name: "id-privacy", url: "/id/privacy", wait: ".doc-section" },
];
let footerProblems = 0;

for (const { name, url, wait } of shots) {
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  await page.goto(BASE + url, { waitUntil: "networkidle" });
  await page.waitForSelector(wait, { timeout: 15000 });
  await page.screenshot({ path: `${OUT}/${name}.png`, fullPage: true });
  const trueLang = name.startsWith("id-") ? "id" : "en";
  // SELF_TEST_WRONG_LANG=1 labels every page with the wrong language. The detector must then find messages.
  const pageLang = process.env.SELF_TEST_WRONG_LANG ? (trueLang === "en" ? "id" : "en") : trueLang;
  const hits = foreignMessages(pageLang, await page.evaluate(() => document.body.innerText));
  if (hits.length) mixed += hits.length;
  console.log("shot", name, "| messages of the other language on the page:", hits.length ? hits.join(", ") : "none");
  // The footer is on every page and keeps the language of the URL.
  const footer = await page.locator(".site-footer a").evaluateAll((links) => links.map((a) => a.getAttribute("href")));
  const expected = [`/${trueLang}/disclaimer`, `/${trueLang}/privacy`];
  if (JSON.stringify(footer) !== JSON.stringify(expected)) {
    footerProblems += 1;
    console.log("footer of", name, "is", JSON.stringify(footer), "expected", JSON.stringify(expected));
  }
  await page.close();
}

// the tooltip: hover the first (i) on the translator page
{
  const page = await browser.newPage({ viewport: { width: 1100, height: 700 } });
  await page.goto(`${BASE}/en/translate?mode=lontara&text=${encodeURIComponent(LONTARA_AAL)}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".candidate-list");
  await page.locator(".tier .info-tip-button").first().hover();
  await page.screenshot({ path: `${OUT}/en-tooltip.png` });
  console.log("shot en-tooltip");
  // does the tooltip stay inside the page?
  const box = await page.locator(".tier .info-tip-body").first().boundingBox();
  console.log("tooltip box", JSON.stringify(box));
  await page.close();
}

// narrow screens: no page may scroll sideways at 390 px
let overflows = 0;
for (const { name, url, wait } of [
  { name: "en-narrow", url: `/en/translate?mode=lontara&text=${encodeURIComponent(LONTARA_AAL)}`, wait: ".candidate-list" },
  { name: "en-disclaimer-narrow", url: "/en/disclaimer", wait: ".doc-citation" },
  { name: "id-disclaimer-narrow", url: "/id/disclaimer", wait: ".doc-citation" },
  { name: "en-privacy-narrow", url: "/en/privacy", wait: ".doc-section" },
  { name: "id-privacy-narrow", url: "/id/privacy", wait: ".doc-section" },
]) {
  const page = await browser.newPage({ viewport: { width: 390, height: 800 } });
  await page.goto(BASE + url, { waitUntil: "networkidle" });
  await page.waitForSelector(wait, { timeout: 15000 });
  await page.screenshot({ path: `${OUT}/${name}.png`, fullPage: true });
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  if (overflow) overflows += 1;
  console.log("narrow", name, "overflows horizontally:", overflow);
  await page.close();
}
await browser.close();
console.log("mixed-language messages found:", mixed);
console.log("pages with a wrong footer:", footerProblems, "| narrow pages that overflow:", overflows);
if (mixed > 0) process.exit(2);
if (footerProblems > 0 || overflows > 0) process.exit(3);
