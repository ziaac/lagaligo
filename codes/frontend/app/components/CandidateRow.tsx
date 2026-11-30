import { useId, useState } from "react";
import { ReadingSpelling } from "~/components/ReadingSpelling";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import type { Candidate, EntryInfo } from "~/lib/api";
import { MAX_MEANINGS, glossTexts, hasEvidenceWithoutGloss, notWrittenLine, readingSentences, references } from "~/lib/reading";

/**
 * One possible reading, as it is shown in a word card and in the menu of the manuscript page:
 * the reading in bold with its tier icon; the meanings of the dictionary entries in italics on one line, separated by
 * semicolons ("see all" when there are more than 5); what Lontara does not write, as one small line; and, last, a
 * small muted reference line with the Dutch headwords and printed pages (the only place for them).
 * The strength of the evidence, how each entry was read, its Latin confidence and weight are in the tooltip of the tier
 * icon. A reading has no card of its own: the word is the card.
 */
export function CandidateRow({
  candidate,
  entries,
  initiallyOpen = false,
}: {
  candidate: Candidate;
  entries: Record<string, EntryInfo>;
  /** Starts with the full meaning and reference lists. Only the tests need it. */
  initiallyOpen?: boolean;
}) {
  const t = useT();
  const lang = useLang();
  const [open, setOpen] = useState(initiallyOpen);
  const controls = useId();
  const glosses = glossTexts(lang, candidate, entries);
  const refs = references(candidate, entries);
  const expandable = glosses.length > MAX_MEANINGS || refs.length > MAX_MEANINGS;
  const shownGlosses = open ? glosses : glosses.slice(0, MAX_MEANINGS);
  const shownRefs = open ? refs : refs.slice(0, MAX_MEANINGS);
  const notWritten = notWrittenLine(lang, candidate.omitted);
  const toggle = expandable ? (
    <button type="button" className="link-button" aria-expanded={open} aria-controls={controls} onClick={() => setOpen((o) => !o)}>
      {open ? t("decode.meaning.less") : t("decode.meaning.all", { n: Math.max(glosses.length, refs.length) })}
    </button>
  ) : null;
  return (
    <li className="reading" id={controls}>
      <p className="reading-head">
        <ReadingSpelling candidate={candidate} className="reading-latin" />
        <TierIcon tier={candidate.tier} note={readingSentences(lang, candidate).join(" ")} />
      </p>
      {glosses.length > 0 ? (
        <p className="t-gloss reading-meanings">
          {shownGlosses.join("; ")} {toggle}
        </p>
      ) : hasEvidenceWithoutGloss(lang, candidate, entries) ? (
        <p className="t-gloss t-detail reading-meanings">{t("gloss.none")}</p>
      ) : null}
      {notWritten ? <p className="reading-notwritten t-detail">{notWritten}</p> : null}
      {refs.length > 0 ? (
        <p className="reading-ref t-detail">
          {t("decode.ref.label")}{" "}
          {shownRefs.map((ref, i) => (
            <span key={ref.id}>
              {i > 0 ? " \u00b7 " : null}
              <span lang="nl">{ref.headword}</span>{ref.page !== null ? `, ${t("decode.ref.page", { page: ref.page })}` : null}
            </span>
          ))}
          {glosses.length === 0 ? toggle : null}
        </p>
      ) : null}
    </li>
  );
}
