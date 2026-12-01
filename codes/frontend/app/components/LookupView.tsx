import { CandidateRow } from "~/components/CandidateRow";
import { ReadingList } from "~/components/ReadingList";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import type { AffixPiece, Lookup, LookupSplit } from "~/lib/api";
import { pieceMeaning, pieceText } from "~/lib/lookup";

/** Splits that are shown. The count of the others is said, never hidden. */
export const SHOWN_SPLITS = 3;

const JOIN = " + ";

/**
 * A word that was found through its stem: the cut (prefix, stem, tails) and the reading of the stem with its meanings and
 * references. Every cut is flagged: it comes from a table of convention that no reader of Lontara has reviewed, and the
 * meaning is the meaning of the stem. The meaning of an affix is shown with the label "convention".
 */
export function SplitItem({ split, entries }: { split: LookupSplit; entries: NonNullable<Lookup["entries"]> }) {
  const t = useT();
  const lang = useLang();
  const top = split.candidates[0];
  const stem = split.carrier ? `(a)${split.stem.slice(1)}` : split.stem;
  const piece = (p: AffixPiece) => {
    const label = `(${pieceMeaning(lang, p)}, ${t("split.convention")})`;
    return (
    <span className="split-piece">
      <span lang="und" className="t-latin">
        {pieceText(p)}
      </span>{" "}
      <span className="t-detail">{label}</span>
    </span>
    );
  };
  const prefix = split.pieces.filter((p) => p.position === "prefix");
  const tails = split.pieces.filter((p) => p.position === "tail");
  return (
    <li className="split">
      <p className="split-head">
        <TierIcon tier={split.tier} note={t("split.tip")} />
        <span className="t-detail">{t("split.title")}</span>
      </p>
      <p className="split-cut">
        {prefix.map((p) => (
          <span key={`${p.position}-${p.form}`}>
            {piece(p)}
            {JOIN}
          </span>
        ))}
        <span className="t-latin split-stem" lang="und">
          {stem}
        </span>
        {tails.map((p) => (
          <span key={`${p.position}-${p.form}`}>
            {JOIN}
            {piece(p)}
          </span>
        ))}
      </p>
      {top ? (
        <ul className="reading-list">
          <CandidateRow candidate={top} entries={entries} />
        </ul>
      ) : null}
    </li>
  );
}

/**
 * What a typed Latin word means, from the lexicon: the entries of the spelling as typed (matched with the spelling of the
 * dictionary first, then with the modern spelling, q ignored), or, when there are none, the splits into a stem with
 * entries and affixes. When nothing is found it says so. Everything is flagged.
 */
export function LookupView({ lookup }: { lookup: Lookup | undefined }) {
  const t = useT();
  if (!lookup) return null;
  if (lookup.status === "unavailable") {
    return <p className="t-detail lookup-note">{t("lookup.unavailable")}</p>;
  }
  const candidates = lookup.candidates ?? [];
  const splits = lookup.splits ?? [];
  const entries = lookup.entries ?? {};
  if (candidates.length === 0 && splits.length === 0) {
    return <p className="t-detail lookup-note">{t("lookup.none")}</p>;
  }
  const total = lookup.splits_total ?? splits.length;
  return (
    <section className="block lookup">
      <h4 className="block-title t-label">{t("lookup.title")}</h4>
      {candidates.length > 0 && lookup.level ? (
        <>
          <p className="t-detail lookup-note">{t(`lookup.level.${lookup.level}`)}</p>
          <ReadingList word={{ candidates, entries, truncated: Boolean(lookup.truncated), total_candidates: candidates.length }} />
        </>
      ) : (
        <>
          <ul className="split-list">
            {splits.slice(0, SHOWN_SPLITS).map((split, i) => (
              <SplitItem key={`${i}-${split.stem}`} split={split} entries={entries} />
            ))}
          </ul>
          {total > SHOWN_SPLITS ? <p className="t-detail">{t("split.hidden", { n: total - SHOWN_SPLITS })}</p> : null}
        </>
      )}
    </section>
  );
}
