import { useT } from "~/i18n/context";
import type { Mode } from "~/lib/reader";

const MODES: Mode[] = ["latin", "lontara", "search"];

/** The direction of the reading, and the search by meaning. Three styled buttons that act as a radio group, not a native select. */
export function ModeSwitch({ mode, onChange }: { mode: Mode; onChange: (mode: Mode) => void }) {
  const t = useT();
  return (
    <div className="mode-switch" role="radiogroup" aria-label={t("read.mode.label")}>
      {MODES.map((m) => (
        <button
          key={m}
          type="button"
          role="radio"
          aria-checked={mode === m}
          className={mode === m ? "mode-option is-current" : "mode-option"}
          onClick={() => onChange(m)}
        >
          {t(`read.mode.${m}`)}
        </button>
      ))}
    </div>
  );
}
