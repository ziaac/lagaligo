// Opens the menu of every word of the demo page in a real browser and checks what it shows:
// the derived Lontara, the Latin of the edition (as stored), and the Engine readings; for a split word the readings
// of the whole word. Escape must close the menu and give the focus back to the word.
// Also takes screenshots of the image view at 100 and 200 percent. Run inside the Playwright image (check-menus.ps1).
import fs from "node:fs";
import { chromium } from "playwright";

const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const OUT = "/out";
const en = JSON.parse(fs.readFileSync("/i18n/en.json", "utf8"));
const file = JSON.parse(fs.readFileSync("/page/page-001.json", "utf8"));
const stored = new Map(file.lines.flatMap((line) => line.words.map((w) => [w.id, w])));

const browser = await chromium.launch();

// Screenshots at 100 and 200 percent.
{
  const page = await browser.newPage({ viewport: { width: 1100, height: 1000 } });
  await page.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
  await page.waitForSelector(".ms-canvas:not(.is-loading)", { timeout: 30000 });
  await page.screenshot({ path: `${OUT}/viewer-zoom-100.png` });
  await page.getByRole("button", { name: en["viewer.zoom.in"] }).click();
  await page.getByRole("button", { name: en["viewer.zoom.in"] }).click();
  await page.waitForTimeout(300);
  console.log("zoom level:", await page.locator(".zoom-level").innerText());
  await page.locator(".ms-frame").evaluate((frame) => frame.scrollTo({ left: frame.scrollWidth * 0.55, top: frame.scrollHeight * 0.18 }));
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${OUT}/viewer-zoom-200.png` });
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  console.log("page scrolls sideways at 200 percent:", overflow);
  await page.close();
}

// Every word in the list view.
const page = await browser.newPage({ viewport: { width: 1100, height: 1000 } });
await page.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
await page.getByRole("radio", { name: en["viewer.view.list"] }).click();
await page.waitForSelector(".ms-list");
const ids = await page.locator(".word-list").evaluateAll((buttons) => buttons.map((b) => b.dataset.word));
const labelLontara = en[`viewer.menu.lontara.${file.transcription.status}`];
const problems = [];
const tally = { words: 0, outOfScope: 0, split: 0, withCandidates: 0 };
for (const id of ids) {
  const word = stored.get(id);
  const button = page.locator(`#list-${id}`);
  await button.click();
  const menu = page.locator(".reading-menu");
  await menu.waitFor();
  // Wait until the Engine answer is shown (no skeleton left).
  await page.waitForFunction(() => !document.querySelector(".reading-menu .skeleton-bar"), null, { timeout: 15000 });
  // The label text without the icons beside it (the tier icon of the Lontara, the (i) of the readings).
  const labels = await menu.locator("dt").evaluateAll((els) => els.map((e) => (e.firstChild?.textContent ?? "").trim()));
  const text = await menu.innerText();
  tally.words += 1;
  if (word.kind !== "mark") {
    if (!labels.includes(labelLontara)) problems.push(`${id}: no Lontara label`);
    if (word.lontara && !text.includes(word.lontara)) problems.push(`${id}: Lontara not shown`);
    if (!labels.includes(en["viewer.menu.edition"])) problems.push(`${id}: no edition label`);
    const latin = await menu.locator(".ed-latin .latin-chip").first().innerText().catch(() => "");
    if (latin !== word.edition_latin) problems.push(`${id}: edition Latin "${latin}" is not the stored "${word.edition_latin}"`);
    if (!labels.includes(en["viewer.menu.engine"])) problems.push(`${id}: no engine label`);
    const candidates = await menu.locator(".reading").count();
    const oos = await menu.locator(".notice-oos").count();
    if (candidates > 0) tally.withCandidates += 1;
    if (oos > 0) tally.outOfScope += 1;
    if (candidates === 0 && oos === 0) problems.push(`${id}: neither readings nor an out-of-scope reason`);
    if (word.split) {
      tally.split += 1;
      const note = await menu.locator(".split-note").count();
      if (note !== 1) problems.push(`${id}: split word without the whole-word note`);
      const indicator = en[word.split === "start" ? "viewer.split.start" : "viewer.split.end"];
      if (!text.includes(indicator)) problems.push(`${id}: split indicator missing`);
    }
    // No comparison of the edition Latin with the readings is shown.
    if (/\b(match|matches|agrees)\b/i.test(text)) problems.push(`${id}: the menu compares the edition with the readings`);
  }
  await page.keyboard.press("Escape");
  await menu.waitFor({ state: "detached" });
  const focused = await page.evaluate(() => document.activeElement?.id);
  if (focused !== `list-${id}`) problems.push(`${id}: focus went to ${focused} after Escape`);
}
await browser.close();
console.log("words checked:", tally.words, "| with readings:", tally.withCandidates, "| out of scope:", tally.outOfScope, "| split parts:", tally.split);
console.log("problems:", problems.length);
for (const p of problems.slice(0, 40)) console.log("  ", p);
if (problems.length > 0) process.exit(6);
