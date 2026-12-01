import type { ReactNode } from "react";
import { useT } from "~/i18n/context";
import type { Reference } from "~/lib/reading";

/**
 * The small muted line under a reading with its references: the Dutch headword and the printed page of the 1874
 * dictionary, one per entry. The one component for this, in the word card, in the menu of the manuscript page and in the
 * search by meaning. A button for "see all" goes in as the children.
 */
export function ReferenceLine({ refs, children }: { refs: Reference[]; children?: ReactNode }) {
  const t = useT();
  return (
    <p className="reading-ref t-detail">
      {t("decode.ref.label")}{" "}
      {refs.map((ref, i) => (
        <span key={ref.id}>
          {i > 0 ? " \u00b7 " : null}
          <span lang="nl">{ref.headword}</span>
          {ref.page !== null ? `, ${t("decode.ref.page", { page: ref.page })}` : null}
        </span>
      ))}
      {children}
    </p>
  );
}
