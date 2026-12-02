import type { Lang } from "~/i18n";
import { CONTACT_MAX_CHARS, MAX_CONTEXT_WORDS, MESSAGE_MAX_CHARS, MESSAGE_MIN_CHARS } from "./limits";

export const FEEDBACK_KINDS = ["reading", "line_reading", "translation", "suggestion", "other"] as const;
export type FeedbackKind = (typeof FEEDBACK_KINDS)[number];

/** The place on the demo page that an entry refers to. Only ids, never text. */
export type FeedbackContext = { page_id: string; line_id?: string; word_ids: string[] };

const PAGE_ID = /^[a-z0-9-]{1,40}$/;
const LINE_ID = /^[a-z0-9-]{1,20}$/;
const WORD_ID = /^[a-z0-9-]{1,24}$/;

export function isFeedbackKind(value: unknown): value is FeedbackKind {
  return typeof value === "string" && (FEEDBACK_KINDS as readonly string[]).includes(value);
}

/**
 * Reads the kind and the context from the URL. Only ids and the kind are read: free text, a contact or any other
 * parameter in the URL is ignored, so no personal data travels in a link.
 */
export function parseFeedbackQuery(params: URLSearchParams): { kind?: FeedbackKind; context?: FeedbackContext } {
  const kindParam = params.get("kind");
  const kind = isFeedbackKind(kindParam) ? kindParam : undefined;
  const page = params.get("page");
  if (!page || !PAGE_ID.test(page)) {
    return { kind };
  }
  const line = params.get("line");
  const line_id = line && LINE_ID.test(line) ? line : undefined;
  const words = line_id ? params.getAll("word").filter((w) => WORD_ID.test(w)) : [];
  const word_ids = [...new Set(words)].slice(0, MAX_CONTEXT_WORDS);
  return { kind, context: { page_id: page, line_id, word_ids } };
}

/** The link to the Feedback page with a context. Used by the viewer menu. */
export function feedbackHref(lang: Lang, context: FeedbackContext | undefined, kind?: FeedbackKind): string {
  const params = new URLSearchParams();
  if (kind) params.set("kind", kind);
  if (context) {
    params.set("page", context.page_id);
    if (context.line_id) params.set("line", context.line_id);
    for (const word of context.word_ids) params.append("word", word);
  }
  const query = params.toString();
  return `/${lang}/feedback${query ? `?${query}` : ""}`;
}

export type FeedbackForm = {
  kind: FeedbackKind;
  message: string;
  contact: string;
  lang: Lang;
  context?: FeedbackContext;
  /** The honeypot. Real users never fill it. */
  website: string;
};

export type FeedbackRequest = {
  kind: FeedbackKind;
  message: string;
  contact?: string;
  lang: Lang;
  context?: { page_id: string; line_id?: string; word_ids: string[] };
  website: string;
};

/** The body of POST /api/feedback. An empty contact is not sent. */
export function buildFeedbackRequest(form: FeedbackForm): FeedbackRequest {
  const contact = form.contact.trim();
  return {
    kind: form.kind,
    message: form.message.replace(/\r\n/g, "\n").trim(),
    ...(contact ? { contact } : {}),
    lang: form.lang,
    ...(form.context ? { context: { page_id: form.context.page_id, ...(form.context.line_id ? { line_id: form.context.line_id } : {}), word_ids: form.context.word_ids } } : {}),
    website: form.website,
  };
}

export type FieldProblem = "message_too_short" | "message_too_long" | "invalid_message" | "invalid_contact";

/** The same checks as the backend, so a reader sees the problem before an attempt is used. */
export function checkForm(form: FeedbackForm): FieldProblem | undefined {
  const message = form.message.replace(/\r\n/g, "\n").trim();
  const count = [...message].length;
  if (count < MESSAGE_MIN_CHARS) return "message_too_short";
  if (count > MESSAGE_MAX_CHARS) return "message_too_long";
  // Control characters other than a line break cannot be stored.
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u0009\u000B-\u001F\u007F-\u009F]/.test(message)) return "invalid_message";
  const contact = form.contact.trim();
  // eslint-disable-next-line no-control-regex
  if ([...contact].length > CONTACT_MAX_CHARS || /[\u0000-\u001F\u007F-\u009F]/.test(contact)) return "invalid_contact";
  return undefined;
}

