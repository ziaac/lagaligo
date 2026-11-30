import { useT } from "~/i18n/context";
import { FEEDBACK_KINDS, type FeedbackKind } from "~/lib/feedback";

/** The kind of a feedback entry. Styled buttons that act as a radio group, not a native select. */
export function KindSwitch({ kind, onChange, labelId }: { kind: FeedbackKind; onChange: (kind: FeedbackKind) => void; labelId: string }) {
  const t = useT();
  return (
    <div className="mode-switch kind-switch" role="radiogroup" aria-labelledby={labelId}>
      {FEEDBACK_KINDS.map((k) => (
        <button
          key={k}
          type="button"
          role="radio"
          aria-checked={kind === k}
          className={kind === k ? "mode-option is-current" : "mode-option"}
          onClick={() => onChange(k)}
        >
          {t(`feedback.kind.${k}`)}
        </button>
      ))}
    </div>
  );
}
