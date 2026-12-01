/** The state of the Lontara reader page lives in the URL: ?mode=latin|lontara&text=... so that a link can be shared. */

export type Mode = "latin" | "lontara";

/** Limits of the API. The backend enforces them. The page shows them. */
export const MAX_WORDS = 32;
export const MAX_CHARS = 2048;

export interface Query {
  mode: Mode;
  text: string;
}

export function parseQuery(params: URLSearchParams): Query {
  return { mode: params.get("mode") === "lontara" ? "lontara" : "latin", text: params.get("text") ?? "" };
}

export function buildQuery(query: Query): URLSearchParams {
  const params = new URLSearchParams();
  params.set("mode", query.mode);
  if (query.text.trim()) params.set("text", query.text);
  return params;
}

/** Whether the text contains Lontara letters (the Buginese block U+1A00 to U+1A1F). */
export function hasLontara(text: string): boolean {
  return /[\u1A00-\u1A1F]/.test(text);
}

/** The direction that the text suggests, or null when the text is empty or the current direction fits. */
export function suggestedMode(query: Query): Mode | null {
  if (!query.text.trim()) return null;
  const lontara = hasLontara(query.text);
  if (lontara && query.mode === "latin") return "lontara";
  if (!lontara && query.mode === "lontara") return "latin";
  return null;
}

/** Share as a percent with one decimal, for example 0.8054 gives 80.5. */
export function percent(share: number): string {
  return (Math.round(share * 1000) / 10).toFixed(1);
}
