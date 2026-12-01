import { useId } from "react";
import { InfoTip } from "~/components/InfoTip";
import { SoundControl } from "~/components/SoundControl";
import { SoundingText } from "~/components/SoundingText";
import { LontaraText } from "~/components/LontaraText";
import { OmittedList } from "~/components/OmittedList";
import { LookupView } from "~/components/LookupView";
import { OutOfScopeNotice } from "~/components/OutOfScopeNotice";
import { TierIcon } from "~/components/TierIcon";
import { useT } from "~/i18n/context";
import type { EncodeWord } from "~/lib/api";
import { inheritedTier } from "~/lib/reasons";
import { percent } from "~/lib/reader";

/**
 * The result of writing one Latin word in Lontara: the Lontara and its level, the syllables with the rule behind
 * each, what Lontara leaves out, and the other outcomes that the data shows. Out of scope is shown with its reason.
 */
export function EncodeResultView({ word, index }: { word: EncodeWord; index: number }) {
  const t = useT();
  const group = useId();
  return (
    <article className="result-card">
      <header className="result-head">
        <span className="t-label">{t("read.word.number", { n: index + 1 })}</span>
        <span className="t-latin latin-large" lang="und">
          {word.input}
        </span>
        <TierIcon tier={word.tier} />
      </header>

      {word.reason || word.lontara === null ? (
        // A word without a result always shows a reason. If the backend sent none, the reason is "unknown".
        <>
          <OutOfScopeNotice reason={word.reason ?? { code: "unknown" }} />
          <LookupView lookup={word.lookup} />
        </>
      ) : (
        <>
          <section className="block">
            <h4 className="block-title t-label">{t("encode.lontara")}</h4>
            <span className="sound-row">
              <SoundingText group={group} text={word.lontara} large />
              <SoundControl id={group} parts={[{ group, text: word.lontara }]} />
            </span>
          </section>
          <LookupView lookup={word.lookup} />

          <section className="block">
            <h4 className="block-title t-label">
              {t("encode.syllables.title")} <InfoTip text={t("encode.syllables.tip")} />
            </h4>
            <table className="syllable-table">
              <thead>
                <tr>
                  <th scope="col">{t("encode.syllable.latin")}</th>
                  <th scope="col">{t("encode.syllable.letter")}</th>
                  <th scope="col">{t("encode.syllable.lontara")}</th>
                  <th scope="col">
                    <span className="visually-hidden">{t("tier.label")}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {word.syllables.map((s) => (
                  <tr key={s.index}>
                    <td>
                      <span className="t-latin">
                        {s.run}
                        {s.nucleus}
                      </span>
                    </td>
                    <td>
                      {s.letter}
                      <span className="sign-part">{s.sign}</span>
                    </td>
                    <td>
                      <LontaraText text={s.lontara} large />
                    </td>
                    <td>{inheritedTier(word.tier, s.letter_tier) ? <TierIcon tier={s.letter_tier} /> : null}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>

          <OmittedList items={word.omitted} titleKey="encode.omitted.title" />

          {word.alternatives.length > 0 ? (
            <section className="block">
              <h4 className="block-title t-label">
                {t("encode.alternatives.title")} <InfoTip text={t("encode.alternatives.tip")} />
              </h4>
              <ul className="plain-list">
                {word.alternatives.map((a) => (
                  <li key={a.rule_id + a.lontara}>
                    <LontaraText text={a.lontara} large />
                    <span className="t-detail">{a.source === "run" ? t("encode.alternative.run", { n: a.syllable + 1 }) : t("encode.alternative.vowel", { n: a.syllable + 1 })}</span>
                    <span className="t-detail">
                      {t("encode.alternative.support", { support: a.support, total: a.total, percent: percent(a.share) })}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          ) : null}
        </>
      )}
    </article>
  );
}
