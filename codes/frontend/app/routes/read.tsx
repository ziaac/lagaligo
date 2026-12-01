import { useCallback } from "react";
import { Link, useSearchParams } from "react-router";
import { Breadcrumbs } from "~/components/Breadcrumbs";
import { InfoTip } from "~/components/InfoTip";
import { DecodedResults } from "~/components/DecodeResultView";
import { EncodeResultView } from "~/components/EncodeResultView";
import { SearchResults } from "~/components/SearchResults";
import { SoundNote } from "~/components/SoundControl";
import { LineMatchBox } from "~/components/LineMatchBox";
import { SkeletonResult } from "~/components/Skeleton";
import { ReaderForm } from "~/components/ReaderForm";
import { useLang, useT } from "~/i18n/context";
import { t as translate } from "~/i18n";
import { MAX_CHARS, MAX_WORDS, type Query, buildQuery, parseQuery } from "~/lib/reader";
import { useReading } from "~/lib/use-reading";
import type { Route } from "./+types/read";

export function meta({ params }: Route.MetaArgs) {
  const lang = params.lang === "id" ? "id" : "en";
  return [{ title: `${translate(lang, "read.title")} | ${translate(lang, "site.name")}` }];
}

export default function Reader() {
  const t = useT();
  const lang = useLang();
  const [params, setParams] = useSearchParams();
  const query = parseQuery(params);
  const state = useReading(query, lang);

  const onSubmit = useCallback(
    (next: Query) => setParams(buildQuery(next)),
    [setParams],
  );

  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home"), to: `/${lang}` }, { label: t("nav.reader") }]} />
      <div className="page-title-row">
        <h1>{t("read.title")}</h1>
        <Link className="link-button" to={`/${lang}/disclaimer`}>
          {t("nav.disclaimer")}
        </Link>
      </div>
      <p className="notice notice-fixed reader-note" role="note">
        {t("read.note")} <InfoTip text={t("read.note.tip")} />
      </p>
      <ReaderForm query={query} onSubmit={onSubmit} />

      <section className="results" aria-live="polite" aria-labelledby="result-title">
        <h2 id="result-title">{t("read.result.title")}</h2>
        {state.kind === "idle" ? <p className="muted">{t("read.idle")}</p> : null}
        {state.kind === "loading" ? <SkeletonResult /> : null}
        {state.kind === "error" ? (
          <div className="notice notice-oos" role="alert">
            <strong>{t("read.error.title")}</strong>
            <p className="notice-text">{t(`error.api.${state.code}`, { chars: MAX_CHARS, words: MAX_WORDS })}</p>
          </div>
        ) : null}
        {state.kind === "encoded" || state.kind === "decoded" ? <LineMatchBox query={query} /> : null}
        {state.kind === "encoded" || state.kind === "decoded" || state.kind === "searched" ? <SoundNote /> : null}
        {state.kind === "encoded" ? state.words.map((word, i) => <EncodeResultView key={`${i}-${word.input}`} word={word} index={i} />) : null}
        {state.kind === "decoded" ? <DecodedResults words={state.words} /> : null}
        {state.kind === "searched" ? <SearchResults words={state.words} /> : null}
      </section>

    </>
  );
}
