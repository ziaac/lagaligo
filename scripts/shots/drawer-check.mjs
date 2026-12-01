// Checks of scrolling while the menu (drawer) of a word is open: the manuscript still scrolls and pans, the drawer scrolls inside
// itself without moving the page, a click on empty space closes it, a click on another word shows that word. Chromium and
// Firefox, desktop and phone width. TAG goes in the file names. The last line counts the problems.
import { chromium, firefox } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "drawer";
let problems = 0;
let skipped = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const skip = (text) => { console.log(`skip ${text}`); skipped += 1; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// Firefox keeps a wheel gesture on its first target for a moment. A pause between targets is what a person does.
const PAUSE = 1700;

for (const [engine, launcher] of [["chromium", chromium], ["firefox", firefox]]) {
  const browser = await launcher.launch();
  for (const width of [1100, 390]) {
    const tag = `${engine} ${width}px`;
    const context = await browser.newContext({ viewport: { width, height: 800 } });
    const page = await context.newPage();
    await page.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
    const snap = () => page.evaluate(() => {
      const f = document.querySelector(".ms-frame");
      const m = document.querySelector(".reading-menu");
      return {
        y: Math.round(window.scrollY),
        frameTop: f ? Math.round(f.scrollTop) : -1,
        frameLeft: f ? Math.round(f.scrollLeft) : -1,
        menu: m ? Math.round(m.scrollTop) : -1,
        menuMax: m ? m.scrollHeight - m.clientHeight : -1,
        title: m?.querySelector("h2")?.textContent ?? "",
      };
    });
    if (width < 600) {
      // On a phone the viewer is a list. The drawer is a sheet at the bottom. The page behind it scrolls, the sheet scrolls itself.
      await page.locator(".ms-list .word-button, .ms-list button").nth(2).click();
      await page.waitForSelector(".reading-menu");
      await sleep(400);
      const open = await snap();
      check(open.menu === 0, `${tag}: the sheet opens at its top`);
      const box = await page.locator(".reading-menu").boundingBox();
      await page.mouse.move(box.x + box.width / 2, box.y + 60);
      await page.mouse.wheel(0, 120);
      await sleep(PAUSE);
      const a = await snap();
      check(a.menuMax <= 0 || a.menu > 0, `${tag}: the wheel scrolls the sheet (${open.menu} to ${a.menu} of ${a.menuMax})`);
      check(a.y === open.y, `${tag}: the page behind does not move when the sheet scrolls (${open.y} to ${a.y})`);
      await page.mouse.move(box.x + box.width / 2, 40);
      await page.mouse.wheel(0, 150);
      await sleep(PAUSE);
      const b = await snap();
      check(b.y > a.y, `${tag}: the page behind scrolls above the sheet (${a.y} to ${b.y})`);
      await page.screenshot({ path: `/out/${TAG}-${engine}-${width}.png` });
      await context.close();
      continue;
    }

    for (let i = 0; i < 3; i += 1) await page.locator(".zoom-controls .mode-option").nth(1).click();
    await page.waitForSelector(".word-box");
    await sleep(400);
    await page.locator(".word-box").nth(3).click();
    await page.waitForSelector(".reading-menu");
    await sleep(500);
    const open = await snap();
    check(open.menu === 0 && open.frameTop === 0, `${tag}: the menu is open at the start of the manuscript`);
    const drawer = await page.locator(".reading-menu").boundingBox();

    // 1. The wheel over the manuscript scrolls the manuscript, not the page behind it.
    await page.mouse.move(300, 450);
    await page.mouse.wheel(0, 240);
    await sleep(500);
    const w = await snap();
    // the manuscript behind the menu scrolls, and its indicator is not drawn in front of the menu
    const behind = await page.evaluate(() => ({ layer: document.querySelector(".sb-layer").classList.contains("is-visible"), tracks: [...document.querySelectorAll(".sb-track")].filter((t) => !t.hidden && getComputedStyle(t).visibility === "visible").length }));
    check(!behind.layer && behind.tracks === 0, `${tag}: the indicator of the manuscript behind the menu is not drawn (${behind.tracks} tracks visible)`);
    check(w.frameTop > 100 && w.y === open.y, `${tag}: the wheel over the manuscript scrolls it (frame ${open.frameTop} to ${w.frameTop}, page ${open.y} to ${w.y})`);

    // 2. A drag pans the manuscript while the menu is open, and the menu stays.
    await page.mouse.move(400, 500);
    await page.mouse.down();
    await page.mouse.move(250, 470, { steps: 8 });
    await page.mouse.up();
    await sleep(200);
    const d = await snap();
    check(d.frameLeft > w.frameLeft + 80, `${tag}: a drag pans the manuscript (left ${w.frameLeft} to ${d.frameLeft})`);
    check(d.title === open.title, `${tag}: a drag does not close or change the menu`);

    // 3. The wheel over the drawer scrolls the drawer and leaves the page and the manuscript alone.
    await sleep(PAUSE);
    await page.mouse.move(drawer.x + drawer.width / 2, drawer.y + 200);
    await page.mouse.wheel(0, 400);
    await sleep(600);
    const m = await snap();
    check(m.menuMax <= 0 || m.menu > 0, `${tag}: the wheel scrolls the drawer (${d.menu} to ${m.menu} of ${m.menuMax})`);
    const own = await page.evaluate(() => { const t = document.querySelector(".sb-y"); const m = document.querySelector(".reading-menu").getBoundingClientRect(); const r = t.getBoundingClientRect(); return { visible: !t.hidden && getComputedStyle(t).visibility === "visible", inside: r.left >= m.left && r.right <= m.right + 1 }; });
    check(m.menuMax <= 0 || (own.visible && own.inside), `${tag}: the drawer has its own indicator, inside it (${own.visible}, ${own.inside})`);
    check(m.y === d.y && m.frameTop === d.frameTop, `${tag}: the drawer does not hand its scroll to the page (page ${d.y} to ${m.y}, frame ${d.frameTop} to ${m.frameTop})`);
    await sleep(PAUSE);
    await page.mouse.wheel(0, 400);
    await sleep(600);
    const m2 = await snap();
    check(m2.y === m.y && m2.frameTop === m.frameTop, `${tag}: at the end of the drawer the page still does not move (${m2.y}, ${m2.frameTop})`);

    // 4. The keyboard: the focus is in the drawer, so the arrow keys scroll the drawer.
    await page.evaluate(() => { document.querySelector(".reading-menu").scrollTop = 0; });
    await page.locator(".menu-close").focus();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("PageDown");
    await sleep(500);
    const k = await snap();
    check(k.menuMax <= 0 || k.menu > 0, `${tag}: arrow and Page Down scroll the drawer (${k.menu} of ${k.menuMax})`);
    check(k.y === m2.y, `${tag}: and not the page behind it`);

    // 5. A click on another word shows that word, a click on empty space closes, Escape closes.
    const other = page.locator(".word-box").nth(8);
    await other.scrollIntoViewIfNeeded();
    const before = (await snap()).title;
    await other.click({ force: true });
    await sleep(500);
    const after = await snap();
    check(after.title !== "" && after.title !== before, `${tag}: a click on another word shows that word ("${before}" to "${after.title}")`);
    check(await page.evaluate(() => document.activeElement?.closest(".reading-menu") !== null), `${tag}: after a click on another word the focus is in the menu, so Escape works`);
    await page.screenshot({ path: `/out/${TAG}-${engine}-${width}-open.png` });
    await page.locator("h1").click();
    await sleep(400);
    check((await page.locator(".reading-menu").count()) === 0, `${tag}: a click on empty space closes the menu`);
    await page.locator(".word-box").nth(3).click({ force: true });
    await page.waitForSelector(".reading-menu");
    // the focus goes into the menu, so that Escape reaches it
    await page.waitForFunction(() => document.activeElement?.closest(".reading-menu") !== null);
    await page.keyboard.press("Escape");
    await sleep(300);
    check((await page.locator(".reading-menu").count()) === 0, `${tag}: Escape closes the menu`);
    await context.close();
  }
  await browser.close();
}
console.log(`drawer problems: ${problems}, skipped: ${skipped}`);
if (problems > 0) process.exit(1);
