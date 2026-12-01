import { Link } from "react-router";
import { VerseView } from "~/components/VerseBox";
import { useLang, useT } from "~/i18n/context";
import { type LineMatch, lineHref, matchLine, type PageText } from "~/lib/lineMatch";
import { useManuscriptIndex, usePageText, useVerses } from "~/lib/manuscript";
import type { Query } from "~/lib/reader";
import type { VersesFile } from "~/lib/verses";

/**
 * The box for a match: where the line is, the reading of the 2017 edition, the verses of the edition on that line with
 * their Indonesian translation (the same component as the manuscript page), and the link. The translation is of the
 * verse, not of the typed words, and the (i) of the verses says so.
 */
export function LineMatchView({ match, verses }: { match: LineMatch; verses?: VersesFile | null }) {
  const t = useT();
  const lang = useLang();
  return (
    <aside className="line-match" aria-label={t("match.title", { page: match.page, line: match.number })}>
      <p className="line-match-title">{t("match.title", { page: match.page, line: match.number })}</p>
      <p className="t-detail">
        {t("match.edition")} <span lang="und">{match.edition}</span>
      </p>
      {verses ? <VerseView file={verses} lineNumber={match.number} /> : null}
      <Link className="link-button" to={lineHref(lang, match)}>
        {t("match.link")}
      </Link>
    </aside>
  );
}

/**
 * Shows the box when the text of the query equals a line of the demo page. The page text comes from the cheap text
 * endpoint (no Engine reading). When the page is not available the box is not shown, and the hooks log why.
 */
export function LineMatchBox({ query }: { query: Query }) {
  const index = useManuscriptIndex();
  const pageId = index.kind === "ok" ? index.page.page_id : undefined;
  const text = usePageText<PageText>(pageId);
  const verses = useVerses(pageId);
  if (text.kind !== "ok") return null;
  const match = matchLine(query.mode, query.text, text.page);
  // The verses may be absent or broken. The box then shows the line without them (the hook logs why).
  return match ? <LineMatchView match={match} verses={verses.kind === "ok" ? verses.page : null} /> : null;
}
