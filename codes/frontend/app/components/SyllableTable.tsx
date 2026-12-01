import { SyllableButton } from "~/components/SyllableButton";
import { useT } from "~/i18n/context";
import type { LettersData } from "~/lib/api";
import { letterRows } from "~/lib/letters";
import { LontaraText } from "~/components/LontaraText";

/**
 * The 138 syllables as a table of letters (rows) by vowels (columns). The first column stays in place when the table scrolls
 * inside its own box, and the page itself never scrolls sideways. Every cell is a button (`SyllableButton`).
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
