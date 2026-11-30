import { CandidateRow } from "~/components/CandidateRow";
import { InfoTip } from "~/components/InfoTip";
import { LontaraText } from "~/components/LontaraText";
import { OutOfScopeNotice } from "~/components/OutOfScopeNotice";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import type { MessageKey } from "~/i18n";
import type { DecodeWord } from "~/lib/api";
import { inheritedTier, reasonText } from "~/lib/reasons";

/**
 * The texts of the one (i) of the section "Possible readings". The (i) icons that sat on each small heading inside the
 * section are merged here, so that no explanation is lost (a test checks this list).
 */
export const READINGS_TIP_KEYS: MessageKey[] = [
  "decode.candidates.tip",
  "decode.strength.tip",
  "encode.omitted.tip",
  "gloss.tip",
  "gloss.unsure.tip",
  "evidence.tip",
  "evidence.audit",
];

/**
 * The result of reading one Lontara word: its level (once, on the head), the letter-level reading, a clear statement
 * of why the readings stand in this order, every reading with its reason, and the lexicon readings that could not be
 * used. A word that cannot be read is shown with its reason. Nothing is dropped.
 */
export function DecodeResultView({ word, index }: { word: DecodeWord; index: number }) {
  const t = useT();
  const lang = useLang();
  const shown = word.candidates.length;
  return (
    <article className="result-card">
      <header className="result-head">
        <span className="t-label">{t("translate.word.number", { n: index + 1 })}</span>
        <LontaraText text={word.input} large />
        <TierIcon tier={word.tier} />
      </header>
      {word.reason ? (
        <OutOfScopeNotice reason={word.reason} />
      ) : (
        <>
          <section className="block">
            <h4 className="block-title t-label">
              {t("decode.letters.title")} <InfoTip text={t("decode.letters.tip")} />
            </h4>
            <ul className="syllable-strip">
              {word.syllables.map((s) => {
                const own = inheritedTier(word.tier, s.tier, s.roman_unconfirmed);
                return (
                  <li key={s.index} className="syllable-cell">
                    <LontaraText text={s.text} large />
                    <span className="t-latin">{s.roman}</span>
                    {own ? <TierIcon tier={own} note={s.roman_unconfirmed ? t("decode.roman.unconfirmed", { sign: s.sign }) : undefined} /> : null}
                  </li>
                );
              })}
            </ul>
          </section>
          {word.evidence.status === "unavailable" ? (
            <p className="notice notice-warn" role="note">
              {t("evidence.unavailable")}
            </p>
          ) : null}
          {word.evidence.truncated ? (
            <p className="notice notice-warn" role="note">
              {t("evidence.truncated", { limit: word.evidence.limit ?? 0 })}
            </p>
          ) : null}
          <section className="block">
            <h4 className="block-title t-label">
              {t("decode.candidates.title")} <InfoTip text={READINGS_TIP_KEYS.map((key) => t(key)).join(" ")} />
            </h4>
            <p className={word.order_is_fixed_rule_only ? "notice notice-fixed" : "notice notice-evidence"} role="note">
              {word.order_is_fixed_rule_only ? t("decode.order.fixed") : t("decode.order.evidence")}
            </p>
            <ol className="candidate-list">
              {word.candidates.map((candidate, i) => (
                <CandidateRow key={candidate.latin} rank={i + 1} candidate={candidate} entries={word.entries} cardTier={word.tier} />
              ))}
            </ol>
            <p className="t-detail" aria-live="polite">
              {word.truncated ? t("decode.shown.cut", { shown, total: word.total_candidates }) : t("decode.shown.all", { total: word.total_candidates })}
            </p>
          </section>
          {word.skipped_evidence.length > 0 ? (
            <section className="block">
              <h4 className="block-title t-label">
                {t("skipped.title")} <InfoTip text={t("skipped.tip")} />
              </h4>
              <ul className="plain-list">
                {word.skipped_evidence.map((s) => (
                  <li key={`${s.entry_id}-${s.ordinal}`}>
                    <span className="t-latin">{s.latin}</span>
                    <span className="t-detail">
                      {s.reason.code === "not_a_reading" ? t("skipped.not_a_reading") : t("skipped.out_of_scope", { reason: reasonText(lang, s.reason) })}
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
