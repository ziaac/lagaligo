import { useCallback, useEffect, useMemo, useState, type KeyboardEvent } from "react";
import { useSearchParams } from "react-router";
import { Breadcrumbs } from "~/components/Breadcrumbs";
import { ListView, PageViewer } from "~/components/PageViewer";
import { ReadingMenu } from "~/components/ReadingMenu";
import { TextToggle } from "~/components/TextToggle";
import { ViewerLegend } from "~/components/ViewerLegend";
import { wordDomId } from "~/components/WordButton";
import { useLang, useT } from "~/i18n/context";
import { t as translate } from "~/i18n";
import { useManuscriptIndex } from "~/lib/manuscript";
import {
  ZOOM_LEVELS,
  countMarkers,
  neighbour,
  parseSelection,
  readShowText,
  selectionParam,
  writeShowText,
  wordsInOrder,
  type PageAnswer,
  type Selection,
  type ViewerLine,
  type ViewerWord,
} from "~/lib/viewer";
import type { Route } from "./+types/manuscript";

export function meta({ params }: Route.MetaArgs) {
  const lang = params.lang === "id" ? "id" : "en";
  return [{ title: `${translate(lang, "viewer.title")} | ${translate(lang, "site.name")}` }];
}

type PageState = { kind: "loading" } | { kind: "ok"; answer: PageAnswer } | { kind: "unavailable"; code: string };

/** Reads the page with the marker of every word. The tiers are used as received. */
function usePageAnswer(pageId: string | undefined, indexCode: string | undefined): PageState {
  const [state, setState] = useState<PageState>({ kind: "loading" });
  useEffect(() => {
    if (indexCode) {
      setState({ kind: "unavailable", code: indexCode });
      return;
    }
    if (!pageId) return;
    const controller = new AbortController();
    fetch(`/api/manuscript/pages/${encodeURIComponent(pageId)}`, { signal: controller.signal, headers: { accept: "application/json" } })
      .then(async (response) => {
        const body = (await response.json()) as PageAnswer & { error?: { code?: string } };
        if (response.ok && body.page?.lines) setState({ kind: "ok", answer: body });
        else setState({ kind: "unavailable", code: body.error?.code ?? `http_${response.status}` });
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        console.error("the manuscript page could not be read", error);
        setState({ kind: "unavailable", code: "backend_unreachable" });
      });
    return () => controller.abort();
  }, [pageId, indexCode]);
  return state;
}

const NARROW = "(max-width: 600px)";

