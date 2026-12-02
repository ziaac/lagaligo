import { useId, useState } from "react";
import { InfoTip } from "~/components/InfoTip";
import { SoundControl } from "~/components/SoundControl";
import { SoundingText } from "~/components/SoundingText";
import { ReadingSpelling } from "~/components/ReadingSpelling";
import { ReferenceLine } from "~/components/ReferenceLine";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import type { EntryInfo, SearchCandidate, SearchWord } from "~/lib/api";
import { MAX_MEANINGS, glossTexts, readingSentences, references } from "~/lib/reading";

/** The Bugis words of one searched word that are shown at once. The others are behind "see all". */
export const SHOWN_BUGIS_WORDS = 5;

/**
 * One Bugis word of the lexicon, on one line like a dictionary: the modern spelling in bold and the Matthes spelling small
 * and muted, the Lontara of the spelling (written by the engine), and the tier icon. Under it, one small muted line with the
 * Dutch headwords and printed pages of the entries that gave the word. Between them, the meanings of those entries in the language of
 * the page, in italics on one line, so that "tidak mau" (téya) is seen as what it means. The strength of the evidence is in the
 * tooltip of the tier icon.
 */
export function SearchRow({ candidate, entries }: { candidate: SearchCandidate; entries: Record<string, EntryInfo> }) {
  const t = useT();
  const lang = useLang();
  const [open, setOpen] = useState(false);
  const controls = useId();
  const group = useId();
  const refs = references(candidate, entries);
  const glosses = glossTexts(lang, candidate, entries);
  const expandable = glosses.length > MAX_MEANINGS || refs.length > MAX_MEANINGS;
  const toggle = expandable ? (
    <button type="button" className="link-button" aria-expanded={open} aria-controls={controls} onClick={() => setOpen((o) => !o)}>
      {open ? t("decode.meaning.less") : t("decode.meaning.all", { n: Math.max(glosses.length, refs.length) })}
    </button>
  ) : null;
  return (
    <li className="reading search-row" id={controls}>
      <p className="reading-head">
        <ReadingSpelling candidate={candidate} className="reading-latin" />
        {candidate.lontara ? (
          <span className="search-lontara">
            <span className="t-detail">{t("search.lontara")}</span>
            <SoundingText group={group} text={candidate.lontara} large />
            <SoundControl id={group} parts={[{ group, text: candidate.lontara }]} />
          </span>
        ) : (
          <span className="t-detail">{t("search.lontara.none")}</span>
        )}
        <TierIcon tier={candidate.tier} note={readingSentences(lang, candidate).join(" ")} />
      </p>
      {glosses.length > 0 ? (
        <p className="t-gloss reading-meanings">
          {(open ? glosses : glosses.slice(0, MAX_MEANINGS)).join("; ")} {toggle}
        </p>
      ) : null}
      <ReferenceLine refs={open ? refs : refs.slice(0, MAX_MEANINGS)}>{glosses.length === 0 ? toggle : null}</ReferenceLine>
    </li>
  );
}

/**
 * The answer for one searched word: the word, a note when the match is only a piece of longer words, and the Bugis words
 * strongest first (five, then "see all"). A word with no match says so. A cut by the limit of the backend is said too.
 */
export function SearchWordCard({ word, index }: { word: SearchWord; index: number }) {
  const t = useT();
  const lang = useLang();
  const [open, setOpen] = useState(false);
  const listId = useId();
  const shown = open ? word.candidates : word.candidates.slice(0, SHOWN_BUGIS_WORDS);
  const hidden = word.candidates.length - SHOWN_BUGIS_WORDS;
  return (
    <article className="result-card word-card">
      <header className="result-head">
        <span className="t-label">{t("read.word.number", { n: index + 1 })}</span>
        <span className="latin-large t-latin" lang={lang}>
          {word.input}
        </span>
        <TierIcon tier={word.tier} />
      </header>
      {word.match === "none" ? <p className="t-detail lookup-note">{t("search.none")}</p> : null}
      {word.match === "partial" ? (
        <p className="notice notice-warn" role="note">
          {t("search.partial", { word: word.input })}
        </p>
      ) : null}
      {word.candidates.length > 0 ? (
        <div className="reading-block">
          <ul className="reading-list" id={listId}>
            {shown.map((candidate) => (
              <SearchRow key={candidate.latin} candidate={candidate} entries={word.entries} />
            ))}
          </ul>
          {hidden > 0 ? (
            <div className="others">
              <button type="button" className="link-button" aria-expanded={open} aria-controls={listId} onClick={() => setOpen((o) => !o)}>
                {open ? t("decode.meaning.less") : t("decode.meaning.all", { n: word.candidates.length })}
              </button>
            </div>
          ) : null}
          {word.truncated ? (
            <p className="t-detail" aria-live="polite">
              {t("search.cut", { shown: word.candidates.length, total: word.total_candidates })}
            </p>
          ) : null}
        </div>
      ) : null}
    </article>
  );
}

/**
 * All searched words of a text: one heading whose (i) holds the sentence about the glosses and about word search, then
 * one card per word, in the order typed.
 */
export function SearchResults({ words }: { words: SearchWord[] }) {
  const t = useT();
  return (
    <>
      <h3 className="readings-heading">
        {t("search.results.title")} <InfoTip text={t("search.note")} />
      </h3>
      {words.map((word, i) => (
        <SearchWordCard key={`${i}-${word.input}`} word={word} index={i} />
      ))}
    </>
  );
}
