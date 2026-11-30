import { Link, Outlet, data, useLocation } from "react-router";
import { LanguageSwitch } from "~/components/LanguageSwitch";
import { SiteFooter } from "~/components/SiteFooter";
import { LangProvider, useT } from "~/i18n/context";
import { isLang, langCookie } from "~/i18n";
import type { Route } from "./+types/lang-layout";

export function loader({ params }: Route.LoaderArgs) {
  if (!isLang(params.lang)) {
    throw new Response(null, { status: 404 });
  }
  // Remember the language of the URL in the browser.
  return data({ lang: params.lang }, { headers: { "Set-Cookie": langCookie(params.lang) } });
}

function Header({ lang }: { lang: "en" | "id" }) {
  const t = useT();
  const { pathname, search, hash } = useLocation();
  return (
    <header className="site-header">
      {/* The home page shows the logo in its centre, so its header has no name. */}
      {pathname.replace(/\/$/, "") === `/${lang}` ? (
        <span />
      ) : (
        <Link to={`/${lang}`} className="site-name">
          {t("site.name")}
        </Link>
      )}
      <LanguageSwitch current={lang} pathname={pathname} search={search} hash={hash} />
    </header>
  );
}

export default function LangLayout({ loaderData }: Route.ComponentProps) {
  const { lang } = loaderData;
  return (
    <LangProvider value={lang}>
      <Header lang={lang} />
      <main className="page">
        <Outlet />
      </main>
      <SiteFooter lang={lang} />
    </LangProvider>
  );
}