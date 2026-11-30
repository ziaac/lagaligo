import { Link } from "react-router";
import { useLang, useT } from "~/i18n/context";
import { type LineMatch, lineHref, matchLine, type PageText } from "~/lib/lineMatch";
import { useManuscriptIndex, usePageText } from "~/lib/manuscript";
import type { Query } from "~/lib/translate";

/** The box for a match: where the line is, the reading of the 2017 edition, and the link. No translation of it. */
export function LineMatchView({ match }: { match: LineMatch }) {
  const t = useT();
  const lang = useLang();
  return (
    <aside className="line-match" aria-label={t("match.title", { page: match.page, line: match.number })}>
      <p className="line-match-title">{t("match.title", { page: match.page, line: match.number })}</p>
      <p className="t-detail">
        {t("match.edition")} <span lang="und">{match.edition}</span>
      </p>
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
  const text = usePageText<PageText>(index.kind === "ok" ? index.page.page_id : undefined);
  if (text.kind !== "ok") return null;
  const match = matchLine(query.mode, query.text, text.page);
  return match ? <LineMatchView match={match} /> : null;
}
