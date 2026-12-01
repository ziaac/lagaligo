import { useId } from "react";
import { InfoTip } from "~/components/InfoTip";
import { LineSummary } from "~/components/LineSummary";
import { LontaraText } from "~/components/LontaraText";
import { SoundControl } from "~/components/SoundControl";
import { SoundingText } from "~/components/SoundingText";
import { OutOfScopeNotice } from "~/components/OutOfScopeNotice";
import { ReadingList } from "~/components/ReadingList";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import { t as translate, type Lang, type MessageKey } from "~/i18n";
import type { DecodeWord } from "~/lib/api";
import { inheritedTier, reasonText } from "~/lib/reasons";

/**
 * The texts of the one (i) on the heading "Possible readings", which is shown once above all the word cards, after the paragraph about the order. The explanations
 * that sat on small headings, in the paragraph under the heading, and on the evidence cards are merged here, so that no
 * explanation is lost (a test checks this list).
 */
export const READINGS_TIP_KEYS: MessageKey[] = [
  "decode.candidates.tip",
  "decode.modern.tip",
  "decode.letters.tip",
  "decode.strength.tip",
  "encode.omitted.tip",
  "gloss.tip",
  "gloss.unsure.tip",
  "evidence.tip",
  "evidence.audit",
];

/** The tooltip of "Possible readings": how the order is made (fixed rule or evidence first), then the explanations. */
export function readingsTip(lang: Lang, words: Pick<DecodeWord, "order_is_fixed_rule_only">[]): string {
  const fixedOnly = words.every((w) => w.order_is_fixed_rule_only);
  const order = translate(lang, fixedOnly ? "decode.order.fixed" : "decode.order.evidence");
  return [order, ...READINGS_TIP_KEYS.map((key) => translate(lang, key))].join(" ");
}

/** Between the letters of the one-line letter strip. */
const SEPARATOR = " \u00b7 ";
/**
 * The result of reading one Lontara word, as one card: the word with its tier icon, the letters in one small line,
 * and its readings (at most 3, the rest behind a button). A word that cannot be read is shown with its reason.
 * Nothing is dropped. The heading "Possible readings" and its (i) are above all the cards (`DecodedResults`).
 */
export function DecodeResultView({ word, index }: { word: DecodeWord; index: number }) {
  const t = useT();
  const lang = useLang();
  const group = useId();
  return (
    <article className="result-card word-card">
      <header className="result-head">
        <span className="t-label">{t("read.word.number", { n: index + 1 })}</span>
        <SoundingText group={group} text={word.input} large />
        <SoundControl id={group} parts={[{ group, text: word.input }]} />
        <TierIcon tier={word.tier} />
      </header>
      {word.reason ? (
        <OutOfScopeNotice reason={word.reason} />
      ) : (
        <>
          <p className="letters-line t-detail" aria-label={t("decode.letters.title")}>
            {word.syllables.map((s, i) => {
              const own = inheritedTier(word.tier, s.tier, s.roman_unconfirmed);
              return (
                <span key={s.index} className="letter-item">
                  {i > 0 ? (
                    <span className="sep" aria-hidden="true">
                      {SEPARATOR}
                    </span>
                  ) : null}
                  <LontaraText text={s.text} /> {s.roman}
                  {own ? <TierIcon tier={own} note={s.roman_unconfirmed ? t("decode.roman.unconfirmed", { sign: s.sign }) : undefined} /> : null}
                </span>
              );
            })}
          </p>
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
          <ReadingList word={word} />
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

/**
 * All decoded words of a text: the heading "Possible readings" with its one (i) (the order paragraph is there, once),
 * the line summary when there is more than one word, and then one card per word.
 */
export function DecodedResults({ words }: { words: DecodeWord[] }) {
  const t = useT();
  const lang = useLang();
  return (
    <>
      <h3 className="readings-heading">
        {t("decode.candidates.title")} <InfoTip text={readingsTip(lang, words)} />
      </h3>
      {words.length > 1 ? <LineSummary words={words} /> : null}
      {words.map((word, i) => (
        <DecodeResultView key={`${i}-${word.input}`} word={word} index={i} />
      ))}
    </>
  );
}