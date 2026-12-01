import { useSyncExternalStore } from "react";
import { letterAudioUrl } from "./api";
import { MISSING_PAUSE_MS, type PlayItem, type Sequence } from "./syllables";

export interface PlayerState {
  /** The sequence that plays or played last, or null. */
  sequenceId: string | null;
  status: "idle" | "playing";
  /** The syllable that sounds (or whose pause runs) now. Null when nothing plays. */
  item: PlayItem | null;
  /** The syllables of the last sequence that have no clip. They stay, so that the page can mark them. */
  missing: PlayItem[];
  /** The last clip that could not be loaded or played. */
  failed: PlayItem | null;
}

const IDLE: PlayerState = { sequenceId: null, status: "idle", item: null, missing: [], failed: null };

/**
 * The one place that plays clips. It owns a single audio element, so only one clip sounds at a time, and a new sequence stops
 * the one that plays. A clip is loaded when its turn comes, not before. Nothing starts by itself: `play` is called from the
 * press of a button and from nowhere else. A syllable without a clip is skipped with a pause and reported. A clip that
 * cannot be loaded or played is logged with its cause, reported, and the sequence goes on.
 */
export class SyllablePlayer {
  private state: PlayerState = IDLE;
  private listeners = new Set<() => void>();
  private audio: HTMLAudioElement | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;
  /** Counts the sequences. A late event of a sequence that was stopped sees another number and does nothing. */
  private run = 0;

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  getState = (): PlayerState => this.state;

  private set(patch: Partial<PlayerState>) {
    this.state = { ...this.state, ...patch };
    for (const listener of this.listeners) listener();
  }

  private element(): HTMLAudioElement {
    if (!this.audio) {
      this.audio = new Audio();
      this.audio.preload = "none";
    }
    return this.audio;
  }

  /** Starts a sequence. The one that plays is stopped first. */
  play(sequence: Sequence): void {
    this.halt();
    const run = ++this.run;
    for (const missing of sequence.missing) console.warn("a syllable has no clip and is skipped", missing.text, missing.reason);
    this.set({ sequenceId: sequence.id, status: "playing", item: null, missing: sequence.missing, failed: null });
    this.step(sequence, 0, run);
  }

  /** Stops what plays. The syllables without a clip stay reported until the next sequence. */
  stop(): void {
    this.halt();
    this.run += 1;
    this.set({ status: "idle", item: null });
  }

  private halt() {
    clearTimeout(this.timer);
    this.audio?.pause();
  }

  private later(sequence: Sequence, next: number, run: number, pause: number) {
    this.timer = setTimeout(() => this.step(sequence, next, run), pause);
  }

  private step(sequence: Sequence, i: number, run: number) {
    if (run !== this.run) return;
    if (i >= sequence.items.length) {
      this.set({ status: "idle", item: null });
      return;
    }
    const item = sequence.items[i];
    this.set({ item });
    if (item.key === null) {
      this.later(sequence, i + 1, run, item.pauseAfter);
      return;
    }
    const failed = (cause: unknown) => {
      if (run !== this.run) return;
      console.error("the clip could not be played", item.key, cause);
      this.set({ failed: item });
      this.later(sequence, i + 1, run, Math.max(item.pauseAfter, MISSING_PAUSE_MS));
    };
    const audio = this.element();
    audio.onended = () => {
      if (run === this.run) this.later(sequence, i + 1, run, item.pauseAfter);
    };
    audio.onerror = () => failed(audio.error);
    audio.src = letterAudioUrl(item.key);
    audio.play().catch((error: unknown) => {
      // A newer sequence interrupts this one. That is not a failure of this clip.
      if (error instanceof DOMException && error.name === "AbortError") return;
      failed(error);
    });
  }
}

/** The player of the whole app. */
export const player = new SyllablePlayer();

export function usePlayerState(): PlayerState {
  return useSyncExternalStore(player.subscribe, player.getState, () => IDLE);
}

/** The place of the syllable that sounds in a group (a word, a cell), or -1. A page only re-renders when this number changes. */
export function useSounding(group: string): number {
  return useSyncExternalStore(
    player.subscribe,
    () => {
      const s = player.getState();
      return s.status === "playing" && s.item?.group === group ? s.item.index : -1;
    },
    () => -1,
  );
}

/** The places of the syllables of a group that have no clip, as "1,3", or "" when none. Primitive, so that it is stable. */
export function useMissing(group: string): string {
  return useSyncExternalStore(
    player.subscribe,
    () =>
      player
        .getState()
        .missing.filter((m) => m.group === group)
        .map((m) => m.index)
        .join(","),
    () => "",
  );
}
