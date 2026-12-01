// Checks and screenshots of the meaning of a typed Latin word (learning-path, task 2): the entries of the typed spelling,
// the cut into a stem and affixes, the examples, in both languages at 1100 and 390 px. TAG goes in the file names.
import { chromium } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "latin";
let problems = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const open = async (browser, width, url, wait) => {
  const page = await browser.newPage({ viewport: { width, height: 900 } });
  await page.goto(`${BASE}${url}`, { waitUntil: "networkidle" });
  await page.waitForSelector(wait, { timeout: 20000 });
  return page;
};
const browser = await chromium.launch();
for (const width of [1100, 390]) {
  for (const lang of ["en", "id"]) {
    const tag = `${lang} ${width}px`;
    // 1. Two words typed in the modern spelling: both are found through a stem.
    let page = await open(browser, width, `/${lang}/read?mode=latin&text=${encodeURIComponent("meloka manre")}`, ".split");
    await page.waitForTimeout(300);
    // The meaning line shows 5 meanings and 5 references. "see all" opens the rest (Spijs is far down the list of anre).
    await page.locator(".split .link-button").evaluateAll((els) => els.forEach((e) => e.click()));
    await page.waitForTimeout(200);
    const m = await page.evaluate(() => ({
      cards: document.querySelectorAll(".result-card").length,
      lookups: document.querySelectorAll(".result-card .lookup").length,
      splits: document.querySelectorAll(".split").length,
      text: document.querySelector(".results").innerText,
      overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
      flagged: document.querySelectorAll(".split .tier-icon-button[data-tier='flagged']").length,
      other: document.querySelectorAll(".split .tier-icon-button:not([data-tier='flagged'])").length,
      spaced: [...document.querySelectorAll("body *")].filter((e) => getComputedStyle(e).textTransform === "uppercase" || getComputedStyle(e).letterSpacing !== "normal").length,
    }));
    check(m.cards === 2 && m.lookups === 2, `${tag}: two words, each with a meaning section (${m.cards} cards, ${m.lookups} lookups)`);
    check(/Willen/.test(m.text) && /Spijs/.test(m.text), `${tag}: the references Willen and Spijs are shown (after "see all")`);
    check(m.text.includes(lang === "en" ? "convention" : "konvensi"), `${tag}: the affix meaning is labelled as convention`);
    check(m.text.includes("(a)nre") && m.text.includes("ma-"), `${tag}: manre is cut as ma- + (a)nre`);
    check(m.flagged >= m.splits && m.other === 0, `${tag}: every tier icon of a cut is flagged (${m.flagged} icons, ${m.splits} cuts, ${m.other} other)`);
    check(!m.overflow, `${tag}: no sideways scroll`);
    check(m.spaced === 0, `${tag}: no uppercase and no letter spacing`);
    await page.screenshot({ path: `/out/${TAG}-meloka-manre-${lang}-${width}.png`, fullPage: true });
    await page.close();
    // 2. A spelling of Matthes as it is typed finds its entry as it stands.
    page = await open(browser, width, `/${lang}/read?mode=latin&text=${encodeURIComponent("l\u00ea\u00f1ro\u00f1g")}`, ".lookup");
    const a = await page.evaluate(() => document.querySelector(".results").innerText);
    check(/Aal/.test(a), `${tag}: l\u00ea\u00f1ro\u00f1g shows its entry (Aal)`);
    await page.close();
    // 3. The examples are the modern ones, and a click shows a meaning.
    page = await open(browser, width, `/${lang}/read?mode=latin`, ".example-list");
    const examples = await page.evaluate(() => [...document.querySelectorAll(".example-list button")].map((b) => b.textContent));
    check(JSON.stringify(examples) === JSON.stringify(["manre", "meloka manre", "mata", "lalo"]), `${tag}: the examples are ${examples.join(", ")}`);
    await page.locator(".example-list button", { hasText: "mata" }).click();
    await page.waitForSelector(".lookup", { timeout: 15000 });
    const b = await page.evaluate(() => ({ text: document.querySelector(".lookup").innerText, tiers: document.querySelectorAll(".lookup .tier-icon-button").length }));
    check(b.tiers > 0 && /Kijken|Gat/.test(b.text), `${tag}: the example mata shows entries of the dictionary`);
    await page.close();
    // 4. A word with a q is found without the q.
    page = await open(browser, width, `/${lang}/read?mode=latin&text=${encodeURIComponent("sureq")}`, ".lookup");
    const c = await page.evaluate(() => document.querySelector(".results").innerText);
    check(/Brief|Geschrift/.test(c), `${tag}: sureq (q ignored) shows its entry`);
    await page.screenshot({ path: `/out/${TAG}-sureq-${lang}-${width}.png`, fullPage: true });
    await page.close();
    // 5. Nothing found is said.
    page = await open(browser, width, `/${lang}/read?mode=latin&text=${encodeURIComponent("zzzz")}`, ".result-card");
    const d = await page.evaluate(() => document.querySelector(".results").innerText);
    check(d.includes(lang === "en" ? "No lexicon entry was found" : "Tidak ada entri kamus"), `${tag}: nothing found is said`);
    await page.close();
  }
}
await browser.close();
console.log("latin problems:", problems);
if (problems > 0) process.exit(9);
