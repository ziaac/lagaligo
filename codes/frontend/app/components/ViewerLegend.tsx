import { Link } from "react-router";
import { WordMarker } from "~/components/WordMarker";
import { useLang, useT } from "~/i18n/context";
import type { Tier } from "~/lib/api";
import { tierKey } from "~/lib/reasons";

const TIERS: Tier[] = ["proven", "flagged", "out_of_scope"];

/** The one line near the page: the three markers with their counts, the key of an estimated box, and the link to the limits. */
export function ViewerLegend({ counts }: { counts: Record<Tier, number> & { marks: number } }) {
  const t = useT();
  const lang = useLang();
  return (
    <ul className="viewer-legend" aria-label={t("viewer.legend.label")}>
      {TIERS.map((tier) => (
        <li key={tier}>
          <WordMarker tier={tier} />
          {t("viewer.legend.count", { name: t(tierKey(tier)), count: counts[tier] })}
        </li>
      ))}
      {counts.marks > 0 ? <li>{t("viewer.legend.marks", { count: counts.marks })}</li> : null}
      <li>
        <span className="legend-box" aria-hidden="true" />
        {t("viewer.legend.box")}
      </li>
      <li>
        <Link to={`/${lang}/disclaimer`}>{t("nav.disclaimer")}</Link>
      </li>
    </ul>
  );
}
