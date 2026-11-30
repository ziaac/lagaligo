// Takes screenshots of the translator for a visual check. Run inside the Playwright image (see scripts/shots/shoot.ps1).
// BASE is the address of the app as seen from the container.
import fs from "node:fs";
import { chromium } from "playwright";

const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const OUT = process.env.OUT ?? "/out";
const LONTARA_AAL = "\u1a12\u1a19\u1a0b\u1a1a";
// A real split word of the demo page (line 5, word 8).
const FEEDBACK_CONTEXT = "kind=line_reading&page=nbg188-part1-p001&line=l05&word=l05w08";

const en = JSON.parse(fs.readFileSync("/i18n/en.json", "utf8"));
const id = JSON.parse(fs.readFileSync("/i18n/id.json", "utf8"));
const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** Messages of the other language that appear on a page. A message that is identical in both languages is skipped. */
function foreignMessages(pageLang, text) {
  const own = pageLang === "en" ? en : id;
  const other = pageLang === "en" ? id : en;
  const hits = [];
  for (const [key, template] of Object.entries(other)) {
    // A template with little fixed text (such as "{count} of {max}") matches ordinary words and names ("Memory of the
    // World" is the same in both languages), so only templates with at least 8 fixed characters are compared.
    const fixed = template.replace(/\{\w+\}/g, "").trim().length;
    if (template.length < 12 || fixed < 8 || own[key] === template) continue;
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
  { name: "en-home", url: "/en", wait: ".home-actions" },
  { name: "id-home", url: "/id", wait: ".home-actions" },
  { name: "en-disclaimer", url: "/en/disclaimer", wait: ".doc-citation" },
  { name: "id-disclaimer", url: "/id/disclaimer", wait: ".doc-citation" },
  { name: "en-privacy", url: "/en/privacy", wait: ".doc-section" },
  { name: "id-privacy", url: "/id/privacy", wait: ".doc-section" },
  { name: "en-feedback", url: "/en/feedback", wait: ".feedback-form" },
  { name: "id-feedback-context", url: `/id/feedback?${FEEDBACK_CONTEXT}`, wait: ".context-chip" },
  { name: "en-feedback-missing", url: "/en/feedback?page=nbg188-part1-p001&line=l99", wait: ".notice-warn" },
  { name: "en-viewer", url: "/en/manuscript", wait: ".ms-canvas:not(.is-loading)" },
  { name: "id-viewer-menu-split", url: "/id/manuscript?sel=l05w08", wait: ".reading-menu .word-result" },
  { name: "en-viewer-menu-line", url: "/en/manuscript?sel=l01w01,l01w02,l01w03,l01w04,l01w05", wait: ".reading-menu .word-result" },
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
  const expected = [`/${trueLang}/disclaimer`, `/${trueLang}/privacy`, `/${trueLang}/feedback`];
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
  await page.locator(".tier-icon-button").first().hover();
  await page.screenshot({ path: `${OUT}/en-tooltip.png` });
  console.log("shot en-tooltip");
  // does the tooltip stay inside the page?
  const box = await page.locator(".tier-icon-body").first().boundingBox();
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
  { name: "en-feedback-narrow", url: `/en/feedback?${FEEDBACK_CONTEXT}`, wait: ".context-chip" },
  { name: "id-feedback-narrow", url: `/id/feedback?${FEEDBACK_CONTEXT}`, wait: ".context-chip" },
  { name: "en-viewer-narrow", url: "/en/manuscript", wait: ".ms-list" },
  { name: "id-viewer-narrow", url: "/id/manuscript", wait: ".ms-list" },
  { name: "en-viewer-menu-narrow", url: "/en/manuscript?sel=l05w08", wait: ".reading-menu .word-result" },
  { name: "id-viewer-menu-narrow", url: "/id/manuscript?sel=l05w08", wait: ".reading-menu .word-result" },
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
// The feedback form, sent for real. Only when SUBMIT_FEEDBACK=1, so a run against production never writes by accident.
let submitProblems = 0;
if (process.env.SUBMIT_FEEDBACK === "1") {
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  await page.goto(`${BASE}/en/feedback?${FEEDBACK_CONTEXT}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".context-chip");
  const selected = await page.locator(".kind-switch [aria-checked=true]").innerText();
  console.log("feedback kind preselected:", selected);
  if (selected !== en["feedback.kind.line_reading"]) submitProblems += 1;
  // The honeypot cannot be reached with the keyboard: Tab never lands on it.
  const focused = [];
  for (let i = 0; i < 20; i++) {
    await page.keyboard.press("Tab");
    focused.push(await page.evaluate(() => document.activeElement?.getAttribute("name") ?? document.activeElement?.id ?? ""));
  }
  if (focused.includes("website")) submitProblems += 1;
  console.log("honeypot reached by Tab:", focused.includes("website"));
  await page.locator("textarea").fill("Too short");
  await page.locator(".feedback-form button[type=submit]").click();
  const shortError = await page.locator("[role=alert]").innerText();
  console.log("short text answer:", shortError.replace(/\s+/g, " "));
  if (!shortError.includes(en["feedback.error.message_too_short"].replace("{min}", "10"))) submitProblems += 1;
  await page.locator("textarea").fill("Browser check of the feedback form. The boundary of line 5 looks shifted by one syllable.");
  await page.locator(".feedback-form button[type=submit]").click();
  await page.waitForSelector("[role=status]", { timeout: 15000 });
  const done = await page.locator("[role=status]").innerText();
  console.log("after sending:", done);
  if (done.trim() !== en["feedback.done.title"]) submitProblems += 1;
  await page.screenshot({ path: `${OUT}/en-feedback-sent.png`, fullPage: true });
  await page.close();
}

await browser.close();
console.log("mixed-language messages found:", mixed);
console.log("feedback submit problems:", submitProblems);
if (submitProblems > 0) process.exit(4);
console.log("pages with a wrong footer:", footerProblems, "| narrow pages that overflow:", overflows);
if (mixed > 0) process.exit(2);
if (footerProblems > 0 || overflows > 0) process.exit(3);
