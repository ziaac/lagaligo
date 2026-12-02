// Checks and screenshots of the pages of volume 1 on the manuscript page, in both languages at 1100 and 390 px: pages 1, 2, 3, 47,
// 100 and 184, the way through the pages (buttons, the number field, the arrow keys), a page
// without text, the scan loaded only for the page that is open, and the verses when a line or a word is chosen.
import { chromium } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "volume";
let problems = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const STATUS = {
  en: { checked: "Checked: line positions and first and last letters compared with the scan. Not a reading by a Lontara reader.", unchecked: "Made by script, not checked. Lines and text can be off.", notext: "The text of this page is not available yet." },
  id: { checked: "Diperiksa: posisi baris dan huruf awal/akhir dibandingkan dengan pindaian. Bukan pembacaan oleh pembaca Lontara.", unchecked: "Dibuat otomatis, belum diperiksa. Baris dan teks bisa meleset.", notext: "Teks halaman ini belum tersedia." },
};
const browser = await chromium.launch();
for (const width of [1100, 390]) {
  for (const lang of ["en", "id"]) {
    const tag = `${lang} ${width}px`;
    const context = await browser.newContext({ viewport: { width, height: 900 } });
    const page = await context.newPage();
    const scans = [];
    page.on("request", (r) => { if (/\/api\/manuscript\/pages\/[^/]+\/image/.test(r.url())) scans.push(r.url().split("/pages/")[1].split("/")[0]); });
    const state = () => page.evaluate(() => ({
      title: document.querySelector("h1")?.textContent,
      status: document.querySelector(".page-status")?.textContent ?? "",
      citation: document.querySelector(".page-citation")?.textContent ?? "",
      input: document.querySelector(".page-nav-input")?.value,
      words: document.querySelectorAll(".word-button").length,
      notext: document.querySelector(".notext-page")?.innerText ?? "",
      img: document.querySelector(".notext-image, .ms-image")?.getAttribute("src") ?? "",
      imgHeight: Math.round(document.querySelector(".notext-image")?.getBoundingClientRect().height ?? 0),
      overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
      spaced: [...document.querySelectorAll("body *")].filter((e) => getComputedStyle(e).textTransform === "uppercase" || getComputedStyle(e).letterSpacing !== "normal").length,
      crumbs: [...document.querySelectorAll(".breadcrumbs li")].map((li) => li.textContent),
      alert: document.querySelector('[role="alert"]')?.textContent ?? "",
    }));
    const open = async (path, wait) => {
      await page.goto(`${BASE}/${lang}${path}`, { waitUntil: "networkidle" });
      await page.waitForSelector(wait, { timeout: 30000 });
      await sleep(300);
      return state();
    };
    // /manuscript is page 1
    let s = await open("/manuscript", ".word-button");
    check(s.input === "1" && s.status === "" && s.citation === "", `${tag}: /manuscript opens page 1, without the status and citation lines (they are on the Disclaimer)`);
    check(!s.overflow && s.spaced === 0, `${tag}: no sideways scroll, no uppercase or letter spacing`);
    for (const [n, expect] of [[1, "checked"], [2, "checked"], [3, "checked"], [100, "unchecked"]]) {
      scans.length = 0;
      s = await open(`/manuscript/${n}`, ".word-button");
      check(s.title.includes(String(n)) && s.input === String(n), `${tag}: page ${n} opens ("${s.title}")`);
      void expect;
      check(s.words > 50, `${tag}: page ${n} has ${s.words} words`);
      if (n > 1) check(s.crumbs.length === 3 && s.crumbs[2].includes(String(n)), `${tag}: page ${n} has a breadcrumb to it (${s.crumbs.join(" / ")})`);
      const own = `nbg188-part1-p${String(n).padStart(3, "0")}`;
      // On a phone the page is a list of words, and no scan is loaded at all.
      check(width < 600 ? scans.length === 0 : scans.length >= 1 && scans.every((id) => id === own), `${tag}: only the scan of page ${n} is loaded, none in the list view (${[...new Set(scans)].join(", ") || "none"})`);
      if (n === 1 || n === 100) await page.screenshot({ path: `/out/${TAG}-page${n}-${lang}-${width}.png`, fullPage: false });
    }
    // pages without text
    for (const n of [47, 184]) {
      scans.length = 0;
      s = await open(`/manuscript/${n}`, ".notext-page");
      await page.waitForFunction(() => { const i = document.querySelector(".notext-image"); return i && i.complete && i.naturalWidth > 0; }, null, { timeout: 30000 });
      check(s.notext.includes(STATUS[lang].notext), `${tag}: page ${n} says that its text is not available`);
      const reason = n === 47 ? (lang === "en" ? /48 Bugis verses and 47/ : /48 bait Bugis dan 47/) : (lang === "en" ? /marker for page 185/ : /penanda halaman 185/);
      check(reason.test(s.notext), `${tag}: page ${n} gives its reason in the language of the page`);
      check(s.words === 0 && s.img.includes(`p${String(n).padStart(3, "0")}/image`) && s.imgHeight > 300, `${tag}: page ${n} shows its scan alone, ${s.imgHeight} px high`);
      check(scans.length === 1, `${tag}: page ${n} loads one scan (${scans.length})`);
      await page.screenshot({ path: `/out/${TAG}-page${n}-${lang}-${width}.png`, fullPage: false });
    }
    // the Disclaimer names the checked pages, the pages made by script, the pages without text, and the edition over the volume
    await page.goto(`${BASE}/${lang}/disclaimer`, { waitUntil: "networkidle" });
    await page.waitForSelector("cite", { timeout: 20000 });
    const d = await page.evaluate(() => ({ text: document.querySelector("main").innerText, cite: document.querySelector("cite")?.textContent ?? "" }));
    check(d.text.includes(STATUS[lang].checked) && d.text.includes(STATUS[lang].unchecked), `${tag}: the Disclaimer has both status sentences`);
    check(d.text.includes(lang === "en" ? "volume 1, 184 scans, from Leiden University Libraries" : "jilid 1, 184 pindaian, dari Leiden University Libraries"), `${tag}: the Disclaimer describes the scans of the whole volume`);
    check(/1-10 \(10 /.test(d.text) && /47, 155, 180, 184 \(4 /.test(d.text), `${tag}: the Disclaimer names the checked pages and the pages without text`);
    check(/pp\. 62-\d{3}$/.test(d.cite) && /CC BY-NC 4\.0/.test(d.text) && /oxis\.org/.test(d.text), `${tag}: the Disclaimer cites the edition over the volume ("${d.cite.slice(-14)}") with the licence of oxis.org`);
    await page.screenshot({ path: `/out/${TAG}-disclaimer-${lang}-${width}.png`, fullPage: true });
    // a page that does not exist
    s = await open("/manuscript/185", '[role="alert"]');
    check(/185/.test(s.alert) && /184/.test(s.alert), `${tag}: page 185 does not exist and the volume is named ("${s.alert}")`);
    // the way through: next, previous, the number field, a wrong number, the arrow keys
    await open("/manuscript/2", ".word-button");
    await page.locator(".page-nav a[rel=next]").click();
    await page.waitForURL(/manuscript\/3$/);
    check(true, `${tag}: the next page button opens page 3`);
    await page.locator(".page-nav a[rel=prev]").click();
    await page.waitForURL(/manuscript\/2$/);
    check(true, `${tag}: the previous page button opens page 2`);
    await page.locator(".page-nav-input").fill("100");
    await page.locator(".page-nav-input").press("Enter");
    await page.waitForURL(/manuscript\/100$/);
    check(true, `${tag}: typing 100 opens page 100`);
    await page.locator(".page-nav-input").fill("999");
    await page.locator(".page-nav-input").press("Enter");
    await sleep(300);
    const wrong = await page.evaluate(() => document.querySelector(".page-nav-wrong")?.textContent ?? "");
    check(/184/.test(wrong) && page.url().endsWith("/manuscript/100"), `${tag}: a number outside the volume is refused with a line ("${wrong}")`);
    await page.locator("h1").click();
    await page.keyboard.press("ArrowRight");
    await page.waitForURL(/manuscript\/101$/, { timeout: 10000 }).catch(() => undefined);
    check(page.url().endsWith("/manuscript/101"), `${tag}: the right arrow opens the next page`);
    await page.waitForSelector(".word-button, .notext-page");
    await page.locator("h1").click();
    await page.keyboard.press("ArrowLeft");
    await page.waitForURL(/manuscript\/100$/, { timeout: 10000 }).catch(() => undefined);
    check(page.url().endsWith("/manuscript/100"), `${tag}: the left arrow opens the page before`);
    // the verses when a line and a word are chosen (page 2)
    await open("/manuscript/2", ".word-button");
    const lineButton = width < 600 ? page.locator(".list-line-button").nth(1) : page.locator(".line-button").nth(1);
    await lineButton.click({ force: true });
    await page.waitForSelector(".reading-menu");
    await page.waitForSelector(".reading-menu .verse-box, .reading-menu .verse-id, .reading-menu [lang=id]", { timeout: 15000 }).catch(() => undefined);
    const lineVerses = await page.evaluate(() => [...document.querySelectorAll(".reading-menu .verse-id")].map((e) => e.textContent).filter(Boolean));
    check(lineVerses.length > 0, `${tag}: a line of page 2 shows its verses (${lineVerses.length})`);
    await page.screenshot({ path: `/out/${TAG}-page2-line-${lang}-${width}.png`, fullPage: false });
    await page.locator(".menu-close").click();
    await page.waitForSelector(".reading-menu", { state: "detached" });
    // A word on screen and left of where the menu opens, so that the click lands on the word and not on anything else.
    const wordId = await page.evaluate(() => {
      const words = [...document.querySelectorAll(".word-button")];
      const left = words.find((b) => { const r = b.getBoundingClientRect(); return r.width > 0 && r.right < window.innerWidth * 0.45 && r.top > 0 && r.bottom < window.innerHeight; });
      return (left ?? words[3])?.dataset.word ?? null;
    });
    await page.locator(`.word-button[data-word="${wordId}"]`).first().click();
    await page.waitForSelector(".reading-menu");
    await page.waitForSelector(".reading-menu .verse-line, .reading-menu .verse-id", { timeout: 15000 }).catch(() => undefined);
    const wordVerses = await page.evaluate(() => document.querySelectorAll(".reading-menu .verse-line, .reading-menu .verse-id").length);
    check(wordVerses > 0, `${tag}: a word of page 2 shows the verses of its line (${wordVerses})`);
    await context.close();
  }
}
await browser.close();
console.log(`volume problems: ${problems}`);
if (problems > 0) process.exit(1);