export const FEEDBACK_ERROR_CODES = [
  "message_too_short",
  "message_too_long",
  "invalid_message",
  "invalid_contact",
  "invalid_context",
  "invalid_kind",
  "rate_limited",
  "not_saved",
  "input_too_large",
  "network",
  "unknown",
] as const;
export type FeedbackErrorCode = (typeof FEEDBACK_ERROR_CODES)[number];

export type SendResult = { kind: "received" } | { kind: "error"; code: FeedbackErrorCode; retryAfterSeconds?: number };

/** Sends an entry and turns every answer of the backend into a result. Nothing is swallowed. */
export async function sendFeedback(body: FeedbackRequest, signal?: AbortSignal): Promise<SendResult> {
  let response: Response;
  try {
    response = await fetch("/api/feedback", {
      method: "POST",
      headers: { "content-type": "application/json", accept: "application/json" },
      body: JSON.stringify(body),
      signal,
    });
  } catch (error) {
    console.error("feedback could not be sent", error);
    return { kind: "error", code: "network" };
  }
  if (response.status === 201) {
    return { kind: "received" };
  }
  let code: string | undefined;
  let retry: number | undefined;
  try {
    const answer = (await response.json()) as { error?: { code?: string; retry_after_seconds?: number } };
    code = answer.error?.code;
    retry = answer.error?.retry_after_seconds;
  } catch {
    console.error("feedback answer is not JSON", response.status);
  }
  if (response.status === 429) return { kind: "error", code: "rate_limited", retryAfterSeconds: retry ?? 3600 };
  if (response.status === 413) return { kind: "error", code: "input_too_large" };
  if (response.status === 503) return { kind: "error", code: "not_saved" };
  const known = (FEEDBACK_ERROR_CODES as readonly string[]).includes(code ?? "") ? (code as FeedbackErrorCode) : "unknown";
  if (known === "unknown") console.error("feedback answer not understood", response.status, code);
  return { kind: "error", code: known };
}

/** The stored page as returned by GET /api/manuscript/pages/{id}/text (only the fields the form needs). */
export type PageText = {
  page_id: string;
  lines: { id: string; number: number; words: { id: string; lontara: string | null; edition_latin?: string; split?: "start" | "end" }[] }[];
};

/** `pageNumber` is the number of the page in the volume, read from its id (`...-p047` is page 47), when the id has one. */
export type ContextSummary = { pageNumber?: number; lineNumber?: number; words: { id: string; lontara: string | null; edition_latin?: string }[] };

/** The number of a page of the volume from its id, or undefined when the id has none. */
export function pageNumberOf(pageId: string): number | undefined {
  const match = /-p(\d{1,4})$/.exec(pageId);
  return match ? Number(match[1]) : undefined;
}

/** A readable summary of a context, or undefined when an id is not on the page. */
export function describeContext(page: PageText, context: FeedbackContext): ContextSummary | undefined {
  if (context.page_id !== page.page_id) return undefined;
  const pageNumber = pageNumberOf(page.page_id);
  if (!context.line_id) return context.word_ids.length ? undefined : { ...(pageNumber !== undefined ? { pageNumber } : {}), words: [] };
  const line = page.lines.find((l) => l.id === context.line_id);
  if (!line) return undefined;
  const words = context.word_ids.map((id) => line.words.find((w) => w.id === id));
  if (words.some((w) => !w)) return undefined;
  return {
    ...(pageNumber !== undefined ? { pageNumber } : {}),
    lineNumber: line.number,
    words: words.map((w) => ({ id: w!.id, lontara: w!.lontara, edition_latin: w!.edition_latin })),
  };
}
