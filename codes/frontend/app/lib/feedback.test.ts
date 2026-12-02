import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { FeedbackForm } from "~/components/FeedbackForm";
import { LANGS, t, type MessageKey } from "~/i18n";
import { LangProvider } from "~/i18n/context";
import {
  FEEDBACK_ERROR_CODES,
  FEEDBACK_KINDS,
  buildFeedbackRequest,
  checkForm,
  describeContext,
  pageNumberOf,
  feedbackHref,
  parseFeedbackQuery,
  sendFeedback,
  type FeedbackForm as Form,
  type PageText,
} from "./feedback";
import { CONTACT_MAX_CHARS, FEEDBACK_FIELDS, MAX_CONTEXT_WORDS, MESSAGE_MAX_CHARS, MESSAGE_MIN_CHARS } from "./limits";

const SOURCES = process.env.SOURCES_DIR ?? "/sources";
function source(path: string): string {
  const full = join(SOURCES, path);
  if (!existsSync(full)) throw new Error(`source file ${path} is not mounted at ${full}`);
  return readFileSync(full, "utf8");
}

const form = (over: Partial<Form> = {}): Form => ({
  kind: "reading",
  message: "The second word reads differently.",
  contact: "",
  lang: "en",
  website: "",
  ...over,
});

describe("parseFeedbackQuery", () => {
  it("reads the kind and the ids of the context", () => {
    const query = parseFeedbackQuery(new URLSearchParams("kind=line_reading&page=nbg188-part1-p001&line=l05&word=l05w08&word=l05w07"));
    expect(query).toEqual({ kind: "line_reading", context: { page_id: "nbg188-part1-p001", line_id: "l05", word_ids: ["l05w08", "l05w07"] } });
  });

  it("ignores free text, a contact and every other parameter", () => {
    const query = parseFeedbackQuery(new URLSearchParams("message=hello&contact=me%40example.org&name=x&page=p1"));
    expect(query).toEqual({ kind: undefined, context: { page_id: "p1", line_id: undefined, word_ids: [] } });
    expect(JSON.stringify(query)).not.toMatch(/hello|example|name/);
  });

  it("drops ids that do not have the form of an id, and words without a line", () => {
    expect(parseFeedbackQuery(new URLSearchParams("page=Bad Page")).context).toBeUndefined();
    expect(parseFeedbackQuery(new URLSearchParams("page=p1&word=w1")).context?.word_ids).toEqual([]);
    expect(parseFeedbackQuery(new URLSearchParams("page=p1&line=l1&word=<script>&word=w1&word=w1")).context?.word_ids).toEqual(["w1"]);
    expect(parseFeedbackQuery(new URLSearchParams("kind=praise")).kind).toBeUndefined();
  });

  it("keeps at most the number of words the backend accepts", () => {
    const params = new URLSearchParams("page=p1&line=l1");
    for (let i = 0; i < 40; i++) params.append("word", `w${i}`);
    expect(parseFeedbackQuery(params).context?.word_ids).toHaveLength(MAX_CONTEXT_WORDS);
  });
});

describe("feedbackHref", () => {
  it("puts only the kind and ids in the URL, in the language of the page", () => {
    const href = feedbackHref("id", { page_id: "p1", line_id: "l2", word_ids: ["w3", "w4"] }, "line_reading");
    expect(href).toBe("/id/feedback?kind=line_reading&page=p1&line=l2&word=w3&word=w4");
    expect(parseFeedbackQuery(new URL(href, "http://x").searchParams)).toEqual({
      kind: "line_reading",
      context: { page_id: "p1", line_id: "l2", word_ids: ["w3", "w4"] },
    });
    expect(feedbackHref("en", undefined)).toBe("/en/feedback");
  });
});

