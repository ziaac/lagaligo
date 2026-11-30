import en from "./en.json";
import id from "./id.json";

export const LANGS = ["en", "id"] as const;
export type Lang = (typeof LANGS)[number];
export const DEFAULT_LANG: Lang = "en";

export type MessageKey = keyof typeof en;

const catalogs: Record<Lang, Record<string, string>> = { en, id };

export function isLang(value: unknown): value is Lang {
  return typeof value === "string" && (LANGS as readonly string[]).includes(value);
}

/** Look up a message. A missing key is a bug (the parity test prevents it), so it throws. */
export function t(lang: Lang, key: MessageKey, params: Record<string, string | number> = {}): string {
  const template = catalogs[lang][key];
  if (template === undefined) {
    throw new Error(`Missing translation key "${key}" for language "${lang}"`);
  }
  return template.replace(/\{(\w+)\}/g, (_, name: string) => String(params[name] ?? `{${name}}`));
}

/** Remembered language comes from the cookie only. Without it the default is English. */
export function resolveLanguage(cookieHeader: string | null | undefined): Lang {
  const match = /(?:^|;\s*)lang=([^;]+)/.exec(cookieHeader ?? "");
  const value = match ? decodeURIComponent(match[1]) : undefined;
  return isLang(value) ? value : DEFAULT_LANG;
}

/** How long the language choice is remembered, in seconds (365 days). The Privacy page states this value. */
export const LANG_COOKIE_MAX_AGE = 365 * 24 * 60 * 60;

export function langCookie(lang: Lang): string {
  return `lang=${lang}; Path=/; Max-Age=${LANG_COOKIE_MAX_AGE}; SameSite=Lax`;
}

/** Same page in another language. Keeps the rest of the path, the query string and the hash. */
export function switchPath(pathname: string, search: string, target: Lang, hash = ""): string {
  const parts = pathname.split("/");
  // parts[0] is "" because the path starts with "/"
  if (isLang(parts[1])) {
    parts[1] = target;
  } else {
    parts.splice(1, 0, target);
  }
  return `${parts.join("/") || `/${target}`}${search}${hash}`;
}