import { useCallback } from "react";
import { Link, useSearchParams } from "react-router";
import { Breadcrumbs } from "~/components/Breadcrumbs";
import { DecodedResults } from "~/components/DecodeResultView";
import { EncodeResultView } from "~/components/EncodeResultView";
import { LineMatchBox } from "~/components/LineMatchBox";
import { SkeletonResult } from "~/components/Skeleton";
import { TranslatorForm } from "~/components/TranslatorForm";
import { useLang, useT } from "~/i18n/context";
import { t as translate } from "~/i18n";
import { MAX_CHARS, MAX_WORDS, buildQuery, parseQuery } from "~/lib/translate";
import { useTranslation } from "~/lib/use-translation";
import type { Route } from "./+types/translate";

export function meta({ params }: Route.MetaArgs) {
  const lang = params.lang === "id" ? "id" : "en";
  return [{ title: `${translate(lang, "translate.title")} | ${translate(lang, "site.name")}` }];
}

export default function Translate() {
  const t = useT();
  const lang = useLang();
  const [params, setParams] = useSearchParams();
  const query = parseQuery(params);
  const state = useTranslation(query);

  const onSubmit = useCallback(
    (next: { mode: "latin" | "lontara"; text: string }) => setParams(buildQuery(next)),
    [setParams],
  );

  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home"), to: `/${lang}` }, { label: t("nav.translator") }]} />
      <div className="page-title-row">
        <h1>{t("translate.title")}</h1>
        <Link className="link-button" to={`/${lang}/disclaimer`}>
          {t("nav.disclaimer")}
        </Link>
      </div>
      <TranslatorForm query={query} onSubmit={onSubmit} />

      <section className="results" aria-live="polite" aria-labelledby="result-title">
        <h2 id="result-title">{t("translate.result.title")}</h2>
        {state.kind === "idle" ? <p className="muted">{t("translate.idle")}</p> : null}
        {state.kind === "loading" ? <SkeletonResult /> : null}
        {state.kind === "error" ? (
          <div className="notice notice-oos" role="alert">
            <strong>{t("translate.error.title")}</strong>
            <p className="notice-text">{t(`error.api.${state.code}`, { chars: MAX_CHARS, words: MAX_WORDS })}</p>
          </div>
        ) : null}
        {state.kind === "encoded" || state.kind === "decoded" ? <LineMatchBox query={query} /> : null}
        {state.kind === "encoded" ? state.words.map((word, i) => <EncodeResultView key={`${i}-${word.input}`} word={word} index={i} />) : null}
        {state.kind === "decoded" ? <DecodedResults words={state.words} /> : null}
      </section>

    </>
  );
}
