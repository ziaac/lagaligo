import { LontaraText } from "~/components/LontaraText";
import { TierIcon } from "~/components/TierIcon";
import { useT } from "~/i18n/context";
import type { LetterCell } from "~/lib/api";
import { cellName } from "~/lib/letters";

/**
 * One syllable of the table: a button with the Lontara and its romanization that plays its clip, and the tier icon beside it
 * (a button inside a button is not allowed). The name of the button is the syllable and its romanization, for example
 * "ᨀ ka". A syllable without a clip is a disabled button that says so. The icon of an unconfirmed vowel sign (e, ae) says
 * why in its explanation, and the text "(to confirm)" is not shown.
 */
export function SyllableButton({ cell, playing, onPlay }: { cell: LetterCell; playing: boolean; onPlay: (key: string) => void }) {
  const t = useT();
  const name = cell.audio ? cellName(cell) : t("letters.cell.nosound", { name: cellName(cell) });
  return (
    <div className="syllable-cell">
      <button
        type="button"
        className={playing ? "syllable-button is-playing" : "syllable-button"}
        aria-label={name}
        aria-pressed={cell.audio ? playing : undefined}
        disabled={!cell.audio}
        onClick={() => onPlay(cell.key)}
      >
        <LontaraText text={cell.text} />
        <span className="syllable-roman t-detail">{cell.roman}</span>
      </button>
      <TierIcon tier={cell.tier} note={cell.roman_unconfirmed ? t("decode.roman.unconfirmed", { sign: cell.sign }) : undefined} />
    </div>
  );
}
