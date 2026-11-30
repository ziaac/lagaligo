// Draws every line box and word box of the Page file over the Page image, at the size of the image, for a check by eye.
// It measures nothing: there are no true word boxes to compare with. Run inside the Playwright image (overlay-boxes.ps1).
import fs from "node:fs";
import { chromium } from "playwright";

const page = JSON.parse(fs.readFileSync("/page/page-001.json", "utf8"));
const image = fs.readFileSync(`/page/${page.image.file}`).toString("base64");
const { width, height } = page.image;
const type = page.image.file.endsWith(".png") ? "image/png" : "image/jpeg";

const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const box = ([x, y, w, h]) => `left:${x}px;top:${y}px;width:${w}px;height:${h}px`;

let parts = "";
let words = 0;
let splits = 0;
for (const line of page.lines) {
  parts += `<div class="line" style="${box(line.box)}"><span class="lnum">${esc(line.number)}</span></div>`;
  for (const word of line.words) {
    words += 1;
    const classes = ["word"];
    if (word.box_approximate) classes.push("approx");
    if (word.split) {
      classes.push("split");
      splits += 1;
    }
    if (word.legibility === "unreadable") classes.push("unreadable");
    parts += `<div class="${classes.join(" ")}" style="${box(word.box)}"><span class="wid">${esc(word.id)}</span></div>`;
  }
}

const html = `<!doctype html><html><head><style>
  body { margin: 0; }
  .page { position: relative; width: ${width}px; height: ${height}px; background: url(data:${type};base64,${image}) no-repeat; background-size: ${width}px ${height}px; }
  .line { position: absolute; border: 3px solid rgba(40, 120, 255, 0.85); box-sizing: border-box; }
  .lnum { position: absolute; left: -70px; top: 50%; transform: translateY(-50%); font: 700 34px sans-serif; color: #fff; background: rgba(40, 120, 255, 0.9); padding: 2px 10px; border-radius: 6px; }
  .word { position: absolute; border: 3px solid rgba(255, 90, 0, 0.9); box-sizing: border-box; }
  .word.approx { border-style: dashed; }
  .word.split { border-color: rgba(220, 0, 200, 0.95); border-width: 5px; }
  .word.unreadable { background: rgba(255, 0, 0, 0.15); }
  .wid { position: absolute; left: 2px; top: 2px; font: 600 15px sans-serif; color: #fff; background: rgba(0, 0, 0, 0.7); padding: 0 4px; border-radius: 3px; }
  .legend { position: absolute; left: 20px; top: 20px; font: 600 30px sans-serif; color: #fff; background: rgba(0, 0, 0, 0.75); padding: 12px 18px; border-radius: 8px; line-height: 1.5; }
</style></head><body><div class="page">${parts}
  <div class="legend">${esc(page.page_id)}: ${page.lines.length} lines, ${words} words<br>
  blue: line box. orange: word box (dashed = approximate). magenta: part of a split word (${splits})</div>
</div></body></html>`;

const browser = await chromium.launch();
const tab = await browser.newPage({ viewport: { width, height } });
await tab.setContent(html, { waitUntil: "load" });
await tab.screenshot({ path: "/out/overlay-boxes.png", clip: { x: 0, y: 0, width, height } });
// A copy at half size that is easier to open.
const small = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 0.5 });
await small.setContent(html, { waitUntil: "load" });
await small.screenshot({ path: "/out/overlay-boxes-half.jpg", type: "jpeg", quality: 82, clip: { x: 0, y: 0, width, height } });
await browser.close();
console.log(`overlay written: ${page.lines.length} lines, ${words} words, ${splits} split parts`);
