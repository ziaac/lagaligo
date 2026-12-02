// Checks and screenshots of the search by meaning and of the three modes of the Words and sentences page, in both languages at 1100
// and 390 px. TAG goes in the file names. Every line prints ok or FAIL, and the last line counts the problems.
import { chromium } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "search";
let problems = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const open = async (browser, width, url, wait) => {
  const page = await browser.newPage({ viewport: { width, height: 900 } });
  await page.goto(`${BASE}${url}`, { waitUntil: "networkidle" });
  await page.waitForSelector(wait, { timeout: 20000 });
  return page;
};
const LABELS = {
  en: ["Bugis (Latin letters) to Lontara", "Lontara to Bugis (Latin letters)", "Search from English"],
  id: ["Bugis (huruf Latin) ke Lontara", "Lontara ke Bugis (huruf Latin)", "Cari dari bahasa Indonesia"],
};
const NOTE = {
  en: "The English meanings in this dictionary are machine translations of Dutch headwords. This is a word search, not a sentence translation.",
  id: "Arti Indonesia di kamus ini adalah terjemahan mesin dari kata kepala Belanda. Ini pencarian kata, bukan terjemahan kalimat.",
};
const PLACEHOLDER = { en: "example: meloka manre", id: "contoh: meloka manre" };
const SEE_ALL = { en: "see all", id: "lihat semua" };
const STATS = () => ({
  overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
  spaced: [...document.querySelectorAll("body *")].filter((e) => getComputedStyle(e).textTransform === "uppercase" || getComputedStyle(e).letterSpacing !== "normal").length,
  leftBorder: [...document.querySelectorAll(".result-card, .notice, .reading")].filter((e) => parseFloat(getComputedStyle(e).borderLeftWidth) > parseFloat(getComputedStyle(e).borderTopWidth)).length,
  nonFlagged: document.querySelectorAll(".results .tier-icon-button:not([data-tier='flagged'])").length,
});
const browser = await chromium.launch();
for (const width of [1100, 390]) {
  for (const lang of ["en", "id"]) {
    const tag = `${lang} ${width}px`;
    const own = lang === "id" ? "mau makan" : "want food";
    // 1. The three labels and the placeholder of the Bugis input.
    let page = await open(browser, width, `/${lang}/read?mode=latin`, ".mode-switch");
    const modes = await page.evaluate(() => [...document.querySelectorAll(".mode-option")].map((b) => b.textContent));
    check(JSON.stringify(modes) === JSON.stringify(LABELS[lang]), `${tag}: the three modes are "${modes.join('", "')}"`);
    const placeholder = await page.evaluate(() => document.querySelector("#reader-text").placeholder);
    check(placeholder === PLACEHOLDER[lang], `${tag}: the placeholder is "${placeholder}"`);
    await page.screenshot({ path: `/out/${TAG}-modes-${lang}-${width}.png`, fullPage: true });
    // The search mode has its own placeholder and examples in the language of the page.
    await page.locator(".mode-option", { hasText: LABELS[lang][2] }).click();
    const sp = await page.evaluate(() => ({ placeholder: document.querySelector("#reader-text").placeholder, examples: [...document.querySelectorAll(".example-list button")].map((b) => b.textContent) }));
    check(sp.placeholder === (lang === "id" ? "contoh: mau makan" : "example: want food"), `${tag}: the search placeholder is "${sp.placeholder}"`);
    check(JSON.stringify(sp.examples) === JSON.stringify(lang === "id" ? ["mau makan", "makan", "mau"] : ["want food", "food", "want"]), `${tag}: the search examples are ${sp.examples.join(", ")}`);
    await page.close();

    // 2. Two words: two groups, the sentence once, five rows and "see all", references, Lontara, flagged only.
    page = await open(browser, width, `/${lang}/read?mode=search&text=${encodeURIComponent(own)}`, ".search-row");
    await page.waitForTimeout(300);
    const a = await page.evaluate(() => ({
      text: document.querySelector(".results").innerText,
      cards: document.querySelectorAll(".results .result-card").length,
      rows: [...document.querySelectorAll(".results .result-card")].map((c) => c.querySelectorAll(".search-row").length),
      bold: [...document.querySelectorAll(".search-row .spelling-button")].every((b) => parseInt(getComputedStyle(b).fontWeight, 10) >= 600),
      lontara: [...document.querySelectorAll(".search-row .lontara")].length,
      refs: document.querySelectorAll(".search-row .reading-ref").length,
    }));
    const s = await page.evaluate(STATS);
    check(a.cards === 2, `${tag}: "${own}" gives two groups (${a.cards})`);
    const tips = await page.locator(".readings-heading .info-tip-body").allTextContents();
    check(tips.length === 1 && tips[0] === NOTE[lang] && !a.text.includes(NOTE[lang]), `${tag}: the sentence about the meanings is in the (i) of the results heading, once`);
    check(a.rows.every((n) => n <= 5), `${tag}: at most five rows per group at first (${a.rows.join(", ")})`);
    check(a.text.includes(SEE_ALL[lang]), `${tag}: "${SEE_ALL[lang]}" is offered`);
    check(a.bold && a.lontara > 0 && a.refs === a.rows.reduce((s, n) => s + n, 0), `${tag}: bold spelling, Lontara and a reference line on every row (${a.lontara} Lontara, ${a.refs} references)`);
    check(s.nonFlagged === 0, `${tag}: every tier icon is flagged`);
    check(!s.overflow, `${tag}: no sideways scroll`);
    check(s.spaced === 0, `${tag}: no uppercase and no letter spacing`);
    check(s.leftBorder === 0, `${tag}: no left border on a box`);
    await page.screenshot({ path: `/out/${TAG}-two-words-${lang}-${width}.png`, fullPage: true });
    await page.locator(".others .link-button").first().click();
    const opened = await page.evaluate(() => Math.max(...[...document.querySelectorAll(".results .result-card")].map((c) => c.querySelectorAll(".search-row").length)));
    check(opened > 5, `${tag}: "see all" opens the rest (${opened} rows)`);
    await page.screenshot({ path: `/out/${TAG}-see-all-${lang}-${width}.png`, fullPage: true });
    await page.close();

    // 3. The words that must be found.
    // ló (Willen) and ânre must be the first row. téya ("tidak mau") must not be above ló.
    const musts = lang === "id" ? [["makan", "Eten"], ["mau", "Willen"]] : [["eat", "Eten"], ["food", "Spijs"], ["want", "Willen"]];
    for (const [w, headword] of musts) {
      page = await open(browser, width, `/${lang}/read?mode=search&text=${encodeURIComponent(w)}`, ".search-row");
      const rows = await page.evaluate(() => [...document.querySelectorAll(".search-row")].map((r) => r.innerText));
      check(rows[0].includes(headword), `${tag}: "${w}" has ${headword} in the first row`);
      if (w === "mau") {
        const teya = rows.findIndex((r) => /t[eé]ya/.test(r));
        check(teya === -1 || teya > 0, `${tag}: téya is not the first row for "mau" (row ${teya + 1})`);
        check(rows[0].includes("mau, ingin"), `${tag}: the first row shows the meaning "mau, ingin"`);
        const first = await page.evaluate(() => { const g = document.querySelector(".search-row .reading-meanings"); return g ? getComputedStyle(g).fontStyle : ""; });
        check(first === "italic", `${tag}: the meaning is in italics`);
      }
      await page.close();
    }
    // A word cut into pieces that mean nothing is not cut: ai and ua.
    for (const w of ["ai", "ua"]) {
      page = await open(browser, width, `/${lang}/read?mode=latin&text=${w}`, ".result-card");
      const split = await page.evaluate(() => document.querySelectorAll(".split").length);
      check(split === 0, `${tag}: "${w}" is not cut into a vowel and an affix`);
      await page.close();
    }

    // 4. A partial match is marked, nothing found is said, and a click on an example works.
    page = await open(browser, width, `/${lang}/read?mode=search&text=${encodeURIComponent(lang === "id" ? "makana" : "foo")}`, ".result-card");
    const p = await page.evaluate(() => ({ note: !!document.querySelector(".results .notice-warn"), rows: document.querySelectorAll(".search-row").length }));
    check(p.note && p.rows > 0, `${tag}: a piece of a word is marked as a partial match (${p.rows} rows)`);
    await page.close();
    // A list longer than the limit of the backend says that it was cut.
    page = await open(browser, width, `/${lang}/read?mode=search&text=${encodeURIComponent(lang === "id" ? "menga" : "ing")}`, ".search-row");
    const cut = await page.evaluate(() => ({ text: document.querySelector(".results").innerText }));
    check((lang === "id" ? /Menampilkan 100 dari \d+ kata Bugis/ : /Showing 100 of \d+ Bugis words/).test(cut.text), `${tag}: a list cut by the limit says so`);
    await page.close();
    page = await open(browser, width, `/${lang}/read?mode=search&text=zzzqq`, ".result-card");
    const n = await page.evaluate(() => document.querySelector(".results").innerText);
    check(n.includes(lang === "id" ? "Tidak ada arti di kamus" : "No dictionary meaning has this word"), `${tag}: nothing found is said`);
    await page.close();
    page = await open(browser, width, `/${lang}/read?mode=search`, ".example-list");
    await page.locator(".example-list button").first().click();
    await page.waitForSelector(".search-row", { timeout: 15000 });
    check(true, `${tag}: an example runs the search`);
    await page.close();

    // 5. The engine bug: a plain u is written with the letter A and the sign u.
    page = await open(browser, width, `/${lang}/read?mode=latin&text=mau`, ".result-card");
    const m = await page.evaluate(() => ({ text: document.querySelector(".results").innerText, lontara: document.querySelector(".results .lontara-large")?.textContent }));
    check(m.lontara === "\u1a06\u1a15\u1a18", `${tag}: mau is written ${m.lontara} (expected \u1a06\u1a15\u1a18)`);
    check(!/no rule|tidak punya aturan/i.test(m.text), `${tag}: mau is not refused`);
    await page.screenshot({ path: `/out/${TAG}-mau-${lang}-${width}.png`, fullPage: true });
    await page.close();
  }
}
await browser.close();
console.log(`search problems: ${problems}`);
if (problems > 0) process.exit(1);
