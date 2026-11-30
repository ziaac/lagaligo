// Real-browser check of the manuscript viewer (Task 9.1 of the manuscript viewer spec). Nothing is stored.
// Keyboard path, touch tap, phrase and line selection, menus of an in-scope, an out-of-scope and a split word,
// the report action, and the text on the image (hidden at first, one switch, remembered for the session, not cut).
// Run inside the Playwright image (viewer-check.ps1). BASE is the address of the app.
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

const answer = await (await fetch(`${BASE}/api/manuscript/pages/nbg188-part1-p001`)).json();
const words = answer.page.lines.flatMap((l) => l.words.map((w, i) => ({ ...w, line: l })));
const outOfScope = words.find((w) => w.reading?.marker_tier === "out_of_scope");
const inScope = words.find((w) => w.reading?.marker_tier === "flagged" && !w.split);
const split = words.find((w) => w.split === "start");

const browser = await chromium.launch();

// 1. Text on the image: hidden at first, one switch, remembered for the session, never cut.
{
  const context = await browser.newContext({ viewport: { width: 1100, height: 1000 } });
  const page = await context.newPage();
  await page.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
  await page.waitForSelector(".ms-canvas:not(.is-loading)", { timeout: 30000 });
  check((await page.locator(".word-box .word-text").count()) === 0, "text is hidden at first");
  check((await page.locator(".word-box").count()) === words.length, `every word is a button while the text is hidden (${words.length})`);
  const toggle = page.getByRole("button", { name: en["viewer.text.show"] });
  check((await toggle.getAttribute("aria-pressed")) === "false", "the switch says not pressed");
  await page.screenshot({ path: `${OUT}/viewer-text-hidden.png` });
  await toggle.click();
  await page.waitForTimeout(500);
  check((await page.locator(".word-box .word-text").count()) === words.filter((w) => w.lontara).length, "text is shown after the switch");
  check((await toggle.getAttribute("aria-pressed")) === "true", "the switch says pressed");
  // A text is cut when it is wider than its box and something hides the rest. Here nothing hides it: count and report.
  const wider = await page.locator(".word-box").evaluateAll((boxes) =>
    boxes.filter((b) => {
      const text = b.querySelector(".word-text");
      return text && text.getBoundingClientRect().width > b.getBoundingClientRect().width + 1;
    }).length,
  );
  const clipped = await page.locator(".word-box .word-text").evaluateAll((texts) => texts.filter((x) => getComputedStyle(x).overflow !== "visible" || getComputedStyle(x.parentElement).overflow !== "visible").length);
  console.log("     texts wider than their box after fitting:", wider);
  check(wider === 0, "every shown text fits its box");
  check(clipped === 0, "no text is clipped by overflow");
  await page.screenshot({ path: `${OUT}/viewer-text-shown.png` });
  await page.reload({ waitUntil: "networkidle" });
  await page.waitForSelector(".ms-canvas:not(.is-loading)");
  await page.waitForTimeout(300);
  check((await page.locator(".word-box .word-text").count()) > 0, "the choice is remembered after a reload in the same session");
  const fresh = await browser.newContext({ viewport: { width: 1100, height: 1000 } });
  const other = await fresh.newPage();
  await other.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
  await other.waitForSelector(".ms-canvas:not(.is-loading)");
  check((await other.locator(".word-box .word-text").count()) === 0, "a new session starts with the text hidden");
  await fresh.close();
  await context.close();
}

// 2. Keyboard path.
{
  const page = await browser.newPage({ viewport: { width: 1100, height: 1000 } });
  await page.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
  await page.waitForSelector(".ms-canvas:not(.is-loading)");
  let reached = false;
  for (let i = 0; i < 40 && !reached; i++) {
    await page.keyboard.press("Tab");
    reached = await page.evaluate(() => document.activeElement?.classList.contains("word-box") ?? false);
  }
  const first = await page.evaluate(() => document.activeElement?.dataset.word);
  check(reached && first === words[0].id, `Tab reaches the first word (${first})`);
  await page.keyboard.press("ArrowRight");
  // The focus moves one frame after the key.
  await page.waitForTimeout(200);
  const second = await page.evaluate(() => document.activeElement?.dataset.word);
  check(second === words[1].id, `ArrowRight moves to the next word (${second})`);
  await page.keyboard.press("ArrowDown");
  await page.waitForTimeout(200);
  const below = await page.evaluate(() => document.activeElement?.dataset.word);
  check(below === answer.page.lines.find((l) => l.number === 2).words[1].id, `ArrowDown moves to the same place on the next line (${below})`);
  await page.keyboard.press("Enter");
  await page.locator(".reading-menu").waitFor();
  check(await page.evaluate(() => document.activeElement?.closest(".reading-menu") !== null), "Enter opens the menu and the focus is inside");
  for (let i = 0; i < 30; i++) await page.keyboard.press("Tab");
  check(await page.evaluate(() => document.activeElement?.closest(".reading-menu") !== null), "Tab stays inside the open menu");
  await page.keyboard.press("Escape");
  await page.locator(".reading-menu").waitFor({ state: "detached" });
  const back = await page.evaluate(() => document.activeElement?.dataset.word);
  check(back === below, `Escape closes the menu and gives the focus back (${back})`);
  await page.close();
}

