import { Link } from "react-router";
import type { Lang } from "~/i18n";
import { useT } from "~/i18n/context";

/** The links shown at the bottom of every page under /:lang. Each link keeps the language of the URL. */
export const FOOTER_LINKS = [
  { path: "disclaimer", key: "nav.disclaimer" },
  { path: "privacy", key: "nav.privacy" },
  { path: "feedback", key: "nav.feedback" },
] as const;

/** The one footer of the site, used once by the language layout. */
export function SiteFooter({ lang }: { lang: Lang }) {
  const t = useT();
  return (
    <footer className="site-footer">
      <nav aria-label={t("footer.label")}>
        <ul className="footer-links">
          {FOOTER_LINKS.map((link) => (
            <li key={link.path}>
              <Link to={`/${lang}/${link.path}`}>{t(link.key)}</Link>
            </li>
          ))}
        </ul>
      </nav>
    </footer>
  );
}
