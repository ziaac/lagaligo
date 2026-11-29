import { Link } from "react-router";
import { LANGS, switchPath, t, type Lang } from "~/i18n";

type Props = { current: Lang; pathname: string; search: string; hash: string };

/** One switch for every page. Same page, other language, query kept. */
export function LanguageSwitch({ current, pathname, search, hash }: Props) {
  return (
    <nav className="lang-switch" aria-label={t(current, "nav.language")}>
      {LANGS.map((lang) =>
        lang === current ? (
          <span key={lang} className="lang-option is-current" aria-current="true" lang={lang}>
            {t(lang, `lang.${lang}`)}
          </span>
        ) : (
          <Link key={lang} className="lang-option" to={switchPath(pathname, search, lang, hash)} lang={lang} hrefLang={lang}>
            {t(lang, `lang.${lang}`)}
          </Link>
        ),
      )}
    </nav>
  );
}