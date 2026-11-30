// Screenshots for the before and after comparison of the ui-polish spec. TAG (before or after) goes into the file
// names. Pages: home, translator decode (the first Lontara example) and encode, both languages, 1100 and 390 px.
// Run inside the Playwright image (polish-shots.ps1). Nothing is stored.
import { chromium } from "playwright";

const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "after";
const DECODE = encodeURIComponent("\u1a12\u1a19\u1a0b\u1a1a");
const ENCODE = encodeURIComponent("l\u00ea\u00f1ro\u00f1g");
// The example of the owner for the second revision: LA+E, NA+AE, RA+O.
const USER = encodeURIComponent("\u1a12\u1a19\u1a0a\u1a1b\u1a11\u1a1a");
const textRes = await fetch(`${BASE}/api/manuscript/pages/nbg188-part1-p001/text`);
if (!textRes.ok) throw new Error(`page text: ${textRes.status}`);
const line1 = (await textRes.json()).page.lines[0].words.map((w) => w.lontara).join(" ");
// The example of the owner for revision 2: the opening line, five words.
const LINE = encodeURIComponent(line1);
const pages = [
  { name: "decode-line", path: `/translate?mode=lontara&text=${LINE}`, wait: ".result-card" },
  { name: "home", path: "", wait: "main" },
  { name: "decode", path: `/translate?mode=lontara&text=${DECODE}`, wait: ".reading-list" },
  { name: "decode-user", path: `/translate?mode=lontara&text=${USER}`, wait: ".result-card" },
  { name: "encode", path: `/translate?mode=latin&text=${ENCODE}`, wait: ".result-card" },
];
const browser = await chromium.launch();
for (const width of [1100, 390]) {
  for (const lang of ["en", "id"]) {
    for (const p of pages) {
      const page = await browser.newPage({ viewport: { width, height: 900 } });
      await page.goto(`${BASE}/${lang}${p.path}`, { waitUntil: "networkidle" });
      await page.waitForSelector(p.wait, { timeout: 20000 });
      await page.waitForTimeout(300);
      const file = `/out/${TAG}-${p.name}-${lang}-${width}.png`;
      await page.screenshot({ path: file, fullPage: true });
      const info = await page.evaluate(() => ({
        overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
        infoTips: document.querySelectorAll(".result-card .info-tip-button").length,
        readings: document.querySelectorAll(".result-card .candidate, .result-card .reading").length,
        cards: document.querySelectorAll(".result-card, .candidate, .evidence-card").length,
        uppercase: [...document.querySelectorAll("body *")].filter((e) => getComputedStyle(e).textTransform === "uppercase").length,
        letterSpaced: [...document.querySelectorAll("body *")].filter((e) => getComputedStyle(e).letterSpacing !== "normal").length,
        tierNames: document.querySelectorAll(".result-card .tier-name").length,
        tierMarks: document.querySelectorAll(".result-card [data-tier]").length,
        toConfirm: document.body.innerText.includes("(to confirm)"),
      }));
      console.log(file, JSON.stringify(info));
      await page.close();
    }
  }
}
await browser.close();
