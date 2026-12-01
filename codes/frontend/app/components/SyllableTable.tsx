import { SoundControl } from "~/components/SoundControl";
import { SyllableButton } from "~/components/SyllableButton";
import { useT } from "~/i18n/context";
import type { LettersData } from "~/lib/api";
import { letterRows } from "~/lib/letters";
import { LontaraText } from "~/components/LontaraText";

/** The pause between the cells of a row that plays, a little longer than inside a word. */
const ROW_PAUSE_MS = 250;

/**
 * The 138 syllables as a table of letters (rows) by vowels (columns). The first column stays in place when the table scrolls
 * inside its own box, and the page itself never scrolls sideways. Every cell is a button (`SyllableButton`), and every row has a
 * button that sounds its cells one after the other.
 */
export function SyllableTable({ data, playing, onPlay }: { data: LettersData; playing: string | null; onPlay: (key: string) => void }) {
  const t = useT();
  const rows = letterRows(data);
  return (
    <div className="letter-scroll">
      <table className="letter-grid" aria-label={t("letters.table.label")}>
        <thead>
          <tr>
            <td />
            {data.vowels.map((vowel) => (
              <th key={vowel} scope="col" className="t-detail">
                {vowel}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={row.consonant}>
              <th scope="row" className="letter-head">
                <LontaraText text={row.head} />
                <span className="t-detail">{row.consonant}</span>
                <SoundControl
                  id={`row:${row.consonant}`}
                  label={t("sound.row")}
                  pause={ROW_PAUSE_MS}
                  parts={row.cells.flatMap((cell) => (cell ? [{ group: cell.key, text: cell.text }] : []))}
                />
              </th>
              {row.cells.map((cell, i) => (
                <td key={data.vowels[i]}>{cell ? <SyllableButton cell={cell} playing={playing === cell.key} onPlay={onPlay} /> : null}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
