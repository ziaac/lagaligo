import { useCallback, useEffect, useRef, useState } from "react";
import { letterAudioUrl } from "./api";

export interface SyllableAudio {
  /** The key of the clip that plays now, or null. */
  playing: string | null;
  /** The key of the last clip that could not be played, or null. The page says so under the table. */
  failed: string | null;
  /** Starts the clip of a key. It stops the one that plays. It is called from a press and from nowhere else. */
  play: (key: string) => void;
}

/**
 * The one place that plays a clip. It owns a single audio element, so a new clip always stops the one before it, and a
 * second press on the same cell plays it again from the start. Nothing here starts by itself: `play` is only called from the
 * press of a cell. A clip that cannot be loaded or played is logged with its cause and shown under the table.
 */
export function useSyllableAudio(): SyllableAudio {
  const element = useRef<HTMLAudioElement | null>(null);
  const [playing, setPlaying] = useState<string | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const play = useCallback((key: string) => {
    if (!element.current) {
      const audio = new Audio();
      audio.preload = "none";
      audio.addEventListener("ended", () => setPlaying(null));
      audio.addEventListener("error", () => {
        console.error("the clip could not be loaded", audio.currentSrc, audio.error);
        setPlaying(null);
        setFailed(audio.dataset.key ?? null);
      });
      element.current = audio;
    }
    const audio = element.current;
    audio.pause();
    audio.dataset.key = key;
    audio.src = letterAudioUrl(key);
    audio.currentTime = 0;
    setFailed(null);
    setPlaying(key);
    audio.play().catch((error: unknown) => {
      // A newer press interrupts this one. That is not a failure of this clip.
      if (audio.dataset.key !== key || (error instanceof DOMException && error.name === "AbortError")) return;
      console.error("the clip could not be played", key, error);
      setPlaying(null);
      setFailed(key);
    });
  }, []);
  useEffect(
    () => () => {
      element.current?.pause();
    },
    [],
  );
  return { playing, failed, play };
}
