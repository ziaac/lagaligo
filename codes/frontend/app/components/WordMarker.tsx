import type { Tier } from "~/lib/api";
import { tierKey } from "~/lib/reasons";
import type { MarkerReason } from "~/lib/viewer";
import { useT } from "~/i18n/context";

/** The short tooltip of a marker: the tier name and one short phrase from the reason (at most 8 words). */
export function useMarkerTip() {
  const t = useT();
  return (tier: Tier, reason: MarkerReason) => t("viewer.marker.tip", { tier: t(tierKey(tier)), reason: t(`viewer.reason.${reason}`) });
}

/**
 * The small mark of a word's honesty tier on the page: the same shapes and colors as TierBadge, without the name.
 * It shows the tier it receives and never computes one. The name is in the accessible name of the word and in the menu.
 */
export function WordMarker({ tier }: { tier: Tier }) {
  return (
    <span className={`word-marker tier-${tier}`} data-tier={tier} aria-hidden="true">
      <span className="tier-mark" />
    </span>
  );
}
