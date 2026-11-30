import { useMemo } from "react";
import { useSearchParams } from "react-router";
import { Breadcrumbs } from "~/components/Breadcrumbs";
import { FeedbackForm, type ContextState } from "~/components/FeedbackForm";
import { useLang, useT } from "~/i18n/context";
import { t as translate } from "~/i18n";
import { describeContext, parseFeedbackQuery, type PageText } from "~/lib/feedback";
import { usePageText } from "~/lib/manuscript";
import type { Route } from "./+types/feedback";

export function meta({ params }: Route.MetaArgs) {
  const lang = params.lang === "id" ? "id" : "en";
  return [{ title: `${translate(lang, "nav.feedback")} | ${translate(lang, "site.name")}` }];
}

export default function Feedback() {
  const t = useT();
  const lang = useLang();
  const [params] = useSearchParams();
  const query = useMemo(() => parseFeedbackQuery(params), [params]);
  const pageText = usePageText<PageText>(query.context?.page_id);

  let contextState: ContextState = { kind: "none" };
  if (query.context) {
    if (pageText.kind === "loading" || pageText.kind === "idle") {
      contextState = { kind: "loading" };
    } else if (pageText.kind === "unavailable") {
      contextState = pageText.code === "page_not_found" ? { kind: "missing" } : { kind: "unavailable" };
    } else {
      const summary = describeContext(pageText.page, query.context);
      contextState = summary ? { kind: "ok", context: query.context, summary } : { kind: "missing" };
    }
  }
  const initialKind = query.kind ?? (query.context ? "reading" : "suggestion");
  // A new context in the URL gives a new form, so an old state never mixes with a new place.
  const formKey = params.toString();

  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home"), to: `/${lang}` }, { label: t("nav.feedback") }]} />
      <h1>{t("nav.feedback")}</h1>
      <FeedbackForm key={formKey} initialKind={initialKind} contextState={contextState} />
    </>
  );
}
