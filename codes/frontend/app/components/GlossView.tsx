import { useLang, useT } from "~/i18n/context";
import { type GlossSource, pickGloss } from "~/lib/gloss";

/**
 * The gloss of an entry in the selected language, in italics. When that language is empty, the other one is shown with
 * a label that says so. When both are empty it says that there is no gloss. That a gloss is a machine translation of
 * the Dutch headword is said in the (i) of "Possible readings" and on the Disclaimer page. The one component that
 * shows a gloss.
 */
export function GlossView({ entry }: { entry: GlossSource }) {
  const t = useT();
  const lang = useLang();
  const gloss = pickGloss(entry, lang);
  return (
    <span className="gloss">
      <span className="t-label">{t("gloss.label")}</span>
      {gloss.text === null ? (
        <span className="gloss-none t-detail">{t("gloss.none")}</span>
      ) : (
        <span className="gloss-text">
          <span className="t-gloss" lang={gloss.language ?? undefined}>
            {gloss.text}
          </span>
          {gloss.fallback && gloss.language ? <span className="chip chip-note">{t(`gloss.fallback.${gloss.language}`)}</span> : null}
          {gloss.unsure ? <span className="chip chip-warn">{t("gloss.unsure")}</span> : null}
        </span>
      )}
    </span>
  );
}
