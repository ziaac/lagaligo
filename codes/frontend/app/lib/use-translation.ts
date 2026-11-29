import { useEffect, useState } from "react";
import { type ApiErrorCode, ApiError, type DecodeWord, type EncodeWord, decodeText, encodeText } from "./api";
import type { Query } from "./translate";

export type TranslationState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "encoded"; words: EncodeWord[] }
  | { kind: "decoded"; words: DecodeWord[] }
  | { kind: "error"; code: ApiErrorCode };

/**
 * Asks the backend for the reading of the text in the URL. A new query cancels the one before. The state is
 * `loading` while the answer is on its way, so that the page can show a skeleton of the result.
 */
export function useTranslation(query: Query): TranslationState {
  const [state, setState] = useState<TranslationState>({ kind: "idle" });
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
        if (mode === "lontara") {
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
  }, [mode, text]);

  return state;
}
