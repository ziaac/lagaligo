import { useId } from "react";
import { useT } from "~/i18n/context";

const INFO_GLYPH = "i";

/** The (i) icon. The explanation shows on hover and on keyboard focus, wraps, and has a limited width. */
export function InfoTip({ text }: { text: string }) {
  const t = useT();
  const id = useId();
  return (
    <span className="info-tip">
      <button type="button" className="info-tip-button" aria-label={t("common.info")} aria-describedby={id}>
        {INFO_GLYPH}
      </button>
      <span role="tooltip" id={id} className="info-tip-body">
        {text}
      </span>
    </span>
  );
}