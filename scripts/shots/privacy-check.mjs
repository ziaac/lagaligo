// Checks that the Privacy page matches the feedback form as it really runs on a server.
// The request of the form is caught in the browser and answered with a fake 201, so nothing is stored.
// Run inside the Playwright image (see scripts/shots/privacy-check.ps1). BASE is the address of the app.
import fs from "node:fs";
import { chromium } from "playwright";

const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const en = JSON.parse(fs.readFileSync("/i18n/en.json", "utf8"));
const sql = fs.readFileSync("/migrations/0003_feedback.sql", "utf8");
const table = /CREATE TABLE IF NOT EXISTS feedback \(([\s\S]*?)\n\);/.exec(sql)[1];
const columns = table
  .split("\n")
  .map((line) => /^\s*([a-z_]+)\s/.exec(line)?.[1])
  .filter((name) => name && name !== "id");

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
let problems = 0;

// 1. What the Privacy page lists.
await page.goto(`${BASE}/en/privacy`, { waitUntil: "networkidle" });
const listed = await page.locator(".doc-section").first().locator("li").allInnerTexts();
const expectedListed = ["kind", "message", "contact", "lang", "page_id", "line_id", "word_ids", "created_at"].map((f) => en[`privacy.field.${f}`]);
console.log("privacy page lists:", listed.length, "items");
if (JSON.stringify(listed) !== JSON.stringify(expectedListed)) {
  problems += 1;
  console.log("privacy list differs:", JSON.stringify(listed));
}

// 2. What the form really sends.
let body = null;
await page.route("**/api/feedback", async (route) => {
  body = JSON.parse(route.request().postData() ?? "{}");
  await route.fulfill({ status: 201, contentType: "application/json", body: JSON.stringify({ status: "received" }) });
});
await page.goto(`${BASE}/en/feedback?kind=line_reading&page=nbg188-part1-p001&line=l05&word=l05w08`, { waitUntil: "networkidle" });
await page.waitForSelector(".context-chip");
const visible = await page.evaluate(() =>
  [...document.querySelectorAll(".feedback-form input, .feedback-form textarea")]
    .filter((el) => !el.closest("[aria-hidden=true]"))
    .map((el) => el.tagName.toLowerCase() + (el.getAttribute("type") ? `[${el.getAttribute("type")}]` : "")),
);
console.log("visible fields:", JSON.stringify(visible), "+ kind buttons:", await page.locator(".kind-switch [role=radio]").count());
await page.locator("textarea").fill("Privacy check of the form. Not stored: the request is answered in the browser.");
await page.locator(".feedback-form input[type=text]:not([name=website])").fill("contact check");
await page.locator(".feedback-form button[type=submit]").click();
await page.waitForSelector("[role=status]", { timeout: 15000 });
const sent = Object.keys(body).flatMap((key) => (key === "context" ? Object.keys(body.context) : [key]));
console.log("request keys:", JSON.stringify(sent));
const stored = [...sent.filter((k) => k !== "website"), "created_at"].sort();
console.log("table columns:", JSON.stringify([...columns].sort()));
if (JSON.stringify(stored) !== JSON.stringify([...columns].sort())) {
  problems += 1;
  console.log("the form sends other fields than the table stores");
}
if (body.website !== "") {
  problems += 1;
  console.log("the honeypot was not empty");
}
await browser.close();
console.log("privacy problems:", problems);
if (problems > 0) process.exit(5);
