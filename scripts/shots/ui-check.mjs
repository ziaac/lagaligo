// Real-browser check of the ui-polish spec: the home page, the status dialog, the tier icon (hover, keyboard focus,
// tap), no thick lines and no data note on the translator page, type styles, and no sideways scroll at 390 px.
// Run inside the Playwright image (ui-check.ps1). BASE is the address of the app. Nothing is stored.
import fs from "node:fs";
import { chromium, devices } from "playwright";

const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const OUT = "/out";
const en = JSON.parse(fs.readFileSync("/i18n/en.json", "utf8"));
const id = JSON.parse(fs.readFileSync("/i18n/id.json", "utf8"));
const problems = [];
const check = (ok, message) => {
  console.log(ok ? "ok  " : "FAIL", message);
  if (!ok) problems.push(message);
};
const DECODE = encodeURIComponent("\u1a12\u1a19\u1a0b\u1a1a");
const browser = await chromium.launch();

// 1. Home page.
for (const [lang, t] of [["en", en], ["id", id]]) {
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  await page.goto(`${BASE}/${lang}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".home-actions");
  const m = await page.evaluate(() => {
    const box = (s) => { const r = document.querySelector(s).getBoundingClientRect(); return { x: r.x, w: r.width, y: r.y, h: r.height }; };
    return { img: box(".home-logo img"), actions: box(".home-actions"), claim: box(".home-claim"), vw: document.documentElement.clientWidth, siteName: !!document.querySelector(".site-name"), facts: !!document.querySelector(".facts"), switch: !!document.querySelector(".lang-switch") };
  });
  const centre = (b) => Math.abs(b.x + b.w / 2 - m.vw / 2);
  check(centre(m.img) <= 2, `${lang}: the logo is centred (off by ${centre(m.img).toFixed(1)} px)`);
  check(centre(m.claim) <= 2 && centre(m.actions) <= 2, `${lang}: the sentence and the buttons are centred`);
  check(!m.siteName && m.switch, `${lang}: no site name in the header of the home page, the language switch is there`);
  check(!m.facts, `${lang}: no status card on the home page`);
  const buttons = await page.locator(".home-actions a").allInnerTexts();
  check(JSON.stringify(buttons) === JSON.stringify([t["home.translate"], t["home.learn"]]), `${lang}: the two buttons are "${buttons.join('" and "')}"`);
  await page.screenshot({ path: `${OUT}/ui-home-${lang}.png` });
  await page.close();
}
{
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  await page.goto(`${BASE}/en/translate`, { waitUntil: "networkidle" });
  check((await page.locator(".site-name").count()) === 1, "the header of another page keeps the site name");
  await page.close();
}

// 2. Status dialog: opens from the footer, Escape and the close button close it, the focus goes back.
{
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  await page.goto(`${BASE}/en/translate`, { waitUntil: "networkidle" });
  const opener = page.getByRole("button", { name: en["nav.status"] });
  await opener.click();
  const dialog = page.locator("[role=dialog]");
  await dialog.waitFor();
  await page.waitForSelector(".status-dialog .facts", { timeout: 15000 });
  check((await dialog.innerText()).includes(en["status.field.lexicon"]), "the dialog shows the status facts");
  check(await page.evaluate(() => document.activeElement?.closest("[role=dialog]") !== null), "the focus is inside the dialog");
  for (let i = 0; i < 6; i++) await page.keyboard.press("Tab");
  check(await page.evaluate(() => document.activeElement?.closest("[role=dialog]") !== null), "Tab stays inside the dialog");
  await page.screenshot({ path: `${OUT}/ui-status-dialog.png` });
  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "detached" });
  await page.waitForTimeout(100);
  check(await page.evaluate(() => document.activeElement?.textContent === "Status"), "Escape closes the dialog and the focus is back on the Status button");
  await opener.click();
  await dialog.waitFor();
  await page.locator(".dialog-close").click();
  await dialog.waitFor({ state: "detached" });
  await page.waitForTimeout(100);
  check(await page.evaluate(() => document.activeElement?.textContent === "Status"), "the close button closes the dialog and the focus is back");
  await page.close();
}
{
  const page = await browser.newPage({ viewport: { width: 390, height: 800 } });
  await page.goto(`${BASE}/id`, { waitUntil: "networkidle" });
  await page.getByRole("button", { name: id["nav.status"] }).click();
  await page.waitForSelector(".status-dialog .facts", { timeout: 15000 });
  const box = await page.locator(".status-dialog").boundingBox();
  check(box.x >= 0 && box.x + box.width <= 391, "the status dialog fits 390 px");
  check(!(await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth)), "no sideways scroll with the dialog open at 390 px");
  await page.close();
}

// 3. Tier icon: hover, keyboard focus and tap each show the meaning; the aria-label holds it.
{
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  await page.goto(`${BASE}/en/translate?mode=lontara&text=${DECODE}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".reading-list");
  const icon = page.locator(".result-head .tier-icon-button");
  const body = page.locator(".result-head .tier-icon-body");
  const label = await icon.getAttribute("aria-label");
  check(label === `${en["tier.flagged"]}: ${en["tier.flagged.tip"]}`, "the icon has the tier name and its explanation as its accessible name");
  check(!(await body.isVisible()), "the meaning is hidden at rest");
  await icon.hover();
  check(await body.isVisible(), "the meaning shows on hover");
  await page.mouse.move(0, 0);
  await icon.focus();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Shift+Tab");
  check(await body.isVisible(), "the meaning shows on keyboard focus");
  const rect = await body.boundingBox();
  check(rect.x >= 0 && rect.x + rect.width <= 1100, "the explanation stays inside the page");
  await page.keyboard.press("Escape");
  check(!(await body.isVisible()), "Escape closes the meaning");
  await page.close();
}
{
  const context = await browser.newContext({ ...devices["iPhone 13"], viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  await page.goto(`${BASE}/en/translate?mode=lontara&text=${DECODE}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".reading-list");
  const icon = page.locator(".result-head .tier-icon-button");
  const body = page.locator(".result-head .tier-icon-body");
  await icon.tap();
  check(await body.isVisible(), "the meaning shows on a tap");
  const rect = await body.boundingBox();
  check(rect.x >= 0 && rect.x + rect.width <= 391, "the explanation fits 390 px");
  await page.screenshot({ path: `${OUT}/ui-tier-tap.png` });
  await icon.tap();
  check(!(await body.isVisible()), "a second tap closes it");
  await context.close();
}

// 4. The translator page: no thick line, no data note, type styles, no sideways scroll, (i) count.
for (const [lang, t] of [["en", en], ["id", id]]) {
  for (const width of [1100, 390]) {
    const page = await browser.newPage({ viewport: { width, height: 900 } });
    await page.goto(`${BASE}/${lang}/translate?mode=lontara&text=${DECODE}`, { waitUntil: "networkidle" });
    await page.waitForSelector(".reading-list");
    const m = await page.evaluate(() => {
      const thick = [];
      for (const el of document.querySelectorAll("main *")) {
        const s = getComputedStyle(el);
        for (const side of ["Top", "Left", "Right", "Bottom"]) {
          const w = parseFloat(s[`border${side}Width`]);
          if (w > 1.01 && s[`border${side}Style`] !== "none") thick.push(`${el.className} ${side} ${w}px`);
        }
      }
      const text = document.body.innerText;
      const one = (sel) => { const e = document.querySelector(sel); return e ? getComputedStyle(e) : null; };
      return {
        thick: [...new Set(thick)].filter((x) => !/word-box|is-selected|primary-button|mode-option|text-input|example|toggle|footer|site|lang-/.test(x)),
        toConfirm: /\(to confirm\)|to confirm/.test(text),
        overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
        infoTips: document.querySelectorAll(".results .info-tip-button").length,
        expectedIcons:
          document.querySelectorAll(".result-head .tier-icon-button").length +
          document.querySelectorAll(".letters-line .tier-icon-button").length +
          document.querySelectorAll(".reading .tier-icon-button").length,
        spaced: [...document.querySelectorAll("body *")].filter((e) => {
          const s = getComputedStyle(e);
          return s.textTransform === "uppercase" || s.letterSpacing !== "normal";
        }).length,
        tierIcons: document.querySelectorAll(".result-card .tier-icon-button").length,
        tierNames: document.querySelectorAll(".result-card .tier-name").length,
        latin: one(".reading-latin")?.fontWeight,
        gloss: one(".t-gloss")?.fontStyle,
        detail: one(".t-detail")?.fontSize,
        label: one(".t-label")?.textTransform,
        labelSize: one(".t-label")?.fontSize,
        lontara: one(".result-head .lontara")?.fontSize,
      };
    });
    check(m.thick.length === 0, `${lang} ${width}px: no border thicker than 1 px on the translator page${m.thick.length ? " (" + m.thick.slice(0, 4).join("; ") + ")" : ""}`);
    check(!m.toConfirm, `${lang} ${width}px: no "(to confirm)" on the page`);
    check(!m.overflow, `${lang} ${width}px: no sideways scroll`);
    check(m.tierNames === 0 && m.tierIcons === m.expectedIcons, `${lang} ${width}px: the tier is an icon (${m.tierIcons} icons, expected ${m.expectedIcons}: head, letters with a note, one per reading; ${m.tierNames} names)`);
    check(m.infoTips === 1, `${lang} ${width}px: ${m.infoTips} (i) icon on the result (was 23)`);
    check(m.spaced === 0, `${lang} ${width}px: no uppercase and no letter spacing on any element (${m.spaced} found)`);
    check(Number(m.latin) >= 600 && m.gloss === "italic" && m.label === "none" && parseFloat(m.detail) < 15 && parseFloat(m.labelSize) < 13 && parseFloat(m.lontara) >= 28,
      `${lang} ${width}px: type styles (Latin ${m.latin}, gloss ${m.gloss}, label ${m.label} ${m.labelSize}, detail ${m.detail}, Lontara ${m.lontara})`);
    if (width === 1100) {
      const unconfirmed = await page.locator(".letters-line .tier-icon-button").first().getAttribute("aria-label");
      check(unconfirmed.includes(t["decode.roman.unconfirmed"].replace("{sign}", "e")), `${lang}: the unconfirmed romanization is said in the explanation of the icon`);
    }
    await page.close();
  }
}

await browser.close();
console.log("ui problems:", problems.length);
if (problems.length > 0) process.exit(9);
