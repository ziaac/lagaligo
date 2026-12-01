import { useCallback } from "react";
import { player, usePlayerState } from "./audio-player";
import { singleSequence } from "./syllables";

export interface SyllableAudio {
  /** The key of the cell that sounds now (one cell, or a cell of a row that plays), or null. */
  playing: string | null;
  /** The key of the last clip that could not be played, or null. The page says so under the table. */
  failed: string | null;
  /** Plays the clip of one cell. It stops what plays. It is called from the press of a cell and from nowhere else. */
  play: (key: string) => void;
}

/** The cells of the table, over the one player of the app: a cell plays alone, a row plays its cells one after the other. */
export function useSyllableAudio(): SyllableAudio {
  const state = usePlayerState();
  const play = useCallback((key: string) => player.play(singleSequence(key, "")), []);
  const inTable = state.sequenceId?.startsWith("cell:") || state.sequenceId?.startsWith("row:");
  return { playing: state.status === "playing" && inTable ? (state.item?.group ?? null) : null, failed: state.failed?.key ?? null, play };
}
