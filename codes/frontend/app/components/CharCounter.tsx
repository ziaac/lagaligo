import { useT } from "~/i18n/context";

/** Count and limit of a text field. It turns to a warning when the text is outside the limits. */
export function CharCounter({ count, min, max, id }: { count: number; min: number; max: number; id: string }) {
  const t = useT();
  const outside = count > max || (count > 0 && count < min);
  return (
    <span id={id} className={outside ? "char-counter is-outside" : "char-counter"} aria-live="polite">
      {t("feedback.counter", { count, max })}
    </span>
  );
}
