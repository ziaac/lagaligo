// Sends ONE test entry through the real feedback form (release check 10.4). It stores a row: the owner reads it in
// dbpg and deletes it. Run only on purpose, inside the Playwright image (submit-test-entry.ps1).
import { chromium } from "playwright";

const BASE = process.env.BASE ?? "http://host.docker.internal:3000";
const MESSAGE = process.env.TEST_MESSAGE ?? "TEST 10.4 - hapus";
const QUERY = "kind=line_reading&page=nbg188-part1-p001&line=l05&word=l05w08";

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
let request = null;
page.on("request", (r) => {
  if (r.url().endsWith("/api/feedback") && r.method() === "POST") request = JSON.parse(r.postData() ?? "{}");
});
let status = null;
page.on("response", (r) => {
  if (r.url().endsWith("/api/feedback")) status = r.status();
});
await page.goto(`${BASE}/en/feedback?${QUERY}`, { waitUntil: "networkidle" });
await page.waitForSelector(".context-chip");
await page.locator("textarea").fill(MESSAGE);
const sentAt = new Date();
await page.locator(".feedback-form button[type=submit]").click();
await page.waitForSelector("[role=status], [role=alert]", { timeout: 20000 });
const shown = await page.locator("[role=status], [role=alert]").first().innerText();
await browser.close();
console.log("sent at (UTC):", sentAt.toISOString());
console.log("answer status:", status);
console.log("page shows:", shown.replace(/\s+/g, " "));
console.log("request body:", JSON.stringify({ ...request, website: request?.website === "" ? "(empty honeypot)" : request?.website }));
if (status !== 201) process.exit(8);
