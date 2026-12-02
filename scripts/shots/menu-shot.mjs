// Screenshots of the menu of one word of the manuscript (line 2, word 10 by default), in Indonesian and English: the menu as
// it opens, then with the tooltip of the tier icon of the Lontara and with the (i) of the readings. TAG goes in the file names.
import { chromium } from "playwright";
const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const TAG = process.env.TAG ?? "menu";
const LINE = Number(process.env.LINE ?? 2);
const WORD = Number(process.env.WORD ?? 10);
const browser = await chromium.launch();
for (const lang of ["id", "en"]) {
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  await page.goto(`${BASE}/${lang}/manuscript`, { waitUntil: "networkidle" });
  await page.locator(".viewer-toolbar [role='radio']").nth(1).click();
  await page.waitForSelector(".ms-list-line");
  await page.locator(".ms-list-line").nth(LINE - 1).locator(".word-list").nth(WORD - 1).click();
  await page.waitForSelector(".reading-menu .reading");
  const menu = page.locator(".reading-menu");
  await menu.screenshot({ path: `/out/${TAG}-${lang}.png` });
  await menu.locator("dt .tier-icon-button").first().hover();
  await menu.screenshot({ path: `/out/${TAG}-${lang}-tier.png` });
  const info = menu.locator("dt .info-tip-button");
  if ((await info.count()) > 0) {
    await info.first().hover();
    await menu.screenshot({ path: `/out/${TAG}-${lang}-order.png` });
  } else console.log(`${lang}: no (i) on the readings label for this word`);
  await menu.locator(".sound-button").first().hover();
  await menu.screenshot({ path: `/out/${TAG}-${lang}-sound.png` });
  console.log(`${lang}: done`);
  await page.close();
}
await browser.close();
