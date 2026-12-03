import { Breadcrumbs } from "~/components/Breadcrumbs";
import { DocSection } from "~/components/DocSection";
import { SkeletonRows } from "~/components/Skeleton";
import { useLang, useT } from "~/i18n/context";
import { t as translate, type MessageKey } from "~/i18n";
import { THRESHOLDS } from "~/lib/limits";
import { useManuscriptIndex, type PageSummary, type VolumeEntry } from "~/lib/manuscript";
import { pageRuns, volumeFacts } from "~/lib/volume";
import type { Route } from "./+types/disclaimer";

export function meta({ params }: Route.MetaArgs) {
  const lang = params.lang === "id" ? "id" : "en";
  return [{ title: `${translate(lang, "nav.disclaimer")} | ${translate(lang, "site.name")}` }];
}

/**
 * The sections of the page, in the order of the spec (requirement 4.2). Every statement comes from a source
 * named in design section 7.6. The provenance of the page itself is read from the Page file through the API.
 */
export const SECTIONS: { title: MessageKey; items: MessageKey[] }[] = [
  { title: "disclaimer.app.title", items: ["disclaimer.app.purpose", "disclaimer.app.engine"] },
  {
    title: "disclaimer.data.title",
    items: [
      "disclaimer.data.method",
      "disclaimer.data.boxes",
      "disclaimer.data.models",
      "disclaimer.data.home_claim",
      "disclaimer.data.lexicon",
      "disclaimer.data.letters",
      "disclaimer.data.audio",
      "disclaimer.data.prepared",
    ],
  },
  {
    title: "disclaimer.unvalidated.title",
    items: [
      "disclaimer.unvalidated.audit",
      "disclaimer.unvalidated.page",
      "disclaimer.unvalidated.letters",
      "disclaimer.unvalidated.va",
      "disclaimer.unvalidated.table",
      "disclaimer.unvalidated.glyphs",
      "disclaimer.unvalidated.thresholds",
    ],
  },
  {
    title: "disclaimer.claims.title",
    items: [
      "disclaimer.claims.scope",
      "disclaimer.claims.gloss",
      "disclaimer.claims.evidence",
      "disclaimer.claims.final",
      "disclaimer.claims.order",
      "disclaimer.claims.missed",
      "disclaimer.claims.spelling",
      "disclaimer.claims.modern",
      "disclaimer.claims.verses",
      "disclaimer.claims.verses_en",
      "disclaimer.claims.lookup",
    ],
  },
  {
    title: "disclaimer.markers.title",
    items: [
      "disclaimer.markers.proven",
      "disclaimer.markers.flagged",
      "disclaimer.markers.out_of_scope",
      "disclaimer.markers.cap",
      "disclaimer.markers.box",
    ],
  },
];

/**
 * Where the pages of the volume come from, as the Page files and the index state them: the scans, the edition text with its licence
 * and its citation over all the pages, which pages a person compared with the scan, and which have no text.
 */
/** The citation of the edition over the pages of the volume, in the form of the edition: "..., 2017, pp. 62-640". */
function citationOf(text: { stem: string; from: number; to: number }): string {
  return `${text.stem}, pp. ${text.from}-${text.to}`;
}

function PageProvenance({ page, pages }: { page: PageSummary; pages: VolumeEntry[] }) {
  const t = useT();
  const { source, transcription } = page;
  const facts = volumeFacts(pages);
  const text = facts.citation;
  return (
    <ul className="plain-list doc-list">
      <li>
        {t("disclaimer.data.image", {
          manuscript: source.manuscript,
          n: facts.total,
          holder: source.holder,
          rights: source.rights,
          retrieved: source.retrieved_on,
        })}
        <a className="doc-link" href={source.url} rel="noreferrer">
          {source.url}
        </a>
      </li>
      {text ? (
        <li>
          {t("disclaimer.data.text", { licence: text.licence })}
          <span className="doc-citation">
            <span className="doc-label">{t("disclaimer.data.citation_label")}</span>
            <cite>{citationOf(text)}</cite>
            <a href={text.url} rel="noreferrer">
              {text.url}
            </a>
          </span>
          <span className="doc-citation t-detail">{t("disclaimer.data.citation_pages")}</span>
        </li>
      ) : null}
      <li>{t("disclaimer.data.produced", { date: transcription.produced_on, producer: transcription.produced_by })}</li>
      {facts.checked.length > 0 ? (
        <li>
          {t("disclaimer.pages.checked", { pages: pageRuns(facts.checked), n: facts.checked.length })} {t("viewer.status.checked")}
        </li>
      ) : null}
      {facts.unchecked.length > 0 ? (
        <li>
          {t("disclaimer.pages.unchecked", { pages: pageRuns(facts.unchecked), n: facts.unchecked.length })} {t("viewer.status.unchecked")}
        </li>
      ) : null}
      {facts.noText.length > 0 ? <li>{t("disclaimer.pages.no_text", { pages: pageRuns(facts.noText), n: facts.noText.length })}</li> : null}
    </ul>
  );
}

function ItemList({ items }: { items: MessageKey[] }) {
  const t = useT();
  return (
    <ul className="plain-list doc-list">
      {items.map((key) => (
        <li key={key}>{key === "disclaimer.unvalidated.thresholds" ? t(key, THRESHOLDS) : t(key)}</li>
      ))}
    </ul>
  );
}

export default function Disclaimer() {
  const t = useT();
  const lang = useLang();
  const index = useManuscriptIndex();
  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home"), to: `/${lang}` }, { label: t("nav.disclaimer") }]} />
      <h1>{t("nav.disclaimer")}</h1>
      {SECTIONS.map((section) => (
        <DocSection key={section.title} title={t(section.title)}>
          {section.title === "disclaimer.data.title" ? (
            index.kind === "loading" ? (
              <SkeletonRows rows={3} />
            ) : index.kind === "ok" ? (
              <PageProvenance page={index.page} pages={index.pages} />
            ) : (
              <p className="notice notice-warn">{t("disclaimer.data.page_unavailable")}</p>
            )
          ) : null}
          <ItemList items={section.items} />
        </DocSection>
      ))}
    </>
  );
}
