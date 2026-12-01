import type { CSSProperties, KeyboardEvent } from "react";
import { SoundingText } from "~/components/SoundingText";
import { WordMarker, useMarkerTip } from "~/components/WordMarker";
import { useT } from "~/i18n/context";
import { useSounding } from "~/lib/audio-player";
import { tierKey } from "~/lib/reasons";
import { isMark, type ViewerLine, type ViewerWord } from "~/lib/viewer";

type Props = {
  word: ViewerWord;
  line: ViewerLine;
  index: number;
  /** "box": placed on the image. "list": a large target in the list view. */
  variant: "box" | "list";
  style?: CSSProperties;
  showText: boolean;
  focusable: boolean;
  selected: boolean;
  onOpen: (word: ViewerWord) => void;
  onKeyDown: (event: KeyboardEvent<HTMLButtonElement>, word: ViewerWord) => void;
};

export const wordDomId = (variant: "box" | "list", id: string) => `${variant}-${id}`;

/** One word of the page: its text on its box, its marker, and a button that opens the menu. Used by both views. */
export function WordButton({ word, line, index, variant, style, showText, focusable, selected, onOpen, onKeyDown }: Props) {
  const t = useT();
  const tip = useMarkerTip();
  // A syllable of this word sounds: the box is lit, and so is the syllable in its text.
  const sounding = useSounding(word.id);
  const reading = word.reading;
  const name = isMark(word)
    ? t("viewer.mark.name", { line: line.number, n: index + 1 })
    : reading
      ? t("viewer.word.name", { line: line.number, n: index + 1, tier: t(tierKey(reading.marker_tier)), reason: t(`viewer.reason.${reading.marker_reason}`) })
      : t("viewer.word.name_plain", { line: line.number, n: index + 1 });
  const classes = ["word-button", `word-${variant}`];
  if (word.box_approximate) classes.push("is-approximate");
  if (selected) classes.push("is-selected");
  if (word.split) classes.push(`is-split-${word.split}`);
  if (sounding >= 0) classes.push("is-sounding");
  return (
    <button
      type="button"
      id={wordDomId(variant, word.id)}
      className={classes.join(" ")}
      style={style}
      tabIndex={focusable ? 0 : -1}
      aria-label={name}
      aria-pressed={selected}
      data-word={word.id}
      onClick={() => onOpen(word)}
      onKeyDown={(event) => onKeyDown(event, word)}
    >
      {showText && word.lontara ? <SoundingText group={word.id} text={word.lontara} className="word-text lontara" /> : null}
      {reading ? <WordMarker tier={reading.marker_tier} /> : null}
      {reading ? (
        <span className="word-tip" aria-hidden="true">
          {tip(reading.marker_tier, reading.marker_reason)}
        </span>
      ) : null}
    </button>
  );
}
