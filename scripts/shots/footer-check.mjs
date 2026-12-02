import { chromium } from "playwright";
const browser = await chromium.launch();
for (const width of [1100, 390]) {
  const page = await browser.newPage({ viewport: { width, height: 800 } });
  await page.goto("http://host.docker.internal:3000/id/letters", { waitUntil: "networkidle" });
  const m = await page.evaluate(() => {
    const ul = document.querySelector(".footer-links").getBoundingClientRect();
    const items = [...document.querySelectorAll(".footer-links li")].map((li) => li.getBoundingClientRect());
    const left = Math.min(...items.map((r) => r.left)) - ul.left;
    const right = ul.right - Math.max(...items.map((r) => r.right));
    return { left: Math.round(left), right: Math.round(right) };
  });
  console.log(`${width}px: free space left ${m.left} px, right ${m.right} px`);
  await page.locator("footer").screenshot({ path: `/out/footer-${width}.png` });
  await page.close();
}
await browser.close();
