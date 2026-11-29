import { useLang, useT } from "~/i18n/context";
import type { Reason } from "~/lib/api";
import { reasonText } from "~/lib/reasons";

/** What the page shows for a word that the method cannot read: the reason. The level is in the head of the card. Nothing is hidden. */
export function OutOfScopeNotice({ reason }: { reason: Reason }) {
  const t = useT();
  const lang = useLang();
  return (
    <div className="notice notice-oos" role="note">
      <p className="notice-text">
        <span className="field-label">{t("oos.reason")}</span> {reasonText(lang, reason)}
      </p>
    </div>
  );
}
