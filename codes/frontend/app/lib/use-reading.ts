import { useEffect, useState } from "react";
import { type ApiErrorCode, ApiError, type DecodeWord, type EncodeWord, type SearchWord, decodeText, encodeText, searchText } from "./api";
import type { Lang } from "~/i18n";
import type { Query } from "./reader";

export type ReadingState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "encoded"; words: EncodeWord[] }
  | { kind: "decoded"; words: DecodeWord[] }
  | { kind: "searched"; words: SearchWord[] }
  | { kind: "error"; code: ApiErrorCode };

/**
 * Asks the backend for the reading of the text in the URL. A new query cancels the one before. The state is
 * `loading` while the answer is on its way, so that the page can show a skeleton of the result.
 */
export function useReading(query: Query, lang: Lang): ReadingState {
  const [state, setState] = useState<ReadingState>({ kind: "idle" });
  const { mode, text } = query;

  useEffect(() => {
    if (!text.trim()) {
      setState({ kind: "idle" });
      return;
    }
    const controller = new AbortController();
    setState({ kind: "loading" });
    const run = async () => {
      try {
        if (mode === "search") {
          const { words } = await searchText(text, lang, controller.signal);
          setState({ kind: "searched", words });
        } else if (mode === "lontara") {
          const { words } = await decodeText(text, controller.signal);
          setState({ kind: "decoded", words });
        } else {
          const { words } = await encodeText(text, controller.signal);
          setState({ kind: "encoded", words });
        }
      } catch (error) {
        if (controller.signal.aborted) return;
        console.error("translation request failed", error);
        setState({ kind: "error", code: error instanceof ApiError ? error.code : "unknown" });
      }
    };
    void run();
    return () => controller.abort();
  }, [mode, text, lang]);

  return state;
}
