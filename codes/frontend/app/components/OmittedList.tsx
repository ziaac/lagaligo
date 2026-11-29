import { InfoTip } from "~/components/InfoTip";
import { useT } from "~/i18n/context";
import type { Omitted } from "~/lib/api";
import { omittedKey } from "~/lib/reasons";

/** The consonants that Latin writes and Lontara does not. Used for both directions. */
export function OmittedList({ items, titleKey }: { items: Omitted[]; titleKey: "encode.omitted.title" | "decode.omitted.title" }) {
  const t = useT();
  return (
    <section className="block">
      <h4 className="block-title">
        {t(titleKey)} <InfoTip text={t("encode.omitted.tip")} />
      </h4>
      {items.length === 0 ? (
        <p className="muted">{t("omitted.none")}</p>
      ) : (
        <ul className="plain-list">
          {items.map((item) => (
            <li key={`${item.kind}-${item.before_syllable ?? "end"}-${item.text}`}>
              <span className="latin-chip">{t(omittedKey(item.kind), { text: item.text })}</span>
              {item.before_syllable !== null ? <span className="muted"> {t("omitted.before", { n: item.before_syllable + 1 })}</span> : null}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