// 3. Touch: a tap on a small screen opens the same menu from the list view.
{
  const context = await browser.newContext({ ...devices["iPhone 13"], viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  await page.goto(`${BASE}/id/manuscript`, { waitUntil: "networkidle" });
  await page.waitForSelector(".ms-list");
  const target = page.locator(`#list-${inScope.id}`);
  const size = await target.boundingBox();
  check(size && size.width >= 44 && size.height >= 44, `a word in the list is a target of at least 44 px (${Math.round(size?.width)} x ${Math.round(size?.height)})`);
  await target.tap();
  await page.locator(".reading-menu .word-result").waitFor({ timeout: 15000 });
  const box = await page.locator(".reading-menu").boundingBox();
  check(box && box.x >= 0 && box.x + box.width <= 390 + 1, "the menu is a sheet inside the screen");
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  check(!overflow, "no sideways scroll with the menu open at 390 px");
  check((await page.locator(".reading-menu").innerText()).includes(id["viewer.menu.engine"]), "the menu speaks Indonesian on /id");
  await page.screenshot({ path: `${OUT}/viewer-touch-menu.png` });
  await context.close();
}

// 4. Phrase and line, in-scope, out-of-scope and split menus, and the report action.
{
  const page = await browser.newPage({ viewport: { width: 1100, height: 1000 } });
  const open = async (sel) => {
    await page.goto(`${BASE}/en/manuscript?sel=${sel}`, { waitUntil: "networkidle" });
    await page.locator(".reading-menu").waitFor();
    await page.waitForFunction(() => !document.querySelector(".reading-menu .skeleton-bar"), null, { timeout: 15000 });
    return page.locator(".reading-menu");
  };
  let menu = await open(inScope.id);
  check((await menu.locator(".candidate").count()) > 0, `in-scope word ${inScope.id} shows readings`);
  await page.getByRole("button", { name: en["viewer.menu.next"] }).click();
  await page.waitForFunction(() => new URL(location.href).searchParams.get("sel")?.includes(","));
  const phrase = new URL(page.url()).searchParams.get("sel");
  check(phrase.split(",").length === 2, `"Add next word" makes a phrase (${phrase})`);
  await page.getByRole("button", { name: en["viewer.menu.whole_line"] }).click();
  await page.waitForFunction((n) => new URL(location.href).searchParams.get("sel")?.split(",").length === n, inScope.line.words.length);
  check(true, `"Select whole line" selects ${inScope.line.words.length} words`);

  menu = await open(outOfScope.id);
  check((await menu.locator(".notice-oos").count()) > 0 && (await menu.locator(".candidate").count()) === 0, `out-of-scope word ${outOfScope.id} shows its reason and no list`);

  menu = await open(split.id);
  check((await menu.locator(".split-note").count()) === 1, `split word ${split.id} shows the whole word`);
  await page.getByRole("link", { name: en["viewer.menu.report"] }).click();
  await page.waitForSelector(".context-chip");
  const url = new URL(page.url());
  check(url.pathname === "/en/feedback" && url.searchParams.get("kind") === "line_reading" && url.searchParams.get("word") === split.id, `the report action opens the form with kind and context (${url.search})`);
  check((await page.locator(".kind-switch [aria-checked=true]").innerText()) === en["feedback.kind.line_reading"], "the form has the kind line reading");
  await page.close();
}

await browser.close();
console.log("viewer problems:", problems.length);
if (problems.length > 0) process.exit(7);
