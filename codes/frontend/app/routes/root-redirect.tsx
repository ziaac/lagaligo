import { redirect } from "react-router";
import { resolveLanguage } from "~/i18n";
import type { Route } from "./+types/root-redirect";

export function loader({ request }: Route.LoaderArgs) {
  const lang = resolveLanguage(request.headers.get("cookie"));
  return redirect(`/${lang}`);
}