// Renders an SVG to a PNG with the fonts of the Playwright image. Used for the architecture diagram.
// Usage (inside the image): node render-svg.mjs /in/architecture.svg /out/architecture.png 1600
import fs from "node:fs";
import { chromium } from "playwright";

const [, , input, output, widthArg] = process.argv;
const svg = fs.readFileSync(input, "utf8");
const match = svg.match(/viewBox="0 0 (\d+) (\d+)"/);
if (!match) throw new Error("the SVG has no viewBox");
const [width, height] = [Number(match[1]), Number(match[2])];
const scale = Number(widthArg ?? width) / width;

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale });
await page.setContent(`<html><body style="margin:0;background:#14111a">${svg}</body></html>`);
await page.screenshot({ path: output, clip: { x: 0, y: 0, width, height } });
await browser.close();
console.log("wrote", output);
