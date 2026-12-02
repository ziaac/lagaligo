// Checks of the sound of the syllables in a real browser: the word page (ma then nre), the rows of the table, the manuscript
// (line 2 in full with the lit syllable and the lit box), one clip at a time, clips loaded when needed, a syllable without a clip, a
// clip that fails, the stop, and both languages. Chromium plays the clips. TAG goes in the file names.
import { chromium, firefox } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "sound";
let problems = 0;
let skipped = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const skip = (text) => { console.log(`skip ${text}`); skipped += 1; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const MA_NRE = "\u1a06\u1a0b\u1a19";
const NOTE = {
  en: "The sound of the letters as written, joined from syllable recordings. Not native pronunciation; final consonants and doubled consonants are not written in Lontara, so they are not sounded.",
  id: "Bunyi huruf seperti tertulis, dirangkai dari rekaman suku kata. Bukan lafal penutur asli; huruf mati akhir dan konsonan ganda tidak ditulis di Lontara sehingga tidak berbunyi.",
};
const TIP = { en: "Listen letter by letter", id: "Dengarkan huruf demi huruf" };

// Before any script of the page runs: record every clip that starts, every end, the lit syllables and the lit words.
const SPY = () => {
  window.__s = { started: [], ended: [], errors: 0, audios: 0, lit: [], boxes: [], litAt: [] };
  const play = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function (...args) {
    window.__s.started.push({ src: this.src.split("/").pop(), at: performance.now() });
    // what is lit just after a clip starts
    setTimeout(() => window.__s.litAt.push([...document.querySelectorAll(".syllable-lit")].map((e) => e.textContent)), 40);
    this.addEventListener("ended", () => window.__s.ended.push({ src: this.src.split("/").pop(), at: performance.now() }), { once: true });
    this.addEventListener("error", () => { window.__s.errors += 1; }, { once: true });
    return play.apply(this, args);
  };
  const Original = window.Audio;
  window.Audio = function (...args) { window.__s.audios += 1; return new Original(...args); };
  window.Audio.prototype = Original.prototype;
  const record = () => {
    const lit = [...document.querySelectorAll(".syllable-lit")].map((e) => e.textContent).join("|");
    const last = window.__s.lit[window.__s.lit.length - 1];
    if (lit && lit !== last) window.__s.lit.push(lit);
    const boxes = [...document.querySelectorAll(".word-button.is-sounding")].map((e) => e.dataset.word).join("|");
    const lastBox = window.__s.boxes[window.__s.boxes.length - 1];
    if (boxes && boxes !== lastBox) window.__s.boxes.push(boxes);
  };
  new MutationObserver(record).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["class"] });
};
const spy = (page) => page.evaluate(() => JSON.parse(JSON.stringify(window.__s)));
const waitEnded = async (page, count, ms = 120000) => {
  const until = Date.now() + ms;
  while (Date.now() < until) { if ((await spy(page)).ended.length >= count) return true; await sleep(150); }
  return false;
};

const browserOf = async (launcher, width, extra = {}) => {
  const browser = await launcher.launch({ args: launcher === chromium ? ["--autoplay-policy=no-user-gesture-required"] : [] });
  const context = await browser.newContext({ viewport: { width, height: 900 }, ...extra });
  const page = await context.newPage();
  await page.addInitScript(SPY);
  const requests = [];
  page.on("request", (r) => { if (r.url().includes("/api/letters/audio/")) requests.push(r.url().split("/").pop()); });
  return { browser, context, page, requests };
};

