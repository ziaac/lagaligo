import { InfoTip } from "~/components/InfoTip";
import { SkeletonRows } from "~/components/Skeleton";
import { useT } from "~/i18n/context";
import { useVerses } from "~/lib/manuscript";
import { type VersesFile, lineTranslation, versesForLine } from "~/lib/verses";

/**
 * The verses of the edition that fall on a line: the Bugis text, and under it the Indonesian translation in italics.
 * The translation is shown as printed. It stays Indonesian in the English UI and is never translated by a machine.
 * It is per verse, not per word, and it is not compared with the Matthes spelling or with the readings of the app.
 * A verse on two lines appears on both, with a small note. Used by the menu of the manuscript page and by the box of the
 * Words and sentences page, so that both show the same thing.
 */
export function VerseView({ file, lineNumber }: { file: VersesFile; lineNumber: number }) {
  const t = useT();
  const { title, verses } = versesForLine(file, lineNumber);
  if (!title && verses.length === 0) return null;
  return (
    <section className="verse-box">
      <h3 className="t-label">
        {t("verse.label")} <InfoTip text={t("verse.tip")} />
      </h3>
      {title ? (
        <div className="verse">
          <p className="t-detail">{t("verse.title")}</p>
          <p className="verse-bugis" lang="und">
            {title.bugis}
          </p>
          <p className="verse-id t-gloss" lang="id">
            {title.id}
          </p>
        </div>
      ) : null}
      {verses.map(({ verse, notes }) => (
        <div key={verse.n} className="verse">
          <p className="t-detail">{t("verse.n", { n: verse.n })}</p>
          <p className="verse-bugis" lang="und">
            {verse.bugis}
          </p>
          <p className="verse-id t-gloss" lang="id">
            {verse.id}
          </p>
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

/** The small muted line under the meaning of a word or a phrase: "Line 3: <translation of the verses of the line>". */
export function VerseLineView({ file, lineNumber }: { file: VersesFile; lineNumber: number }) {
  const t = useT();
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
