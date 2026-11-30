import { useT } from "~/i18n/context";

/** The one switch for the derived Lontara on the image. Its label stays the same, aria-pressed tells the state. */
export function TextToggle({ shown, onToggle }: { shown: boolean; onToggle: () => void }) {
  const t = useT();
  return (
    <button type="button" className="mode-option toggle-text" aria-pressed={shown} onClick={onToggle}>
      {t("viewer.text.show")}
    </button>
  );
}
