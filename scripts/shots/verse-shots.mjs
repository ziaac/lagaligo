// Screenshots and checks of the verses of the edition in the menu of the manuscript page (learning-path, task 1).
// Whole line 1 (title) and whole line 3 (verses on two lines), both languages, 1100 and 390 px. TAG goes in the file names.
// Page 1 has an English file: on /en the English (flagged) is shown, with the Indonesian under each verse.
import { chromium } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "verses";
const lines = [
  { name: "line1", sel: ["l01w01", "l01w02", "l01w03", "l01w04", "l01w05"], title: true },
  { name: "word", sel: ["l03w02"], word: true },
  { name: "line3", sel: ["l03w01", "l03w02", "l03w03", "l03w04", "l03w05", "l03w06", "l03w07", "l03w08", "l03w09"], title: false },
];
const label = { en: "English machine translation (from the Indonesian of the 2017 edition)", id: "Terjemahan Indonesia (edisi 2017)" };
let problems = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const browser = await chromium.launch();
for (const width of [1100, 390]) {
  for (const lang of ["en", "id"]) {
    for (const l of lines) {
      const page = await browser.newPage({ viewport: { width, height: 900 } });
      await page.goto(`${BASE}/${lang}/manuscript?sel=${l.sel.join(",")}`, { waitUntil: "networkidle" });
      await page.waitForSelector(".reading-menu");
      await page.waitForSelector(l.word ? ".verse-line" : ".verse-box", { timeout: 15000 });
      if (l.word) {
        const line = await page.evaluate(() => ({ text: document.querySelector(".verse-line").innerText, count: document.querySelectorAll(".verse-line").length, boxes: document.querySelectorAll(".verse-box").length, size: getComputedStyle(document.querySelector(".verse-line")).fontSize, overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth }));
        const tagw = `${lang} ${width}px word`;
        check(line.text.startsWith(lang === "en" ? "Line 3, English machine translation" : "Baris 3:") && line.count === 1 && line.boxes === 0, `${tagw}: one small line "${line.text.slice(0, 40)}..." and no verse box`);
        check(parseFloat(line.size) < 15 && !line.overflow, `${tagw}: small (${line.size}) and no sideways scroll`);
        await page.locator(".reading-menu").screenshot({ path: `/out/${TAG}-menu-word-${lang}-${width}.png` });
        await page.close();
        continue;
      }
      const info = await page.evaluate(() => ({
        text: document.querySelector(".verse-box").innerText,
        verses: document.querySelectorAll(".verse-box .verse").length,
        notes: document.querySelectorAll(".verse-box .verse-note").length,
        italic: getComputedStyle(document.querySelector(document.documentElement.lang === "en" ? ".verse-en" : ".verse-id")).fontStyle,
        flagged: document.querySelectorAll(".verse-box h3 [data-tier='flagged']").length,
        indonesian: document.querySelectorAll(".verse-box .verse-id").length,
        overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
        upper: [...document.querySelectorAll(".verse-box *")].filter((e) => getComputedStyle(e).textTransform === "uppercase" || getComputedStyle(e).letterSpacing !== "normal").length,
      }));
      const tag = `${lang} ${width}px ${l.name}`;
      check(info.text.includes(label[lang]), `${tag}: the label of the translation`);
      check(info.italic === "italic", `${tag}: the translation is italic`);
      check(lang === "en" ? info.flagged === 1 : info.flagged === 0, `${tag}: the English is flagged on /en only (${info.flagged})`);
      check(info.indonesian === info.verses, `${tag}: every verse keeps its Indonesian (${info.indonesian} of ${info.verses})`);
      check(!info.overflow, `${tag}: no sideways scroll`);
      check(info.upper === 0, `${tag}: no uppercase or letter spacing`);
      if (l.title) check(info.text.includes("INILAH PERMULAAN KITAB GALIGO") && (lang !== "en" || info.text.includes("THIS IS THE BEGINNING OF THE BOOK OF GALIGO")) && info.verses === 1, `${tag}: the title (Indonesian, and the English on /en)`);
      else check(info.verses >= 3 && info.notes >= 1, `${tag}: ${info.verses} verses, ${info.notes} notes of a verse on two lines`);
      check(await page.evaluate(() => { const m = document.querySelector(".reading-menu").getBoundingClientRect(); const v = document.querySelector(".verse-box").getBoundingClientRect(); return v.top < m.top + 600; }), `${tag}: the verses are near the top of the menu`);
      await page.locator(".reading-menu").screenshot({ path: `/out/${TAG}-menu-${l.name}-${lang}-${width}.png` });
      await page.close();
    }
  }
}
await browser.close();
console.log("verse problems:", problems);
if (problems > 0) process.exit(9);
