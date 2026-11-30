import { useT } from "~/i18n/context";
import type { ContextSummary } from "~/lib/feedback";

/** The place on the demo page that a feedback entry refers to, in readable form, with a control to remove it. */
export function ContextChip({ summary, onRemove }: { summary: ContextSummary; onRemove: () => void }) {
  const t = useT();
  return (
    <div className="context-chip">
      <span className="context-place">
        {summary.lineNumber !== undefined ? t("feedback.context.line", { line: summary.lineNumber }) : t("feedback.context.page")}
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
