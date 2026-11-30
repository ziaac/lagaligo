import { InfoTip } from "~/components/InfoTip";
import { useT } from "~/i18n/context";
import type { Omitted } from "~/lib/api";
import { omittedKey } from "~/lib/reasons";

/**
 * The consonants that Latin writes and Lontara does not. Used for both directions. As its own section (encode) it
 * has its (i). Inside a candidate (`withTip` false) the explanation is in the (i) of "Possible readings".
 */
export function OmittedList({
  items,
  titleKey,
  withTip = true,
}: {
  items: Omitted[];
  titleKey: "encode.omitted.title" | "decode.omitted.title";
  withTip?: boolean;
}) {
  const t = useT();
  return (
    <section className="block">
      <h5 className="block-title t-label">
        {t(titleKey)}
        {withTip ? <InfoTip text={t("encode.omitted.tip")} /> : null}
      </h5>
      {items.length === 0 ? (
        <p className="t-detail">{t("omitted.none")}</p>
      ) : (
        <ul className="plain-list">
          {items.map((item) => (
            <li key={`${item.kind}-${item.before_syllable ?? "end"}-${item.text}`}>
              <span className="t-latin">{t(omittedKey(item.kind), { text: item.text })}</span>
              {item.before_syllable !== null ? <span className="t-detail">{t("omitted.before", { n: item.before_syllable + 1 })}</span> : null}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
