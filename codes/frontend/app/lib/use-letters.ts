import { useEffect, useState } from "react";
import { ApiError, type ApiErrorCode, type LettersData, fetchLetters } from "./api";

export type LettersState = { kind: "loading" } | { kind: "ready"; data: LettersData } | { kind: "error"; code: ApiErrorCode };

/** Asks the backend for the syllables once. The state is `loading` until the answer comes, so that the page shows a skeleton. */
export function useLetters(): LettersState {
  const [state, setState] = useState<LettersState>({ kind: "loading" });
  useEffect(() => {
    const controller = new AbortController();
    fetchLetters(controller.signal).then(
      (data) => setState({ kind: "ready", data }),
      (error: unknown) => {
        if (controller.signal.aborted) return;
        console.error("the letters could not be loaded", error);
        setState({ kind: "error", code: error instanceof ApiError ? error.code : "unknown" });
      },
    );
    return () => controller.abort();
  }, []);
  return state;
}
