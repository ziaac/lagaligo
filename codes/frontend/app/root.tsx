import { isRouteErrorResponse, Links, Meta, Outlet, Scripts, ScrollRestoration, useParams } from "react-router";
import { isLang, t, DEFAULT_LANG } from "~/i18n";
import type { Route } from "./+types/root";
import { ScrollIndicators } from "~/components/ScrollIndicators";
import "./app.css";

export function Layout({ children }: { children: React.ReactNode }) {
  const { lang } = useParams();
  return (
    <html lang={isLang(lang) ? lang : DEFAULT_LANG}>
      <head>
        <meta charSet="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <Meta />
        <Links />
      </head>
      <body>
        {children}
        <ScrollIndicators />
        <ScrollRestoration />
        <Scripts />
      </body>
    </html>
  );
}

export default function App() {
  return <Outlet />;
}

export function ErrorBoundary({ error }: Route.ErrorBoundaryProps) {
  const { lang: param } = useParams();
  const lang = isLang(param) ? param : DEFAULT_LANG;
  const notFound = isRouteErrorResponse(error) && error.status === 404;
  return (
    <main className="page">
      <h1>{t(lang, "error.title")}</h1>
      <p>{notFound ? t(lang, "error.notfound") : t(lang, "error.generic")}</p>
    </main>
  );
}