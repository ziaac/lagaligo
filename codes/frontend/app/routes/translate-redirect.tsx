import { redirect } from "react-router";
import { isLang } from "~/i18n";
import type { Route } from "./+types/translate-redirect";

/**
 * The page "translate" is now "read" (the Words and sentences page). The old address answers with a permanent redirect and keeps
 * the query, so that a shared link (`?mode=lontara&text=...`) still opens the same text.
 */
export function loader({ params, request }: Route.LoaderArgs) {
  if (!isLang(params.lang)) throw new Response(null, { status: 404 });
  return redirect(`/${params.lang}/read${new URL(request.url).search}`, 301);
}

/** The loader always redirects, so there is nothing to show. */
export default function TranslateRedirect() {
  return null;
}