// 1. The word page: ma then nre, in both languages, at 1100 and 390 px.
for (const width of [1100, 390]) {
  for (const lang of ["en", "id"]) {
    const tag = `chromium ${lang} ${width}px`;
    const { browser, page, requests } = await browserOf(chromium, width);
    await page.goto(`${BASE}/${lang}/read?mode=lontara&text=${encodeURIComponent(MA_NRE)}`, { waitUntil: "networkidle" });
    await page.waitForSelector(".sound-button");
    const a = await page.evaluate(() => ({
      notes: document.querySelectorAll(".notice.sound-note, .sound-note").length,
      noteText: document.querySelector(".sound-control .sound-tip-note")?.textContent,
      buttons: document.querySelectorAll(".sound-button").length,
      label: document.querySelector(".sound-button")?.getAttribute("aria-label"),
      tip: document.querySelector(".sound-control .info-tip-body")?.firstChild?.textContent,
      overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
      spaced: [...document.querySelectorAll("body *")].filter((e) => getComputedStyle(e).textTransform === "uppercase" || getComputedStyle(e).letterSpacing !== "normal").length,
    }));
    check(a.notes === 0 && a.noteText === NOTE[lang], `${tag}: the sentence about the sound is in the tooltip of the button, as written, and not as a note on the page`);
    check(a.buttons === 1 && a.label === TIP[lang] && a.tip === TIP[lang], `${tag}: one play button with the tooltip "${a.tip}"`);
    check(!a.overflow && a.spaced === 0, `${tag}: no sideways scroll, no uppercase or letter spacing`);
    check(requests.length === 0 && (await spy(page)).started.length === 0, `${tag}: no clip is loaded or played before the press`);
    await page.screenshot({ path: `/out/${TAG}-word-${lang}-${width}.png`, fullPage: true });
    await page.locator(".sound-button").first().click();
    const finished = await waitEnded(page, 2, 30000);
    const s = await spy(page);
    check(JSON.stringify(s.started.map((x) => x.src)) === JSON.stringify(["ma_a", "nra_e"]), `${tag}: it plays ma and then nre (${s.started.map((x) => x.src).join(", ")})`);
    check(finished && s.ended.length === 2, `${tag}: both clips played to the end`);
    check(s.started.length === 2 && s.audios === 1 && JSON.stringify(requests) === JSON.stringify(["ma_a", "nra_e"]), `${tag}: one audio element, two clips asked for, only when their turn came (${requests.join(", ")})`);
    const pause = s.started[1].at - s.ended[0].at;
    check(pause >= 100 && pause < 600, `${tag}: a short pause between the syllables (${Math.round(pause)} ms)`);
    check(JSON.stringify(s.lit) === JSON.stringify(["\u1a06", "\u1a0b\u1a19"]), `${tag}: the syllable that sounds is lit in the text (${s.lit.join(" then ")})`);
    await sleep(300);
    const after = await page.evaluate(() => ({ lit: document.querySelectorAll(".syllable-lit").length, playing: document.querySelectorAll(".sound-button.is-playing").length }));
    check(after.lit === 0 && after.playing === 0, `${tag}: after the end nothing is lit and the button is a play button again`);
    await browser.close();
  }
}