describe("buildFeedbackRequest", () => {
  it("sends exactly the fields that the feedback table stores, and the honeypot", () => {
    const body = buildFeedbackRequest(form({ contact: " me ", context: { page_id: "p1", line_id: "l1", word_ids: ["w1"] } }));
    const sent = Object.keys(body).flatMap((key) => (key === "context" ? Object.keys(body.context ?? {}) : [key]));
    // created_at is set by the database. The honeypot is checked and never stored.
    expect([...sent.filter((k) => k !== "website"), "created_at"].sort()).toEqual([...FEEDBACK_FIELDS].sort());
    expect(sent).toContain("website");
    expect(body.contact).toBe("me");
  });

  it("leaves out an empty contact and an absent context", () => {
    const body = buildFeedbackRequest(form({ contact: "   " }));
    expect(body).not.toHaveProperty("contact");
    expect(body).not.toHaveProperty("context");
  });

  it("trims the text and keeps line breaks", () => {
    expect(buildFeedbackRequest(form({ message: "  first line\r\nsecond line  " })).message).toBe("first line\nsecond line");
  });
});

describe("checkForm", () => {
  it("applies the limits of the backend", () => {
    expect(checkForm(form({ message: "x".repeat(MESSAGE_MIN_CHARS - 1) }))).toBe("message_too_short");
    expect(checkForm(form({ message: `   ${"x".repeat(MESSAGE_MIN_CHARS)}   ` }))).toBeUndefined();
    expect(checkForm(form({ message: "x".repeat(MESSAGE_MAX_CHARS + 1) }))).toBe("message_too_long");
    expect(checkForm(form({ message: "a bell \u0007 inside the text" }))).toBe("invalid_message");
    expect(checkForm(form({ message: "two\nlines are fine here" }))).toBeUndefined();
    expect(checkForm(form({ contact: "c".repeat(CONTACT_MAX_CHARS + 1) }))).toBe("invalid_contact");
    expect(checkForm(form({ contact: "a\tb" }))).toBe("invalid_contact");
  });

  it("uses the same numbers as the backend", () => {
    const rust = source("codes/backend/src/feedback.rs");
    expect(rust).toContain(`pub const MESSAGE_MIN_CHARS: usize = ${MESSAGE_MIN_CHARS};`);
    expect(rust).toContain(`pub const MESSAGE_MAX_CHARS: usize = ${MESSAGE_MAX_CHARS};`);
    expect(rust).toContain(`pub const CONTACT_MAX_CHARS: usize = ${CONTACT_MAX_CHARS};`);
    expect(rust).toContain(`pub const MAX_CONTEXT_WORDS: usize = ${MAX_CONTEXT_WORDS};`);
    expect(rust).toContain(`pub const KINDS: [&str; ${FEEDBACK_KINDS.length}] = [${FEEDBACK_KINDS.map((k) => `"${k}"`).join(", ")}];`);
  });
});

describe("sendFeedback", () => {
  afterEach(() => vi.unstubAllGlobals());
  const answer = (status: number, body?: unknown) =>
    vi.stubGlobal("fetch", async () => new Response(body === undefined ? null : JSON.stringify(body), { status, headers: { "content-type": "application/json" } }));
  const body = buildFeedbackRequest(form());

  it("turns every answer into a result", async () => {
    answer(201, { status: "received" });
    expect(await sendFeedback(body)).toEqual({ kind: "received" });
    answer(400, { error: { code: "invalid_context" } });
    expect(await sendFeedback(body)).toEqual({ kind: "error", code: "invalid_context" });
    answer(429, { error: { code: "rate_limited", retry_after_seconds: 1234 } });
    expect(await sendFeedback(body)).toEqual({ kind: "error", code: "rate_limited", retryAfterSeconds: 1234 });
    answer(503, { error: { code: "feedback_not_saved" } });
    expect(await sendFeedback(body)).toEqual({ kind: "error", code: "not_saved" });
    answer(413, { error: { code: "input_too_large" } });
    expect(await sendFeedback(body)).toEqual({ kind: "error", code: "input_too_large" });
    answer(400, { error: { code: "invalid_lang" } });
    expect(await sendFeedback(body)).toEqual({ kind: "error", code: "unknown" });
    vi.stubGlobal("fetch", async () => {
      throw new TypeError("offline");
    });
    expect(await sendFeedback(body)).toEqual({ kind: "error", code: "network" });
  });

  it("sends a JSON POST and nothing in the URL", async () => {
    const calls: { url: string; init: RequestInit }[] = [];
    vi.stubGlobal("fetch", async (url: string, init: RequestInit) => {
      calls.push({ url, init });
      return new Response(JSON.stringify({ status: "received" }), { status: 201 });
    });
    await sendFeedback(buildFeedbackRequest(form({ contact: "me" })));
    expect(calls[0].url).toBe("/api/feedback");
    expect(calls[0].init.method).toBe("POST");
    expect(JSON.parse(String(calls[0].init.body)).contact).toBe("me");
  });
});

