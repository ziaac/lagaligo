import { useT } from "~/i18n/context";

/** The thresholds of the Mapping table (Task 2). They are choices and can be changed. */
export const THRESHOLDS = { min: 3, low: 10, share: 90 } as const;

/**
 * What the tool does not claim. It is always visible on the translator page and not hidden in a document.
 * It says what proven, flagged and out of scope mean, and the limits of the data.
 */
export function LimitsPanel() {
  const t = useT();
  return (
    <section className="limits" aria-labelledby="limits-title">
      <h2 id="limits-title">{t("limits.title")}</h2>
      <ul className="limits-list">
        <li>{t("limits.proven")}</li>
        <li>{t("limits.flagged")}</li>
        <li>{t("limits.out_of_scope")}</li>
        <li>{t("limits.lexicon")}</li>
        <li>{t("limits.letters")}</li>
        <li>{t("limits.va")}</li>
        <li>{t("limits.final")}</li>
        <li>{t("limits.thresholds", THRESHOLDS)}</li>
        <li>{t("limits.gloss")}</li>
        <li>{t("limits.order")}</li>
        <li>{t("limits.scope")}</li>
      </ul>
    </section>
  );
}
