import { useId } from "react";
import { useT } from "~/i18n/context";
import { readingForms } from "~/lib/reading";
import type { Candidate } from "~/lib/api";

/**
 * The spelling of a reading: the modern spelling in bold, and the Matthes spelling small and muted beside it. The modern
 * spelling has a tooltip (hover, keyboard focus, tap) that says it comes from a table that no reader of Lontara has
 * reviewed, and that the glottal stop q is not written by Matthes. The Matthes spelling is always visible. When there is
 * no modern spelling the Matthes spelling is shown alone, with no message. The one component for this, in the word card,
 * the line summary and the menu of the manuscript page.
 */
export function ReadingSpelling({ candidate, className = "" }: { candidate: Pick<Candidate, "latin" | "modern">; className?: string }) {
  const t = useT();
  const id = useId();
  const forms = readingForms(candidate);
  return (
    <span className="reading-spelling">
      {forms.modern ? (
        <span className="info-tip">
          <button type="button" className={`spelling-button t-latin ${className}`} aria-describedby={id} lang="und">
            {forms.main}
          </button>
          <span role="tooltip" id={id} className="info-tip-body">
            {t("decode.modern.tip")}
          </span>
        </span>
      ) : (
        <span className={`t-latin ${className}`} lang="und">
          {forms.main}
        </span>
      )}
      {forms.matthes ? (
        <span className="t-detail reading-matthes" lang="und">
          {forms.matthes}
        </span>
      ) : null}
    </span>
  );
}