describe("describeContext", () => {
  const page: PageText = {
    page_id: "p1",
    lines: [{ id: "l1", number: 4, words: [{ id: "w1", lontara: "\u1a00", edition_latin: "ka" }, { id: "w2", lontara: null }] }],
  };
  it("gives the line number and the text of the words", () => {
    expect(describeContext(page, { page_id: "p1", line_id: "l1", word_ids: ["w1"] })).toEqual({
      lineNumber: 4,
      words: [{ id: "w1", lontara: "\u1a00", edition_latin: "ka" }],
    });
    expect(describeContext(page, { page_id: "p1", word_ids: [] })).toEqual({ words: [] });
    // a page of the volume carries its number in its id, and the chip names the page and the line
    const volumePage = { ...page, page_id: "nbg188-part1-p047" };
    expect(describeContext(volumePage, { page_id: "nbg188-part1-p047", line_id: "l1", word_ids: ["w1"] })).toMatchObject({ pageNumber: 47, lineNumber: 4 });
    expect(describeContext(volumePage, { page_id: "nbg188-part1-p047", word_ids: [] })).toEqual({ pageNumber: 47, words: [] });
    expect(pageNumberOf("p1")).toBeUndefined();
    expect(pageNumberOf("nbg188-part1-p184")).toBe(184);
  });
  it("gives nothing for an id that is not on the page", () => {
    expect(describeContext(page, { page_id: "p2", word_ids: [] })).toBeUndefined();
    expect(describeContext(page, { page_id: "p1", line_id: "l9", word_ids: [] })).toBeUndefined();
    expect(describeContext(page, { page_id: "p1", line_id: "l1", word_ids: ["w9"] })).toBeUndefined();
  });
});

describe("FeedbackForm", () => {
  const html = (lang: "en" | "id") =>
    renderToStaticMarkup(
      createElement(LangProvider, { value: lang }, createElement(FeedbackForm, { initialKind: "reading", contextState: { kind: "none" } })),
    );

  it("hides the honeypot from sight, keyboard and screen readers", () => {
    const markup = html("en");
    const honeypot = /<div class="hp-field" aria-hidden="true">[\s\S]*?<\/div>/.exec(markup)?.[0] ?? "";
    expect(honeypot).toContain('name="website"');
    expect(honeypot).toContain('tabindex="-1"');
  });

  it("requires no name and no email, and offers every kind", () => {
    const markup = html("id");
    expect(markup).not.toMatch(/required/);
    expect(markup).not.toMatch(/type="email"/);
    for (const kind of FEEDBACK_KINDS) expect(markup).toContain(t("id", `feedback.kind.${kind}` as MessageKey));
  });

  it("has a message for every error in both languages", () => {
    for (const lang of LANGS) {
      for (const code of FEEDBACK_ERROR_CODES) {
        expect(t(lang, `feedback.error.${code}` as MessageKey).length, `${lang} ${code}`).toBeGreaterThan(10);
      }
    }
  });
});
