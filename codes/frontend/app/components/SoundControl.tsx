import { useId, useState } from "react";
import { useT } from "~/i18n/context";
import { player, usePlayerState } from "~/lib/audio-player";
import { cachedIndex, loadIndex, usePreloadIndex } from "~/lib/letters-index";
import { type LettersIndex, type Part, buildSequence, syllableName } from "~/lib/syllables";

/**
 * The small speaker button of Lontara text: it sounds the syllables of the parts one after the other, from the clips of the
 * syllables, and is a stop button while it plays. The tooltip says what it does. Under it, one small line when a syllable has
 * no clip (it is skipped and named), when a clip could not be played, or when the recordings could not be loaded.
 * `id` names the sequence, so that only the button that started it shows the stop.
 */
export function SoundControl({ id, parts, label, pause }: { id: string; parts: Part[]; label?: string; pause?: number }) {
  const t = useT();
  const tipId = useId();
  const state = usePlayerState();
  const [unavailable, setUnavailable] = useState(false);
  usePreloadIndex();
  const mine = state.sequenceId === id;
  const active = mine && state.status === "playing";
  const name = active ? t("sound.stop") : (label ?? t("sound.listen"));
  const start = (index: LettersIndex) => player.play(buildSequence(id, parts, index, pause === undefined ? {} : { wordPause: pause }));
  const press = () => {
    if (active) {
      player.stop();
      return;
    }
    setUnavailable(false);
    const ready = cachedIndex();
    if (ready) {
      start(ready);
      return;
    }
    loadIndex().then(start, (error: unknown) => {
      console.error("the syllable table could not be loaded", error);
      setUnavailable(true);
    });
  };
  const missing = mine ? state.missing : [];
  return (
    <span className="sound-control">
      <span className="info-tip">
        <button type="button" className={active ? "sound-button is-playing" : "sound-button"} aria-label={name} aria-describedby={tipId} aria-pressed={active} onClick={press}>
          {active ? (
            <span className="sound-icon sound-icon-stop" aria-hidden="true" />
          ) : (
            <svg className="sound-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
              <path d="M4 9h4l5-4v14l-5-4H4z" fill="currentColor" />
              <path d="M16 8.5a5 5 0 0 1 0 7M18.5 6a8.5 8.5 0 0 1 0 12" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />
            </svg>
          )}
        </button>
        <span role="tooltip" id={tipId} className="info-tip-body">
          {name}
        </span>
      </span>
      {missing.length > 0 ? (
        <span className="sound-status t-detail" role="status">
          {t("sound.missing", { list: missing.map(syllableName).join(", ") })}
        </span>
      ) : null}
      {mine && state.failed ? (
        <span className="sound-status t-detail" role="status">
          {t("letters.clip.failed", { name: syllableName(state.failed) })}
        </span>
      ) : null}
      {unavailable ? (
        <span className="sound-status t-detail" role="status">
          {t("sound.unavailable")}
        </span>
      ) : null}
    </span>
  );
}

/** The one sentence about what the sound is. It is shown once on a page, near the first play button. */
export function SoundNote() {
  const t = useT();
  return (
    <p className="notice notice-fixed sound-note" role="note">
      {t("sound.note")}
    </p>
  );
}