export default function Manuscript() {
  const t = useT();
  const lang = useLang();
  const index = useManuscriptIndex();
  const pageState = usePageAnswer(index.kind === "ok" ? index.page.page_id : undefined, index.kind === "unavailable" ? index.code : undefined);
  const [params, setParams] = useSearchParams();
  const [view, setView] = useState<"image" | "list">("image");
  const [zoomIndex, setZoomIndex] = useState(0);
  // The derived text is hidden at first, so the original hand is seen. The choice is remembered for the session.
  const [showText, setShowText] = useState(false);
  const [imageFailed, setImageFailed] = useState(false);
  const [activeId, setActiveId] = useState<string | undefined>(undefined);

  // On a narrow screen the boxes are smaller than a finger, so the list view is the default there.
  useEffect(() => {
    if (window.matchMedia(NARROW).matches) setView("list");
    setShowText(readShowText(window.sessionStorage));
  }, []);

  const toggleText = useCallback(() => {
    setShowText((shown) => {
      writeShowText(window.sessionStorage, !shown);
      return !shown;
    });
  }, []);

  const answer = pageState.kind === "ok" ? pageState.answer : undefined;
  const page = answer?.page;
  const selection = useMemo(() => (page ? parseSelection(params.get("sel"), page) : undefined), [page, params]);
  const counts = useMemo(() => (page ? countMarkers(page) : undefined), [page]);

  useEffect(() => {
    if (!answer || !counts) return;
    const sent = answer.marker_counts;
    if (sent.proven !== counts.proven || sent.flagged !== counts.flagged || sent.out_of_scope !== counts.out_of_scope || sent.marks !== counts.marks) {
      console.error("marker counts of the backend differ from the listed words", sent, counts);
    }
  }, [answer, counts]);

  useEffect(() => {
    if (page && !activeId) setActiveId(wordsInOrder(page)[0]?.word.id);
  }, [page, activeId]);

  const currentView = imageFailed ? "list" : view;

  const focusWord = useCallback(
    (id: string) => {
      setActiveId(id);
      requestAnimationFrame(() => document.getElementById(wordDomId(currentView === "image" ? "box" : "list", id))?.focus());
    },
    [currentView],
  );

  const select = useCallback(
    (next: Selection | undefined) => {
      const nextParams = new URLSearchParams(params);
      if (next) nextParams.set("sel", selectionParam(next));
      else nextParams.delete("sel");
      setParams(nextParams, { replace: true, preventScrollReset: true });
    },
    [params, setParams],
  );

  const onOpen = useCallback(
    (word: ViewerWord) => {
      if (!page) return;
      const line = page.lines.find((l) => l.words.includes(word));
      if (!line) return;
      setActiveId(word.id);
      select({ line, words: [word] });
    },
    [page, select],
  );

  const onSelectLine = useCallback(
    (line: ViewerLine) => {
      if (line.words[0]) setActiveId(line.words[0].id);
      select({ line, words: line.words });
    },
    [select],
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLButtonElement>, word: ViewerWord) => {
      if (!page) return;
      if (event.key === "ArrowLeft" || event.key === "ArrowRight" || event.key === "ArrowUp" || event.key === "ArrowDown") {
        const target = neighbour(page, word.id, event.key);
        event.preventDefault();
        if (target) focusWord(target);
      }
    },
    [page, focusWord],
  );

  const closeMenu = useCallback(() => {
    const back = activeId;
    select(undefined);
    if (back) focusWord(back);
  }, [activeId, select, focusWord]);

  const zoom = ZOOM_LEVELS[zoomIndex];
  const viewProps = page
    ? { page, showText, selectedIds: selection?.words.map((w) => w.id) ?? [], activeId, onOpen, onSelectLine, onKeyDown }
    : undefined;

  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home"), to: `/${lang}` }, { label: t("viewer.title") }]} />
      <h1>{t("viewer.title")}</h1>
      {pageState.kind === "loading" ? (
        <div className="ms-skeleton" aria-hidden="true">
          <span className="skeleton-bar skeleton-strip" />
          <span className="skeleton-bar ms-skeleton-page" />
        </div>
      ) : null}
      {pageState.kind === "unavailable" ? (
        <p className="notice notice-warn" role="alert">
          {t("viewer.unavailable", { code: pageState.code })}
        </p>
      ) : null}
      {answer && counts && viewProps ? (
        <>
          <div className="viewer-toolbar">
            <div className="mode-switch" role="radiogroup" aria-label={t("viewer.view.label")}>
              {(["image", "list"] as const).map((v) => (
                <button
                  key={v}
                  type="button"
                  role="radio"
                  aria-checked={currentView === v}
                  disabled={v === "image" && imageFailed}
                  className={currentView === v ? "mode-option is-current" : "mode-option"}
                  onClick={() => setView(v)}
                >
                  {t(`viewer.view.${v}`)}
                </button>
              ))}
            </div>
            {currentView === "image" ? (
              <div className="zoom-controls" role="group" aria-label={t("viewer.zoom.label")}>
                <button type="button" className="mode-option" disabled={zoomIndex === 0} onClick={() => setZoomIndex((i) => Math.max(0, i - 1))}>
                  {t("viewer.zoom.out")}
                </button>
                <span className="zoom-level" aria-live="polite">
                  {t("viewer.zoom.level", { n: zoom })}
                </span>
                <button
                  type="button"
                  className="mode-option"
                  disabled={zoomIndex === ZOOM_LEVELS.length - 1}
                  onClick={() => setZoomIndex((i) => Math.min(ZOOM_LEVELS.length - 1, i + 1))}
                >
                  {t("viewer.zoom.in")}
                </button>
              </div>
            ) : null}
            {currentView === "image" ? (
              <TextToggle shown={showText} onToggle={toggleText} />
            ) : null}
          </div>
          <ViewerLegend counts={counts} />
          {imageFailed ? (
            <p className="notice notice-warn" role="alert">
              {t("viewer.image.failed")}
            </p>
          ) : null}
          {currentView === "image" ? (
            <PageViewer {...viewProps} imageUrl={answer.image_url} zoom={zoom} onImageError={() => setImageFailed(true)} />
          ) : (
            <ListView {...viewProps} />
          )}
          {selection && page ? <ReadingMenu page={page} selection={selection} onChange={(s) => select(s)} onClose={closeMenu} /> : null}
        </>
      ) : null}
    </>
  );
}
