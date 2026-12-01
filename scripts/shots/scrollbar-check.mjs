// Checks and screenshots of the thin scroll indicator and of the viewer that pans by dragging. Chromium and Firefox, desktop and
// phone width, dark and light colour scheme, and reduced motion. A step that cannot run in a browser says why and is counted as
// skipped, never as passed. TAG goes in the file names. The last line counts the problems.
import { chromium, firefox } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "scrollbar";
let problems = 0;
let skipped = 0;
const check = (ok, text) => { console.log(`${ok ? "ok  " : "FAIL"} ${text}`); if (!ok) problems += 1; };
const skip = (text) => { console.log(`skip ${text}`); skipped += 1; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const state = (page) => page.evaluate(() => {
  const layer = document.querySelector(".sb-layer");
  const visible = (el) => { const s = getComputedStyle(el); return !el.hidden && s.visibility === "visible" && parseFloat(s.opacity) > 0.5; };
  const y = document.querySelector(".sb-y");
  const x = document.querySelector(".sb-x");
  const bar = document.querySelector(".sb-y .sb-bar");
  const cs = bar ? getComputedStyle(bar) : null;
  const box = y && !y.hidden ? y.getBoundingClientRect() : null;
  return {
    layerVisible: layer.classList.contains("is-visible"),
    yVisible: visible(y),
    xVisible: visible(x),
    barWidth: cs ? parseFloat(cs.width) : 0,
    barRadius: cs ? parseFloat(cs.borderTopLeftRadius) : 0,
    barColor: cs ? cs.backgroundColor : "",
    trackWidth: box ? box.width : 0,
    trackOpacity: parseFloat(getComputedStyle(y).opacity),
    transition: getComputedStyle(y).transitionDuration,
  };
});
const gutter = (page, selector) => page.evaluate((sel) => {
  if (sel === "html") return window.innerWidth - document.documentElement.clientWidth;
  const el = document.querySelector(sel);
  return el ? el.offsetWidth - el.clientWidth - (parseFloat(getComputedStyle(el).borderLeftWidth) + parseFloat(getComputedStyle(el).borderRightWidth)) : -1;
}, selector);

for (const [engine, launcher] of [["chromium", chromium], ["firefox", firefox]]) {
  const browser = await launcher.launch();
  for (const width of [1100, 390]) {
    for (const scheme of ["dark", "light"]) {
      const tag = `${engine} ${width}px ${scheme}`;
      const file = `${TAG}-${engine}-${width}-${scheme}`;
      const context = await browser.newContext({ viewport: { width, height: 800 }, colorScheme: scheme, hasTouch: width < 600, isMobile: width < 600 });
      const page = await context.newPage();
      // 1. The page. A long page has no native scrollbar, and the thin indicator shows on scroll and fades.
      await page.goto(`${BASE}/en/disclaimer`, { waitUntil: "networkidle" });
      check((await gutter(page, "html")) === 0, `${tag}: the page has no native scrollbar (gutter ${await gutter(page, "html")} px)`);
      const long = await page.evaluate(() => document.documentElement.scrollHeight > window.innerHeight + 200);
      check(long, `${tag}: the test page is longer than the window`);
      await page.mouse.move(width / 2, 300);
      await page.mouse.wheel(0, 400);
      await sleep(250);
      const during = await state(page);
      check(during.yVisible && during.layerVisible, `${tag}: the indicator shows while the page scrolls`);
      check(Math.abs(during.barWidth - 4) < 0.6, `${tag}: the bar is 4 px (${during.barWidth})`);
      check(during.barRadius >= 2, `${tag}: the bar has rounded corners (${during.barRadius} px)`);
      check(during.barColor !== "rgba(0, 0, 0, 0)" && during.barColor !== "", `${tag}: the bar has a muted colour (${during.barColor})`);
      await page.screenshot({ path: `/out/${file}-page-scrolling.png` });
      await sleep(2000);
      const after = await state(page);
      check(!after.yVisible && !after.layerVisible, `${tag}: the indicator fades away when nothing moves`);
      // 2. The indicator comes back when the mouse is over the page (a mouse only).
      if (width >= 600) {
        await page.mouse.move(width / 2 + 5, 320);
        await page.mouse.move(width / 2 + 9, 330);
        await sleep(250);
        check((await state(page)).yVisible, `${tag}: the indicator shows when the mouse is over the page`);
        // 3. Dragging the indicator scrolls the page.
        const thumb = await page.evaluate(() => { const r = document.querySelector(".sb-y .sb-thumb").getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
        const before = await page.evaluate(() => window.scrollY);
        await page.mouse.move(thumb.x, thumb.y);
        await page.mouse.down();
        await page.mouse.move(thumb.x, thumb.y + 120, { steps: 6 });
        await page.mouse.up();
        const moved = await page.evaluate(() => window.scrollY);
        check(moved > before + 100, `${tag}: dragging the indicator scrolls the page (${before} to ${moved})`);
        await sleep(2000);
      }
      // 4. Keyboard: arrow, Page Down and Space still scroll the page, and focus stays visible.
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.mouse.click(5, 5);
      let y0 = await page.evaluate(() => window.scrollY);
      for (const key of ["ArrowDown", "PageDown", "Space"]) {
        await page.keyboard.press(key);
        await sleep(350);
        const y1 = await page.evaluate(() => window.scrollY);
        check(y1 > y0, `${tag}: ${key} scrolls the page (${y0} to ${y1})`);
        y0 = y1;
      }
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.keyboard.press("Tab");
      const focus = await page.evaluate(() => { const el = document.activeElement; const s = getComputedStyle(el); return { name: el.tagName, outline: s.outlineStyle, width: parseFloat(s.outlineWidth), visible: el.matches(":focus-visible") }; });
      check(focus.visible && focus.outline !== "none" && focus.width >= 2, `${tag}: keyboard focus stays visible (${focus.name}, outline ${focus.outline} ${focus.width}px)`);
      // 5. Touch scroll (Chromium only: a real swipe needs the protocol of the browser).
      if (width < 600) {
        if (engine === "chromium") {
          await page.evaluate(() => window.scrollTo(0, 0));
          const client = await context.newCDPSession(page);
          // A finger moves up the screen: touch start, a few touch moves, touch end.
          const touch = (type, y) => client.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x: 200, y }] });
          await touch("touchStart", 600);
          for (let y = 600; y >= 300; y -= 30) { await touch("touchMove", y); await sleep(16); }
          await touch("touchEnd", 300);
          await sleep(600);
          const ty = await page.evaluate(() => window.scrollY);
          check(ty > 100, `${tag}: a swipe scrolls the page (${ty} px)`);
          check((await state(page)).yVisible, `${tag}: the indicator shows after a swipe`);
        } else {
          skip(`${tag}: a swipe cannot be sent to Firefox from this tool, so touch scrolling was not checked there`);
        }
      }
      await page.close();

      // 6. The viewer: no native scrollbar, a hand that grabs, a drag that pans, the wheel and the keyboard.
      const viewer = await context.newPage();
      await viewer.goto(`${BASE}/en/manuscript`, { waitUntil: "networkidle" });
      const hasFrame = (await viewer.locator(".ms-frame").count()) > 0;
      if (!hasFrame) {
        skip(`${tag}: the viewer shows a list at this width, so there is no frame to drag`);
      } else {
        for (let i = 0; i < 3; i += 1) await viewer.locator(".zoom-controls .mode-option").nth(1).click();
        await viewer.waitForSelector(".word-box");
        await sleep(400);
        check((await gutter(viewer, ".ms-frame")) === 0, `${tag}: the viewer has no native scrollbar (gutter ${await gutter(viewer, ".ms-frame")} px)`);
        const cursor = await viewer.evaluate(() => getComputedStyle(document.querySelector(".ms-frame")).cursor);
        check(cursor === "grab", `${tag}: the viewer shows a hand (${cursor})`);
        const frame = await viewer.locator(".ms-frame").boundingBox();
        const start = { x: frame.x + frame.width / 2, y: frame.y + 60 };
        const pos0 = await viewer.evaluate(() => { const f = document.querySelector(".ms-frame"); return { left: f.scrollLeft, top: f.scrollTop, maxLeft: f.scrollWidth - f.clientWidth, maxTop: f.scrollHeight - f.clientHeight }; });
        check(pos0.maxLeft > 50, `${tag}: the zoomed page is wider than the frame (${pos0.maxLeft} px)`);
        await viewer.mouse.move(start.x, start.y);
        await viewer.mouse.down();
        await viewer.mouse.move(start.x - 150, start.y - 40, { steps: 8 });
        const grabbing = await viewer.evaluate(() => getComputedStyle(document.querySelector(".ms-frame")).cursor);
        check(grabbing === "grabbing", `${tag}: the hand closes while dragging (${grabbing})`);
        await viewer.screenshot({ path: `/out/${file}-viewer-drag.png` });
        await viewer.mouse.up();
        const pos1 = await viewer.evaluate(() => { const f = document.querySelector(".ms-frame"); return { left: f.scrollLeft, top: f.scrollTop }; });
        check(pos1.left > pos0.left + 100, `${tag}: dragging pans the page to the left edge of the image (${pos0.left} to ${pos1.left})`);
        check((await viewer.locator(".reading-menu").count()) === 0, `${tag}: a drag that ends on a word does not open it`);
        // a click still selects a word
        await viewer.locator(".word-box").first().scrollIntoViewIfNeeded();
        await viewer.locator(".word-box").first().click();
        await viewer.waitForSelector(".reading-menu", { timeout: 15000 });
        check(true, `${tag}: a click on a word still opens its menu`);
        // Escape closes the menu only when the focus is inside it, so wait until the menu has taken the focus.
        await viewer.waitForFunction(() => document.activeElement?.closest(".reading-menu") !== null);
        await viewer.keyboard.press("Escape");
        await viewer.waitForSelector(".reading-menu", { state: "detached" });
        // the wheel and the keyboard
        const frame2 = await viewer.locator(".ms-frame").boundingBox();
        await viewer.mouse.move(frame2.x + frame2.width / 2, frame2.y + 80);
        const wheel0 = await viewer.evaluate(() => document.querySelector(".ms-frame").scrollTop);
        await viewer.mouse.wheel(0, 200);
        await sleep(300);
        const wheel1 = await viewer.evaluate(() => document.querySelector(".ms-frame").scrollTop);
        check(wheel1 > wheel0, `${tag}: the mouse wheel scrolls the viewer (${wheel0} to ${wheel1})`);
        const shown = await state(viewer);
        check(shown.yVisible || shown.xVisible, `${tag}: the thin indicator shows at the edge of the viewer`);
        const where = await viewer.evaluate(() => { const r = document.querySelector(".sb-y").getBoundingClientRect(); const f = document.querySelector(".ms-frame").getBoundingClientRect(); return { right: Math.round(f.right - r.right), inside: r.left >= f.left && r.right <= f.right }; });
        check(where.inside, `${tag}: the indicator of the viewer sits inside its frame, ${where.right} px from the edge`);
        await viewer.screenshot({ path: `/out/${file}-viewer-scrolling.png` });
        await viewer.evaluate(() => document.querySelector(".ms-frame").focus());
        const kb0 = await viewer.evaluate(() => document.querySelector(".ms-frame").scrollTop);
        for (const key of ["ArrowDown", "PageDown", "Space"]) await viewer.keyboard.press(key);
        await sleep(400);
        const kb1 = await viewer.evaluate(() => document.querySelector(".ms-frame").scrollTop);
        check(kb1 > kb0, `${tag}: arrow, Page Down and Space scroll the viewer (${kb0} to ${kb1})`);
        const ring = await viewer.evaluate(() => { const f = document.querySelector(".ms-frame"); f.blur(); return null; });
        void ring;
        await viewer.keyboard.press("Tab");
        let tabs = 0;
        let onFrame = false;
        while (tabs < 40 && !onFrame) {
          await viewer.keyboard.press("Tab");
          tabs += 1;
          onFrame = await viewer.evaluate(() => document.activeElement?.classList.contains("ms-frame") ?? false);
        }
        if (onFrame) {
          const outline = await viewer.evaluate(() => { const s = getComputedStyle(document.activeElement); return { style: s.outlineStyle, width: parseFloat(s.outlineWidth) }; });
          check(outline.style !== "none" && outline.width >= 2, `${tag}: the keyboard focus ring of the viewer is visible (${outline.style} ${outline.width}px)`);
        } else {
          check(false, `${tag}: the viewer frame can be reached with Tab`);
        }
      }
      // 7. The reading menu scrolls without a native scrollbar and has the indicator.
      if (hasFrame) {
        const menu = await viewer.evaluate(() => document.querySelector(".reading-menu") !== null);
        if (!menu) {
          await viewer.locator(".word-box").first().click();
          await viewer.waitForSelector(".reading-menu", { timeout: 15000 });
        }
        const g = await gutter(viewer, ".reading-menu");
        check(g === 0, `${tag}: the reading menu has no native scrollbar (gutter ${g} px)`);
        await viewer.screenshot({ path: `/out/${file}-menu.png` });
      }
      await viewer.close();
      await context.close();
    }
  }
  // 8. Reduced motion: the indicator appears and goes without a fade.
  const context = await browser.newContext({ viewport: { width: 1100, height: 800 }, reducedMotion: "reduce" });
  const page = await context.newPage();
  await page.goto(`${BASE}/en/disclaimer`, { waitUntil: "networkidle" });
  const motion = await page.evaluate(() => getComputedStyle(document.querySelector(".sb-y")).transitionDuration);
  check(/^0s(, 0s)*$/.test(motion), `${engine}: with reduced motion the indicator has no transition (${motion})`);
  await page.mouse.move(500, 300);
  await page.mouse.wheel(0, 400);
  await sleep(200);
  check((await state(page)).yVisible, `${engine}: with reduced motion the indicator still shows`);
  await sleep(1500);
  const gone = await state(page);
  check(!gone.yVisible && gone.trackOpacity === 0, `${engine}: with reduced motion it is gone at once, with no half-faded state (opacity ${gone.trackOpacity})`);
  const normal = await browser.newContext({ viewport: { width: 1100, height: 800 } });
  const p2 = await normal.newPage();
  await p2.goto(`${BASE}/en/disclaimer`, { waitUntil: "networkidle" });
  const fade = await p2.evaluate(() => getComputedStyle(document.querySelector(".sb-y")).transitionDuration);
  check(/0\.3s/.test(fade), `${engine}: without reduced motion the indicator fades (${fade})`);
  await context.close();
  await normal.close();
  await browser.close();
}
console.log(`scrollbar problems: ${problems}, skipped: ${skipped}`);
if (problems > 0) process.exit(1);
