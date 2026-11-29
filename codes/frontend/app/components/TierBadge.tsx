import { InfoTip } from "~/components/InfoTip";
import type { Tier } from "~/lib/api";
import { tierKey, tierTipKey } from "~/lib/reasons";
import { useT } from "~/i18n/context";

/**
 * The honesty level of a result. It has a shape and a word, never only a color, and an (i) that explains it.
 * The one component for this job: every page that shows a level uses it.
 */
export function TierBadge({ tier }: { tier: Tier }) {
  const t = useT();
  return (
    <span className={`tier tier-${tier}`} data-tier={tier}>
      <span className="tier-mark" aria-hidden="true" />
      <span className="tier-name">{t(tierKey(tier))}</span>
      <InfoTip text={t(tierTipKey(tier))} />
    </span>
  );
}