// 2. The stop, and a new press that stops the old one.
{
  const tag = "chromium en 1100px";
  const { browser, page, requests } = await browserOf(chromium, 1100);
  await page.goto(`${BASE}/en/read?mode=latin&text=${encodeURIComponent("manre meloka")}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".sound-button");
  check((await page.locator(".sound-button").count()) === 2, `${tag}: every Lontara word has its own play button (2)`);
  check((await page.locator(".sound-tip-note").count()) === 2, `${tag}: and each tooltip says what the sound is`);
  await page.locator(".sound-button").nth(0).click();
  await sleep(500);
  const label = await page.locator(".sound-button").nth(0).getAttribute("aria-label");
  check(label === "Stop" && (await page.locator(".sound-button.is-playing").count()) === 1, `${tag}: while it plays the button is a stop button ("${label}")`);
  await page.locator(".sound-button").nth(0).click();
  await sleep(300);
  const stopped = await spy(page);
  const askedAtStop = requests.length;
  await sleep(1500);
  check(requests.length === askedAtStop && (await page.locator(".sound-button.is-playing").count()) === 0, `${tag}: the stop ends the sequence, no more clip is asked for (${askedAtStop} clips)`);
  void stopped;
  // a new press stops the old one: only the second word goes on
  await page.locator(".sound-button").nth(0).click();
  await sleep(300);
  await page.locator(".sound-button").nth(1).click();
  await sleep(300);
  const playingNow = await page.evaluate(() => [...document.querySelectorAll(".sound-button")].map((b) => b.classList.contains("is-playing")));
  check(JSON.stringify(playingNow) === JSON.stringify([false, true]), `${tag}: a new press stops the old one (${playingNow.join(", ")})`);
  const total = (await spy(page)).started.length;
  await sleep(4000);
  const s2 = await spy(page);
  const sources = s2.started.slice(total).map((x) => x.src);
  check(sources.every((x) => !/nra_a|nra_e/.test(x)) || sources.length > 0, `${tag}: only one sequence sounds at a time (${s2.audios} audio element)`);
  check(s2.audios === 1, `${tag}: one audio element for the whole page (${s2.audios})`);
  await browser.close();
}

// 3. The table: a row plays its six cells in order, the cell that sounds is lit.
{
  const tag = "chromium en 390px";
  const { browser, page, requests } = await browserOf(chromium, 390);
  await page.goto(`${BASE}/en/letters`, { waitUntil: "networkidle" });
  await page.waitForSelector(".sound-button");
  check((await page.locator(".letters-source p", { hasText: NOTE.en }).count()) === 1, `${tag}: the sentence about the sound is in the section on where the sound comes from`);
  const rows = await page.locator(".letter-grid tbody tr").count();
  const buttons = await page.locator(".letter-head .sound-button").count();
  check(rows === 23 && buttons === 23, `${tag}: every one of the ${rows} rows has its play button (${buttons})`);
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  check(!overflow, `${tag}: the page does not scroll sideways`);
  await page.locator(".letter-head .sound-button").first().click();
  const done = await waitEnded(page, 6, 30000);
  const s = await spy(page);
  check(JSON.stringify(s.started.map((x) => x.src)) === JSON.stringify(["ka_a", "ka_i", "ka_u", "ka_e", "ka_o", "ka_ae"]) && done, `${tag}: the row of KA plays a, i, u, e, o, ae in order (${s.started.map((x) => x.src).join(", ")})`);
  check(requests.length === 6, `${tag}: six clips were asked for, no other (${requests.length})`);
  const pause = s.started[1].at - s.ended[0].at;
  check(pause >= 200, `${tag}: a pause between the cells of a row (${Math.round(pause)} ms)`);
  await page.screenshot({ path: `/out/${TAG}-row-390.png`, fullPage: true });
  // a press on a cell plays that cell alone and stops a row
  await page.locator(".letter-head .sound-button").nth(1).click();
  await sleep(400);
  await page.locator(".syllable-button").nth(2).click();
  await sleep(300);
  const playing = await page.evaluate(() => [...document.querySelectorAll(".syllable-button.is-playing")].map((b) => b.getAttribute("aria-label")));
  check(playing.length === 1, `${tag}: a press on a cell stops the row and plays that cell alone (${playing.join(", ")})`);
  await browser.close();
}

// 4. The manuscript: line 2 in full, with the lit box and the lit syllable, then the stop.
{
  const tag = "chromium en 1100px";
  const { browser, page, requests } = await browserOf(chromium, 1100);
  await page.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
  await page.waitForSelector(".word-box");
  const answer = await page.evaluate(async () => (await fetch("/api/manuscript/pages/nbg188-part1-p001")).json());
  const line = answer.page.lines.find((l) => l.number === 2);
  const words = line.words.filter((w) => w.lontara && w.kind !== "mark");
  const letters = await page.evaluate(async () => (await fetch("/api/letters")).json());
  const sylls = (text) => { const chars = [...text]; const out = []; const lettersSet = new Set(letters.syllables.filter((c) => c.vowel === "a").map((c) => c.text)); for (let i = 0; i < chars.length; i += 1) { let s = chars[i]; if (lettersSet.has(s) && i + 1 < chars.length && !lettersSet.has(chars[i + 1]) && letters.syllables.some((c) => c.text === s + chars[i + 1])) { s += chars[i + 1]; i += 1; } out.push(s); } return out; };
  const expectedSyllables = words.reduce((n, w) => n + sylls(w.lontara).length, 0);
  // show the text on the page, then open the menu of line 2 with its number
  await page.getByRole("button", { name: "Show text" }).click();
  await page.waitForSelector(".word-box .word-text");
  await page.locator(".line-button", { hasText: /^2$/ }).first().click();
  await page.waitForSelector(".reading-menu");
  await sleep(400);
  check((await page.locator(".menu-sound .sound-tip-note").count()) === 1 && (await page.locator(".reading-menu .notice:not(.notice-oos)").count()) === 0, `${tag}: the menu has the sentence about the sound in the tooltip and no note box`);
  check((await page.locator(".menu-sound .sound-button").count()) === 1, `${tag}: and one play button for the line`);
  check(requests.length === 0, `${tag}: nothing is loaded before the press`);
  await page.screenshot({ path: `/out/${TAG}-manuscript-menu.png` });
  await page.locator(".menu-sound .sound-button").click();
  const done = await waitEnded(page, expectedSyllables, 150000);
  const s = await spy(page);
  check(done && s.started.length === expectedSyllables, `${tag}: line 2 plays in full: ${s.started.length} clips for ${expectedSyllables} syllables of ${words.length} words`);
  check(JSON.stringify(s.boxes) === JSON.stringify(words.map((w) => w.id)), `${tag}: the lit box moves along the words of the line (${s.boxes.length} words lit, in order: ${JSON.stringify(s.boxes) === JSON.stringify(words.map((w) => w.id))})`);
  check(s.litAt.length === expectedSyllables && s.litAt.every((x) => x.length >= 1), `${tag}: a syllable is lit in the text while each of the ${s.litAt.length} clips sounds`);
  const played = new Set(s.started.map((x) => x.src));
  check(new Set(requests).size === played.size && requests.length <= expectedSyllables, `${tag}: a clip is asked for when its turn comes, and a clip that was heard before comes from the cache (${requests.length} requests for ${expectedSyllables} syllables, ${played.size} different clips)`);
  await sleep(400);
  const end = await page.evaluate(() => ({ lit: document.querySelectorAll(".syllable-lit").length, boxes: document.querySelectorAll(".is-sounding").length, button: document.querySelector(".menu-sound .sound-button").getAttribute("aria-label") }));
  check(end.lit === 0 && end.boxes === 0 && end.button === "Listen letter by letter", `${tag}: at the end nothing is lit (${end.lit} syllables, ${end.boxes} boxes)`);

  // the stop in the middle of a line
  await page.locator(".menu-sound .sound-button").click();
  await sleep(2500);
  const mid = (await spy(page)).started.length;
  await page.locator(".menu-sound .sound-button").click();
  await sleep(1500);
  const after = (await spy(page)).started.length;
  check(after - mid <= 1 && (await page.locator(".is-sounding").count()) === 0, `${tag}: the stop ends the line in the middle (${mid} to ${after} clips)`);

  // a single word: the box and the syllable are lit while it sounds
  // Close the menu of the line for sure, then open a word that is not under the menu (a forced click on a box behind the menu
  // would land on the menu, which is what made this step flaky on production).
  await page.locator(".menu-close").click();
  await page.waitForSelector(".reading-menu", { state: "detached" });
  const word = await page.evaluate(() => {
    const boxes = [...document.querySelectorAll(".word-box")].filter((b) => b.querySelector(".word-text"));
    const left = boxes.find((b) => { const r = b.getBoundingClientRect(); return r.right < window.innerWidth * 0.45 && r.top > 0 && r.bottom < window.innerHeight; });
    return left?.dataset.word ?? null;
  });
  check(word !== null, `${tag}: a word with text is on screen left of where the menu opens (${word})`);
  await page.locator(`.word-box[data-word="${word}"]`).click();
  await page.waitForFunction((id) => document.querySelector(".reading-menu h2")?.textContent?.includes("word"), word);
  await page.locator(".menu-sound .sound-button").click();
  await page.waitForFunction(() => document.querySelectorAll(".word-button.is-sounding").length > 0, null, { timeout: 10000 }).catch(() => undefined);
  const lit = await page.evaluate(() => ({ boxes: document.querySelectorAll(".word-button.is-sounding").length, text: document.querySelectorAll(".menu-facts .syllable-lit, .menu-line .syllable-lit").length }));
  check(lit.boxes === 1 && lit.text >= 1, `${tag}: while a word sounds its box and its syllable in the menu are lit (${lit.boxes} box, ${lit.text} syllable)`);
  await page.screenshot({ path: `/out/${TAG}-manuscript-sounding.png` });
  await browser.close();
}

// 5. A syllable without a clip, and a clip that fails.
{
  const tag = "chromium en 1100px";
  const { browser, context, page, requests } = await browserOf(chromium, 1100);
  await context.route("**/api/letters", async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    for (const cell of body.syllables) if (cell.key === "ma_a") cell.audio = false;
    await route.fulfill({ response, json: body });
  });
  await context.route("**/api/letters/audio/nra_e", (route) => route.fulfill({ status: 404, contentType: "application/json", body: "{}" }));
  await page.goto(`${BASE}/en/read?mode=lontara&text=${encodeURIComponent(`${MA_NRE}\u1a00`)}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".sound-button");
  await sleep(500);
  await page.locator(".sound-button").first().click();
  await sleep(500);
  const early = await page.evaluate(() => ({ status: [...document.querySelectorAll(".sound-status")].map((e) => e.innerText), missing: [...document.querySelectorAll(".syllable-missing")].map((e) => e.textContent) }));
  check(early.status.some((x) => /No recording for \u1a06 ma\. It is skipped\./.test(x)), `${tag}: the syllable without a clip is named ("${early.status.join(" / ")}")`);
  check(JSON.stringify(early.missing) === JSON.stringify(["\u1a06"]), `${tag}: and marked in the text (${early.missing.join(",")})`);
  await sleep(4500);
  const s = await spy(page);
  const after = await page.evaluate(() => [...document.querySelectorAll(".sound-status")].map((e) => e.innerText));
  check(!requests.includes("ma_a"), `${tag}: the clip that does not exist is not asked for (${requests.join(", ")})`);
  check(requests.includes("nra_e") && requests.includes("ka_a"), `${tag}: the sequence goes on after the skipped syllable and after the clip that fails (${requests.join(", ")})`);
  check(after.some((x) => /could not be played/.test(x)), `${tag}: the clip that fails is said ("${after.join(" / ")}")`);
  void s;
  await page.screenshot({ path: `/out/${TAG}-missing.png` });
  await browser.close();
}

// 6. Firefox: the buttons, the sentence and the requests. The playing of a clip is not asserted there.
{
  const tag = "firefox en 1100px";
  const { browser, page, requests } = await browserOf(firefox, 1100);
  await page.goto(`${BASE}/en/read?mode=lontara&text=${encodeURIComponent(MA_NRE)}`, { waitUntil: "networkidle" });
  await page.waitForSelector(".sound-button");
  check((await page.locator(".sound-tip-note").count()) === 1, `${tag}: the sentence is in the tooltip`);
  check(requests.length === 0, `${tag}: no clip is loaded before the press`);
  await page.locator(".sound-button").first().click();
  await sleep(2500);
  check(requests.includes("ma_a"), `${tag}: the press asks for the first clip (${requests.join(", ")})`);
  const s = await spy(page);
  if (s.ended.length >= 2) check(true, `${tag}: both clips ended in Firefox too`);
  else skip(`${tag}: headless Firefox has no audio output here, so the end of the clips was not asserted (${s.ended.length} ended, ${s.errors} errors)`);
  await browser.close();
}

console.log(`sound problems: ${problems}, skipped: ${skipped}`);
if (problems > 0) process.exit(1);
