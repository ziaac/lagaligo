import { InfoTip } from "~/components/InfoTip";
import { SkeletonRows } from "~/components/Skeleton";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import { useVerses } from "~/lib/manuscript";
import { type VersesFile, englishOf, lineEnglish, lineTranslation, versesForLine } from "~/lib/verses";

/**
 * The verses of the edition that fall on a line: the Bugis text, and under it the Indonesian translation in italics.
 * The Indonesian is shown as printed. On the English pages, when the page has an English file, the English (a machine
 * translation of that Indonesian, flagged) is shown in its place and the Indonesian stays under it, small.
 * It is per verse, not per word, and it is not compared with the Matthes spelling or with the readings of the app.
 * A verse on two lines appears on both, with a small note. Used by the menu of the manuscript page and by the box of the
 * Words and sentences page, so that both show the same thing.
 */
export function VerseView({ file, lineNumber }: { file: VersesFile; lineNumber: number }) {
  const t = useT();
  const lang = useLang();
  const { title, verses } = versesForLine(file, lineNumber);
  if (!title && verses.length === 0) return null;
  const english = lang === "en" && file.english ? file.english : null;
  const translated = (id: string, en: string | null) =>
    english && en ? (
      <>
        <p className="verse-en t-gloss" lang="en">
          {en}
        </p>
        <p className="verse-id t-detail" lang="id">
          {id}
        </p>
      </>
    ) : (
      <p className="verse-id t-gloss" lang="id">
        {id}
      </p>
    );
  return (
    <section className="verse-box">
      <h3 className="t-label">
        {english ? t("verse.label.en") : t("verse.label")}
        {english ? <TierIcon tier="flagged" note={t("verse.en.tip")} /> : null} <InfoTip text={t("verse.tip")} />
      </h3>
      {title ? (
        <div className="verse">
          <p className="t-detail">{t("verse.title")}</p>
          <p className="verse-bugis" lang="und">
            {title.bugis}
          </p>
          {translated(title.id, english?.title ?? null)}
        </div>
      ) : null}
      {verses.map(({ verse, notes }) => (
        <div key={verse.n} className="verse">
          <p className="t-detail">{t("verse.n", { n: verse.n })}</p>
          <p className="verse-bugis" lang="und">
            {verse.bugis}
          </p>
          {translated(verse.id, englishOf(file, verse.n))}
          {notes.map((note) => (
            <p key={`${note.kind}-${note.line}`} className="t-detail verse-note">
              {t(note.kind === "continues_on" ? "verse.continues_on" : "verse.continues_from", { n: note.line })}
            </p>
          ))}
        </div>
      ))}
    </section>
  );
}

/** Fetches the verses of the page and shows those of one line. A failure is logged by the hook and said in one line. */
export function VerseBox({ pageId, lineNumber }: { pageId: string; lineNumber: number }) {
  const t = useT();
  const state = useVerses(pageId);
  if (state.kind === "loading") return <SkeletonRows rows={2} />;
  if (state.kind === "unavailable") return <p className="t-detail">{t("verse.unavailable")}</p>;
  if (state.kind !== "ok") return null;
  return <VerseView file={state.page} lineNumber={lineNumber} />;
}

/**
 * The small muted line under the meaning of a word or a phrase: "Line 3: <translation of the verses of the line>". On the
 * English pages it is the English of the line, flagged, when the page has it; otherwise the Indonesian, labelled as such.
 */
export function VerseLineView({ file, lineNumber }: { file: VersesFile; lineNumber: number }) {
  const t = useT();
  const lang = useLang();
  const english = lang === "en" ? lineEnglish(file, lineNumber) : null;
  if (english) {
    return (
      <p className="t-detail verse-line">
        {t("verse.line.en", { n: lineNumber })} <TierIcon tier="flagged" note={t("verse.en.tip")} /> <span lang="en">{english}</span>
      </p>
    );
  }
  const text = lineTranslation(file, lineNumber);
  if (!text) return null;
  return (
    <p className="t-detail verse-line">
      {t("verse.line", { n: lineNumber })}{" "}
      <span lang="id">{text}</span>
    </p>
  );
}

/** The same, fetched. While it loads or when it is not available nothing is shown (the hook logs the cause). */
export function VerseLine({ pageId, lineNumber }: { pageId: string; lineNumber: number }) {
  const state = useVerses(pageId);
  return state.kind === "ok" ? <VerseLineView file={state.page} lineNumber={lineNumber} /> : null;
}
