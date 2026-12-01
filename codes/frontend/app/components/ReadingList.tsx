import { useId, useState } from "react";
import { CandidateRow } from "~/components/CandidateRow";
import { useT } from "~/i18n/context";
import type { DecodeWord } from "~/lib/api";
import { readingText, splitReadings } from "~/lib/reading";

/**
 * The readings of one word: at most 3 (the ones with lexicon evidence, or the top reading when none has), then a button
 * "N other spellings" that shows every remaining reading in one comma-separated line. A cut by the cap of the engine is
 * always said, outside the button, because a cut must never be silent. Used by the word card and by the menu of the
 * manuscript page, so that both show the same thing.
 */
export function ReadingList({
  word,
  initiallyOpen = false,
}: {
  word: Pick<DecodeWord, "candidates" | "entries" | "truncated" | "total_candidates">;
  initiallyOpen?: boolean;
}) {
  const t = useT();
  const [open, setOpen] = useState(initiallyOpen);
  const listId = useId();
  const { shown, others } = splitReadings(word.candidates);
  return (
    <div className="reading-block">
      <ul className="reading-list">
        {shown.map((candidate) => (
          <CandidateRow key={candidate.latin} candidate={candidate} entries={word.entries} initiallyOpen={initiallyOpen} />
        ))}
      </ul>
      {others.length > 0 ? (
        <div className="others">
          <button type="button" className="link-button" aria-expanded={open} aria-controls={listId} onClick={() => setOpen((o) => !o)}>
            {others.length === 1 ? t("decode.others.one") : t("decode.others.many", { n: others.length })}
          </button>
          {open ? (
            <p id={listId} className="others-list t-detail" lang="und">
              {others.map(readingText).join(", ")}
            </p>
          ) : null}
        </div>
      ) : null}
      {word.truncated ? (
        <p className="t-detail" aria-live="polite">
          {t("decode.shown.cut", { shown: word.candidates.length, total: word.total_candidates })}
        </p>
      ) : null}
    </div>
  );
}
