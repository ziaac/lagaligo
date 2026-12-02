import { useT } from "~/i18n/context";
import type { ContextSummary } from "~/lib/feedback";

/** The place on a manuscript page that a feedback entry refers to (the page and the line), in readable form, with a control to remove it. */
export function ContextChip({ summary, onRemove }: { summary: ContextSummary; onRemove: () => void }) {
  const t = useT();
  return (
    <div className="context-chip">
      <span className="context-place">
        {summary.pageNumber !== undefined && summary.lineNumber !== undefined
          ? t("feedback.context.page_line", { page: summary.pageNumber, line: summary.lineNumber })
          : summary.pageNumber !== undefined
            ? t("feedback.context.page_n", { page: summary.pageNumber })
            : summary.lineNumber !== undefined
              ? t("feedback.context.line", { line: summary.lineNumber })
              : t("feedback.context.page")}
      </span>
      {summary.words.map((word) => (
        <span key={word.id} className="context-word">
          {word.lontara ? (
            <span className="lontara" lang="bug">
              {word.lontara}
            </span>
          ) : null}
          {word.edition_latin ? <span className="latin-chip">{word.edition_latin}</span> : null}
        </span>
      ))}
      <button type="button" className="link-button" onClick={onRemove}>
        {t("feedback.context.remove")}
      </button>
    </div>
  );
}
