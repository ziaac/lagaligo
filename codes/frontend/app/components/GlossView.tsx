import { InfoTip } from "~/components/InfoTip";
import { useLang, useT } from "~/i18n/context";
import { type GlossSource, pickGloss } from "~/lib/gloss";

/**
 * The gloss of an entry in the selected language. When that language is empty, the other one is shown with a label
 * that says so. When both are empty it says that there is no gloss. The note that a gloss is a machine translation of
 * the Dutch headword sits in the (i). This is the one component that shows a gloss.
 */
export function GlossView({ entry }: { entry: GlossSource }) {
  const t = useT();
  const lang = useLang();
  const gloss = pickGloss(entry, lang);
  return (
    <span className="gloss">
      <span className="field-label">
        {t("gloss.label")} <InfoTip text={t("gloss.tip")} />
      </span>
      {gloss.text === null ? (
        <span className="gloss-none">{t("gloss.none")}</span>
      ) : (
        <span className="gloss-text" lang={gloss.language ?? undefined}>
          {gloss.text}
          {gloss.fallback && gloss.language ? <span className="chip chip-note">{t(`gloss.fallback.${gloss.language}`)}</span> : null}
          {gloss.unsure ? (
            <span className="chip chip-warn">
              {t("gloss.unsure")} <InfoTip text={t("gloss.unsure.tip")} />
            </span>
          ) : null}
        </span>
      )}
    </span>
  );
}
