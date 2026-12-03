import { useEffect, useState } from "react";
import type { English, VersesFile } from "./verses";

/** Provenance of the demo page, as the Page file states it (GET /api/manuscript). */
export type PageSource = {
  manuscript: string;
  holder: string;
  folio: string;
  url: string;
  rights: string;
  retrieved_on: string;
};

export type Transcription = {
  status: "model_draft" | "edition_aligned" | "reader_reviewed";
  produced_by: string;
  produced_on: string;
  reviewed_by: string | null;
  reviewed_on: string | null;
  method?: string;
};

export type TextSource = { citation: string; url: string; licence: string };

export type PageSummary = {
  page_id: string;
  line_count: number;
  word_count: number;
  mark_count: number;
  source: PageSource;
  transcription: Transcription;
  text_source?: TextSource;
};

/** One page of the volume as the index lists it. A page without text has its scan and the reason, and nothing else. */
export type VolumeEntry = {
  n: number;
  page_id: string;
  status: "ok" | "no_text" | "invalid";
  checked: boolean;
  image_url?: string;
  image?: { width: number; height: number };
  reason?: string;
  text_source?: TextSource;
};
/** `page` is the first page with text: the page that the Disclaimer and the line box of the reader describe. */
export type IndexState = { kind: "loading" } | { kind: "ok"; page: PageSummary; pages: VolumeEntry[] } | { kind: "unavailable"; code: string };

function isEntry(value: unknown): value is VolumeEntry {
  const entry = value as VolumeEntry | undefined;
  return typeof entry?.n === "number" && typeof entry.page_id === "string" && ["ok", "no_text", "invalid"].includes(entry.status);
}

/** The pages of an index answer, in order, and its first page with text. Null when the answer is not an index. */
export function readIndex(body: { pages?: unknown[] }): { page: PageSummary; pages: VolumeEntry[] } | null {
  const pages = body.pages;
  if (!Array.isArray(pages) || pages.length === 0 || !pages.every(isEntry)) return null;
  const page = pages.find((p) => (p as VolumeEntry).status === "ok");
  return isPageSummary(page) ? { page, pages: pages as VolumeEntry[] } : null;
}

function isPageSummary(value: unknown): value is PageSummary {
  const page = value as PageSummary | undefined;
  return typeof page?.page_id === "string" && typeof page.source?.holder === "string" && typeof page.transcription?.status === "string";
}

export type PageTextState<T> = { kind: "idle" } | { kind: "loading" } | { kind: "ok"; page: T } | { kind: "unavailable"; code: string };

/** Reads the stored text of a page (no Engine reading). Nothing is fetched without a page id. */
export function usePageText<T extends { page_id: string }>(pageId: string | undefined): PageTextState<T> {
  const [state, setState] = useState<PageTextState<T>>(pageId ? { kind: "loading" } : { kind: "idle" });
  useEffect(() => {
    if (!pageId) {
      setState({ kind: "idle" });
      return;
    }
    setState({ kind: "loading" });
    const controller = new AbortController();
    fetch(`/api/manuscript/pages/${encodeURIComponent(pageId)}/text`, { signal: controller.signal, headers: { accept: "application/json" } })
      .then(async (response) => {
        const body = (await response.json()) as { page?: T; error?: { code?: string } };
        if (response.ok && typeof body.page?.page_id === "string") {
          setState({ kind: "ok", page: body.page });
        } else {
          setState({ kind: "unavailable", code: body.error?.code ?? `http_${response.status}` });
        }
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        console.error("page text could not be read", error);
        setState({ kind: "unavailable", code: "backend_unreachable" });
      });
    return () => controller.abort();
  }, [pageId]);
  return state;
}

/** Reads the demo page summary. The page is unavailable when the backend says so or answers something else. */
export function useManuscriptIndex(): IndexState {
  const [state, setState] = useState<IndexState>({ kind: "loading" });
  useEffect(() => {
    const controller = new AbortController();
    fetch("/api/manuscript", { signal: controller.signal, headers: { accept: "application/json" } })
      .then(async (response) => {
        const body = (await response.json()) as { pages?: unknown[]; error?: { code?: string } };
        const read = response.ok ? readIndex(body) : null;
        if (read) {
          setState({ kind: "ok", ...read });
        } else {
          setState({ kind: "unavailable", code: body.error?.code ?? `http_${response.status}` });
        }
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        console.error("manuscript index could not be read", error);
        setState({ kind: "unavailable", code: "backend_unreachable" });
      });
    return () => controller.abort();
  }, []);
  return state;
}

export type VersesState = { kind: "idle" } | { kind: "loading" } | { kind: "ok"; page: VersesFile } | { kind: "unavailable"; code: string };

/** Reads the verses of the edition for a page. A failure is logged and reported as `unavailable`, never as no verses. */
export function useVerses(pageId: string | undefined): VersesState {
  const [state, setState] = useState<VersesState>(pageId ? { kind: "loading" } : { kind: "idle" });
  useEffect(() => {
    if (!pageId) {
      setState({ kind: "idle" });
      return;
    }
    setState({ kind: "loading" });
    const controller = new AbortController();
    fetch(`/api/manuscript/pages/${encodeURIComponent(pageId)}/verses`, { signal: controller.signal, headers: { accept: "application/json" } })
      .then(async (response) => {
        const body = (await response.json()) as { verses?: VersesFile; english?: English | null; error?: { code?: string } };
        if (response.ok && body.verses && Array.isArray(body.verses.verses)) {
          setState({ kind: "ok", page: { ...body.verses, english: body.english ?? null } });
        } else {
          console.error("the verses are not available", body.error?.code ?? `http_${response.status}`);
          setState({ kind: "unavailable", code: body.error?.code ?? `http_${response.status}` });
        }
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        console.error("the verses could not be read", error);
        setState({ kind: "unavailable", code: "backend_unreachable" });
      });
    return () => controller.abort();
  }, [pageId]);
  return state;
}