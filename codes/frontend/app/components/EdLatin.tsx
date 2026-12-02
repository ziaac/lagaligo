import { useT } from "~/i18n/context";
import type { ViewerWord } from "~/lib/viewer";

/**
 * The Latin of the edition, exactly as stored, and, for a split word, where it continues. The source (edition 2017) is named by the label above it.
 * It is data from the edition. It is not compared with the Engine readings or with the spelling of Matthes.
 */
export function EdLatin({ word }: { word: ViewerWord }) {
  const t = useT();
  if (!word.edition_latin) return null;
  return (
    <span className="ed-latin">
      <span className="latin-chip">{word.edition_latin}</span>
      {word.split === "start" ? <span className="muted">{t("viewer.split.start")}</span> : null}
      {word.split === "end" ? <span className="muted">{t("viewer.split.end")}</span> : null}
    </span>
  );
}
