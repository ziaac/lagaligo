import { LontaraText } from "~/components/LontaraText";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import type { DecodeWord, Tier } from "~/lib/api";
import { summaryMeanings } from "~/lib/reading";

/** The mark for a word that has no meaning in the lexicon. */
const NO_MEANING = "-";
/** The tier that all words share, or null when they differ. Shown once in the heading when it is shared. */
export function sharedTier(words: Pick<DecodeWord, "tier">[]): Tier | null {
  const first = words[0]?.tier;
  return first && words.every((w) => w.tier === first) ? first : null;
}

/**
 * The line at a glance: one column per word with its Lontara, its top reading and the one or two strongest meanings of
 * that reading from the Matthes lexicon. A word without a meaning shows a dash, never a guess. The note under it says
 * that these are meanings of words, not a translation of the line. The tier of each word is shown as received.
 */
export function LineSummary({ words }: { words: DecodeWord[] }) {
  const t = useT();
  const lang = useLang();
  const shared = sharedTier(words);
  return (
    <section className="result-card line-summary">
      <header className="result-head">
        <h4 className="t-label">{t("summary.title")}</h4>
        {shared ? <TierIcon tier={shared} /> : null}
      </header>
      <ol className="summary-columns">
        {words.map((word, i) => {
          const meanings = summaryMeanings(lang, word);
          const top = word.reason ? undefined : word.candidates[0];
          return (
            <li key={`${i}-${word.input}`} className="summary-column">
              <LontaraText text={word.input} />
              {top ? (
                <span className="t-latin summary-reading" lang="und">
                  {top.latin}
                </span>
              ) : null}
              {meanings.length > 0 ? (
                <span className="t-gloss summary-meaning">{meanings.join("; ")}</span>
              ) : (
                <span className="t-detail summary-meaning" aria-label={t("summary.none")} title={t("summary.none")}>
                  {NO_MEANING}
                </span>
              )}
              {shared ? null : <TierIcon tier={word.tier} />}
            </li>
          );
        })}
      </ol>
      <p className="t-detail summary-note">{t("summary.note")}</p>
    </section>
  );
}
