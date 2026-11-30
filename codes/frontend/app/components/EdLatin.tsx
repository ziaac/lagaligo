import { useT } from "~/i18n/context";
import type { ViewerWord } from "~/lib/viewer";

/**
 * The Latin of the edition, exactly as stored, with its short source label and, for a split word, where it continues.
 * It is data from the edition. It is not compared with the Engine readings or with the spelling of Matthes.
 */
export function EdLatin({ word }: { word: ViewerWord }) {
  const t = useT();
  if (!word.edition_latin) return null;
  return (
    <span className="ed-latin">
      <span className="chip chip-note">{t("viewer.edition.label")}</span>
      <span className="latin-chip">{word.edition_latin}</span>
      {word.split === "start" ? <span className="muted">{t("viewer.split.start")}</span> : null}
      {word.split === "end" ? <span className="muted">{t("viewer.split.end")}</span> : null}
    </span>
  );
}
