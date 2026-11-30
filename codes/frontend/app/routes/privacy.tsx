import { Breadcrumbs } from "~/components/Breadcrumbs";
import { DocSection } from "~/components/DocSection";
import { useLang, useT } from "~/i18n/context";
import { LANG_COOKIE_MAX_AGE, t as translate } from "~/i18n";
import { ATTEMPT_HOURS, FEEDBACK_FIELDS } from "~/lib/limits";
import type { Route } from "./+types/privacy";

export function meta({ params }: Route.MetaArgs) {
  const lang = params.lang === "id" ? "id" : "en";
  return [{ title: `${translate(lang, "nav.privacy")} | ${translate(lang, "site.name")}` }];
}

const COOKIE_DAYS = LANG_COOKIE_MAX_AGE / (24 * 60 * 60);

/** What the feedback form stores and what it does not. Every statement is checked against the code by a test. */
export default function Privacy() {
  const t = useT();
  const lang = useLang();
  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home"), to: `/${lang}` }, { label: t("nav.privacy") }]} />
      <h1>{t("nav.privacy")}</h1>
      <DocSection title={t("privacy.stored.title")}>
        <ul className="plain-list doc-list">
          {FEEDBACK_FIELDS.map((field) => (
            <li key={field}>{t(`privacy.field.${field}`)}</li>
          ))}
        </ul>
      </DocSection>
      <DocSection title={t("privacy.not.title")}>
        <p>{t("privacy.not.text")}</p>
      </DocSection>
      <DocSection title={t("privacy.limit.title")}>
        <p>{t("privacy.limit.text", { hours: ATTEMPT_HOURS })}</p>
      </DocSection>
      <DocSection title={t("privacy.keep.title")}>
        <p>{t("privacy.keep.text")}</p>
      </DocSection>
      <DocSection title={t("privacy.cookie.title")}>
        <p>{t("privacy.cookie.text", { days: COOKIE_DAYS })}</p>
      </DocSection>
    </>
  );
}
