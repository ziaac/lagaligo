import { useT } from "~/i18n/context";
import type { Mode } from "~/lib/translate";

const MODES: Mode[] = ["latin", "lontara"];

/** The direction of the translation. Two styled buttons that act as a radio group, not a native select. */
export function ModeSwitch({ mode, onChange }: { mode: Mode; onChange: (mode: Mode) => void }) {
  const t = useT();
  return (
    <div className="mode-switch" role="radiogroup" aria-label={t("translate.mode.label")}>
      {MODES.map((m) => (
        <button
          key={m}
          type="button"
          role="radio"
          aria-checked={mode === m}
          className={mode === m ? "mode-option is-current" : "mode-option"}
          onClick={() => onChange(m)}
        >
          {t(`translate.mode.${m}`)}
        </button>
      ))}
    </div>
  );
}
