import { CandidateRow } from "~/components/CandidateRow";
import { InfoTip } from "~/components/InfoTip";
import { LontaraText } from "~/components/LontaraText";
import { OutOfScopeNotice } from "~/components/OutOfScopeNotice";
import { TierBadge } from "~/components/TierBadge";
import { useLang, useT } from "~/i18n/context";
import type { DecodeWord } from "~/lib/api";
import { reasonText } from "~/lib/reasons";

/**
 * The result of reading one Lontara word: its level, the letter-level reading, a clear statement of why the readings
 * stand in this order, every reading with its reason, and the lexicon readings that could not be used.
 * A word that cannot be read is shown with its reason. Nothing is dropped.
 */
export function DecodeResultView({ word, index }: { word: DecodeWord; index: number }) {
  const t = useT();
  const lang = useLang();
  const shown = word.candidates.length;
  return (
    <article className="result-card">
      <header className="result-head">
        <span className="muted">{t("translate.word.number", { n: index + 1 })}</span>
        <LontaraText text={word.input} large />
        <TierBadge tier={word.tier} />
      </header>

      {word.reason ? (
        <OutOfScopeNotice reason={word.reason} />
      ) : (
        <>
          <section className="block">
            <h4 className="block-title">
              {t("decode.letters.title")} <InfoTip text={t("decode.letters.tip")} />
            </h4>
            <ul className="syllable-strip">
              {word.syllables.map((s) => (
                <li key={s.index} className="syllable-cell">
                  <LontaraText text={s.text} large />
                  <span className="latin-chip">{s.roman_draft}</span>
                  <TierBadge tier={s.tier} />
                </li>
              ))}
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
            <h4 className="block-title">
              {t("decode.candidates.title")} <InfoTip text={t("decode.candidates.tip")} />
            </h4>
            <p className={word.order_is_fixed_rule_only ? "notice notice-fixed" : "notice notice-evidence"} role="note">
              {word.order_is_fixed_rule_only ? t("decode.order.fixed") : t("decode.order.evidence")}
            </p>
            <ol className="candidate-list">
              {word.candidates.map((candidate, i) => (
                <CandidateRow key={candidate.latin} rank={i + 1} candidate={candidate} entries={word.entries} />
              ))}
            </ol>
            <p className="muted" aria-live="polite">
              {word.truncated ? t("decode.shown.cut", { shown, total: word.total_candidates }) : t("decode.shown.all", { total: word.total_candidates })}
            </p>
          </section>

          {word.skipped_evidence.length > 0 ? (
            <section className="block">
              <h4 className="block-title">
                {t("skipped.title")} <InfoTip text={t("skipped.tip")} />
              </h4>
              <ul className="plain-list">
                {word.skipped_evidence.map((s) => (
                  <li key={`${s.entry_id}-${s.ordinal}`}>
                    <span className="latin-chip">{s.latin}</span>{" "}
                    <span className="muted">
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
