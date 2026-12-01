import { useEffect } from "react";
import { fetchLetters } from "./api";
import { type LettersIndex, buildIndex } from "./syllables";

let cached: LettersIndex | null = null;
let pending: Promise<LettersIndex> | null = null;

/** The letter table as an index, when it has been loaded. Null before that. */
export function cachedIndex(): LettersIndex | null {
  return cached;
}

/** Gives the table that a page has loaded already, so that the buttons of the page find it ready without a second request. */
export function seedIndex(index: LettersIndex): void {
  cached = index;
}

/** Loads the letter table once. A failure is not kept, so that the next press tries again. */
export function loadIndex(): Promise<LettersIndex> {
  if (cached) return Promise.resolve(cached);
  pending ??= fetchLetters()
    .then((data) => {
      cached = buildIndex(data);
      return cached;
    })
    .finally(() => {
      pending = null;
    });
  return pending;
}

/** Loads the table when a button that plays is on the page, so that the press itself finds it ready (a browser lets a clip
 * start only inside the press). It plays nothing. */
export function usePreloadIndex(): void {
  useEffect(() => {
    loadIndex().catch((error: unknown) => console.error("the syllable table could not be loaded", error));
  }, []);
}
