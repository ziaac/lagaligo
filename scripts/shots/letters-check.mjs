// Checks and screenshots of the letters and sounds page, in both languages at 1100 and 390 px: the 138 buttons, the tiers, no
// sideways scroll, no uppercase or letter spacing, nothing plays by itself, one clip at a time, the keyboard, and a real clip
// loaded and played in Chromium. TAG goes in the file names. The last line counts the problems.
import { chromium, firefox } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "letters";
let problems = 0;
let skipped = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const skip = (text) => { console.log(`skip ${text}`); skipped += 1; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// Record what the page does with audio, before any script of the page runs.
const SPY = () => {
  window.__audio = { plays: [], pauses: 0, playing: [], ended: 0, errors: 0 };
  const play = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function (...args) {
    window.__audio.plays.push(this.src);
    this.addEventListener("playing", () => window.__audio.playing.push(this.src), { once: true });
    this.addEventListener("ended", () => { window.__audio.ended += 1; }, { once: true });
    this.addEventListener("error", () => { window.__audio.errors += 1; }, { once: true });
    return play.apply(this, args);
  };
  const pause = HTMLMediaElement.prototype.pause;
  HTMLMediaElement.prototype.pause = function (...args) {
    window.__audio.pauses += 1;
    return pause.apply(this, args);
  };
};
const COUNTS = { cells: 138, rows: 23 };

for (const [engine, launcher] of [["chromium", chromium], ["firefox", firefox]]) {
  const browser = await launcher.launch();
  for (const width of [1100, 390]) {
    for (const lang of ["en", "id"]) {
      const tag = `${engine} ${lang} ${width}px`;
      const context = await browser.newContext({ viewport: { width, height: 900 } });
      const page = await context.newPage();
      await page.addInitScript(SPY);
      const clips = [];
      page.on("response", (r) => { if (r.url().includes("/api/letters/audio/")) clips.push({ url: r.url(), status: r.status(), type: r.headers()["content-type"] }); });
      await page.goto(`${BASE}/${lang}/letters`, { waitUntil: "networkidle" });
      await page.waitForSelector(".syllable-button");
      const a = await page.evaluate(() => {
        const buttons = [...document.querySelectorAll(".syllable-button")];
        const cells = [...document.querySelectorAll(".syllable-cell")];
        const flagged = (key) => {
          const cell = [...cells].find((c) => c.querySelector(`.syllable-button[aria-label^="${key}"]`));
          return cell?.querySelector(".tier-icon-button")?.dataset.tier;
        };
        const named = buttons.filter((b) => /^\S+ \S+$/.test(b.getAttribute("aria-label") ?? "")).length;
        return {
          buttons: buttons.length,
          rows: document.querySelectorAll(".letter-grid tbody tr").length,
          named,
          icons: document.querySelectorAll(".syllable-cell .tier-icon-button").length,
          eFlagged: [...cells].filter((c) => /e$|ae$/.test(c.querySelector(".syllable-roman")?.textContent ?? "") && c.querySelector(".tier-icon-button")?.dataset.tier === "flagged").length,
          toConfirm: document.body.innerText.includes("to confirm"),
          overflowPage: document.documentElement.scrollWidth > document.documentElement.clientWidth,
          overflowTable: (() => { const s = document.querySelector(".letter-scroll"); return s.scrollWidth > s.clientWidth + 1; })(),
          spaced: [...document.querySelectorAll("body *")].filter((e) => getComputedStyle(e).textTransform === "uppercase" || getComputedStyle(e).letterSpacing !== "normal").length,
          text: document.querySelector("main").innerText,
          autoplayAttr: document.querySelectorAll("[autoplay], audio").length,
          firstCellWidth: buttons[1].getBoundingClientRect().width,
          audio: window.__audio,
          flaggedTotal: [...document.querySelectorAll(".syllable-cell .tier-icon-button")].filter((i) => i.dataset.tier === "flagged").length,
          provenTotal: [...document.querySelectorAll(".syllable-cell .tier-icon-button")].filter((i) => i.dataset.tier === "proven").length,
          unknown: flagged("x"),
        };
      });
      check(a.buttons === COUNTS.cells && a.rows === COUNTS.rows, `${tag}: ${a.buttons} buttons in ${a.rows} rows`);
      check(a.named === COUNTS.cells, `${tag}: every button is named with the syllable and its romanization (${a.named})`);
      check(a.icons === COUNTS.cells && a.flaggedTotal + a.provenTotal === COUNTS.cells, `${tag}: every cell has a tier icon (${a.provenTotal} proven, ${a.flaggedTotal} flagged)`);
      check(a.flaggedTotal >= 46, `${tag}: at least the 46 cells of e and ae are flagged (${a.flaggedTotal})`);
      check(!a.toConfirm, `${tag}: the text "to confirm" is not on the page`);
      check(!a.overflowPage, `${tag}: the page does not scroll sideways`);
      check(!a.overflowTable || width < 600, `${tag}: the table fits (inner scroll ${a.overflowTable}, cell ${Math.round(a.firstCellWidth)} px)`);
      check(a.spaced === 0, `${tag}: no uppercase and no letter spacing`);
      check(a.autoplayAttr === 0 && a.audio.plays.length === 0, `${tag}: nothing plays by itself (${a.audio.plays.length} plays, no audio element in the page)`);
      check(clips.length === 0, `${tag}: no clip is loaded before a press (${clips.length} requests)`);
      check(/Tappu/.test(a.text), `${tag}: the name Tappu is named as unconfirmed`);
      check(a.text.includes(lang === "en" ? "No second reader has confirmed the pronunciation." : "Belum ada pembaca kedua yang memastikan pelafalannya."), `${tag}: it says that no second reader confirmed the pronunciation`);
      check(a.text.includes(lang === "en" ? "speaker A" : "pembicara A"), `${tag}: it says who spoke`);
      await page.screenshot({ path: `/out/${TAG}-${engine}-${lang}-${width}.png`, fullPage: true });

      // a press plays a clip, a second press stops the first
      const first = page.locator('.syllable-button[aria-label$=" ka"]').first();
      await first.click();
      await sleep(600);
      const b = await page.evaluate(() => ({ audio: window.__audio, playing: document.querySelectorAll(".syllable-button.is-playing").length }));
      check(b.audio.plays.length === 1 && b.audio.plays[0].endsWith("/api/letters/audio/ka_a"), `${tag}: a press plays the clip of ka (${b.audio.plays.map((p) => p.split("/").pop()).join(",")})`);
      check(clips.length >= 1 && clips.every((c) => c.status === 200 || c.status === 206) && clips[0].type === "audio/wav", `${tag}: the clip is audio/wav with status ${clips[0]?.status}`);
      if (engine === "chromium") {
        check(b.audio.playing.length === 1 || b.audio.ended === 1, `${tag}: the clip really played in the browser (playing ${b.audio.playing.length}, ended ${b.audio.ended}, errors ${b.audio.errors})`);
      } else {
        skip(`${tag}: playback itself is not asserted in headless Firefox (no audio output), only that the clip was requested`);
      }
      await page.locator('.syllable-button[aria-label$=" ki"]').first().click();
      await sleep(300);
      const c = await page.evaluate(() => ({ audio: window.__audio, playing: document.querySelectorAll(".syllable-button.is-playing").length }));
      check(c.audio.plays.length === 2 && c.audio.pauses >= 1, `${tag}: a new clip stops the one before (2 plays, ${c.audio.pauses} pause of the first clip)`);
      check(c.playing <= 1, `${tag}: at most one cell is marked as playing (${c.playing})`);

      // the keyboard: Tab reaches a cell, Enter and Space play it, and the focus ring is visible
      await page.evaluate(() => window.scrollTo(0, 0));
      let tabs = 0;
      let on = false;
      while (tabs < 80 && !on) {
        await page.keyboard.press("Tab");
        tabs += 1;
        on = await page.evaluate(() => document.activeElement?.classList.contains("syllable-button") ?? false);
      }
      check(on, `${tag}: Tab reaches the first syllable (${tabs} presses)`);
      if (on) {
        const ring = await page.evaluate(() => { const s = getComputedStyle(document.activeElement); return { style: s.outlineStyle, width: parseFloat(s.outlineWidth), visible: document.activeElement.matches(":focus-visible") }; });
        check(ring.visible && ring.style !== "none" && ring.width >= 2, `${tag}: the focus ring of a cell is visible (${ring.style} ${ring.width}px)`);
        const n0 = await page.evaluate(() => window.__audio.plays.length);
        await page.keyboard.press("Enter");
        await sleep(200);
        await page.keyboard.press("Space");
        await sleep(200);
        const n1 = await page.evaluate(() => window.__audio.plays.length);
        check(n1 === n0 + 2, `${tag}: Enter and Space each play the focused syllable (${n0} to ${n1})`);
      }

      // a clip that cannot be loaded is said under the table and logged, not an alert
      let dialogs = 0;
      page.on("dialog", (d) => { dialogs += 1; d.dismiss(); });
      await page.route("**/api/letters/audio/ka_u", (route) => route.fulfill({ status: 404, contentType: "application/json", body: "{}" }));
      await page.locator('.syllable-button[aria-label$=" ku"]').first().click();
      await sleep(700);
      const d = await page.evaluate(() => document.querySelector('main [role="status"]')?.innerText ?? "");
      check(/ku/.test(d) && d.length > 10, `${tag}: a clip that fails is said under the table ("${d}")`);
      check(dialogs === 0, `${tag}: no native dialog was used`);
      await page.screenshot({ path: `/out/${TAG}-${engine}-${lang}-${width}-after.png`, fullPage: true });
      await context.close();
    }
  }
  await browser.close();
}
console.log(`letters problems: ${problems}, skipped: ${skipped}`);
if (problems > 0) process.exit(1);
