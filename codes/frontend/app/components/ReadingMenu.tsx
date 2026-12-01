import { useEffect, useId, useRef, type KeyboardEvent } from "react";
import { Link } from "react-router";
import { EdLatin } from "~/components/EdLatin";
import { LontaraText } from "~/components/LontaraText";
import { SelectionSkeleton, WordResult, useSelectionDecode } from "~/components/SelectionResult";
import { TierBadge } from "~/components/TierBadge";
import { VerseBox, VerseLine } from "~/components/VerseBox";
import { useLang, useT } from "~/i18n/context";
import {
  extendSelection,
  isMark,
  selectionFeedbackHref,
  translatorHref,
  wholeLine,
  type Selection,
  type ViewerPage,
} from "~/lib/viewer";

type Props = {
  page: ViewerPage;
  selection: Selection;
  onChange: (selection: Selection) => void;
  onClose: () => void;
};

const FOCUSABLE = "a[href], button:not([disabled]), [tabindex]:not([tabindex='-1'])";

/**
 * The menu of a word, a phrase, or a line: the derived Lontara, the Latin of the edition, and the Engine readings,
 * each with its own label, and the actions. A side panel on wide screens, a sheet at the bottom on narrow ones.
 * Focus stays inside while it is open, and Escape closes it.
 */
export function ReadingMenu({ page, selection, onChange, onClose }: Props) {
  const t = useT();
  const lang = useLang();
  const titleId = useId();
  const panel = useRef<HTMLDivElement>(null);
  const { state, retry } = useSelectionDecode(selection.words);
  const { line, words } = selection;
  const positions = words.map((w) => line.words.indexOf(w) + 1);
  const isWholeLine = words.length === line.words.length && line.words.length > 1;
  const title = isWholeLine
    ? t("viewer.menu.title.line", { line: line.number })
    : words.length === 1
      ? t("viewer.menu.title.word", { line: line.number, n: positions[0] })
      : t("viewer.menu.title.words", { line: line.number, from: Math.min(...positions), to: Math.max(...positions) });
  const previous = extendSelection(selection, "previous");
  const next = extendSelection(selection, "next");
  const translator = translatorHref(lang, words);

  useEffect(() => {
    panel.current?.querySelector<HTMLElement>(".menu-close")?.focus();
  }, []);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
      return;
    }
    if (event.key !== "Tab" || !panel.current) return;
    const items = [...panel.current.querySelectorAll<HTMLElement>(FOCUSABLE)];
    if (items.length === 0) return;
    const first = items[0];
    const last = items[items.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };

  return (
    <div className="menu-backdrop" onClick={onClose}>
      <div
        ref={panel}
        className="reading-menu"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        onKeyDown={onKeyDown}
        onClick={(event) => event.stopPropagation()}
      >
        <header className="menu-head">
          <h2 id={titleId}>{title}</h2>
          <button type="button" className="menu-close link-button" onClick={onClose}>
            {t("viewer.menu.close")}
          </button>
        </header>

        {words.length > 1 ? (
          <section className="menu-line" aria-label={t("viewer.menu.together")}>
            <LontaraText text={words.map((w) => w.lontara ?? "").filter(Boolean).join(" ")} large />
            <span className="latin-chip">{[...new Set(words.map((w) => w.edition_latin).filter(Boolean))].join(" ")}</span>
          </section>
        ) : null}

        {isWholeLine ? <VerseBox pageId={page.page_id} lineNumber={line.number} /> : null}
        {words.map((word) => (
          <section key={word.id} className="menu-word">
            {words.length > 1 ? <h3 className="menu-word-title">{t("viewer.menu.word", { n: line.words.indexOf(word) + 1 })}</h3> : null}
            {word.reading ? (
              <p className="menu-marker">
                <TierBadge tier={word.reading.marker_tier} />
                <span className="muted">{t(`viewer.reason.${word.reading.marker_reason}`)}</span>
              </p>
            ) : null}
            <dl className="menu-facts">
              <dt className="field-label">{isMark(word) ? t("viewer.menu.mark") : t(`viewer.menu.lontara.${page.transcription.status}`)}</dt>
              <dd>{word.lontara ? <LontaraText text={word.lontara} large /> : <span className="muted">{t("viewer.reason.not_transcribed")}</span>}</dd>
              {word.edition_latin ? (
                <>
                  <dt className="field-label">{t("viewer.menu.edition")}</dt>
                  <dd>
                    <EdLatin word={word} />
                  </dd>
                </>
              ) : null}
              {word.note ? (
                <>
                  <dt className="field-label">{t("viewer.menu.note")}</dt>
                  <dd lang="en">{word.note}</dd>
                </>
              ) : null}
              <dt className="field-label">{t("viewer.menu.engine")}</dt>
              <dd>
                {state.kind === "loading" ? <SelectionSkeleton /> : null}
                {state.kind === "error" ? (
                  <div className="notice notice-oos" role="alert">
                    <p className="notice-text">{t("viewer.result.error", { code: state.code })}</p>
                    <button type="button" className="link-button" onClick={retry}>
                      {t("viewer.result.retry")}
                    </button>
                  </div>
                ) : null}
                {state.kind === "ok" ? <WordResult word={word} decoded={state.words.find((d) => d.input === word.reading?.decoded_text)} /> : null}
              </dd>
            </dl>
          </section>
        ))}

        {!isWholeLine ? <VerseLine pageId={page.page_id} lineNumber={line.number} /> : null}
        <nav className="menu-actions" aria-label={t("viewer.menu.actions")}>
          {previous ? (
            <button type="button" className="link-button" onClick={() => onChange(previous)}>
              {t("viewer.menu.previous")}
            </button>
          ) : null}
          {next ? (
            <button type="button" className="link-button" onClick={() => onChange(next)}>
              {t("viewer.menu.next")}
            </button>
          ) : null}
          {!isWholeLine && line.words.length > 1 ? (
            <button type="button" className="link-button" onClick={() => onChange(wholeLine(line))}>
              {t("viewer.menu.whole_line")}
            </button>
          ) : null}
          {translator ? <Link to={translator}>{t("viewer.menu.translator")}</Link> : null}
          <Link to={selectionFeedbackHref(lang, page, selection)}>{t("viewer.menu.feedback")}</Link>
          <Link to={selectionFeedbackHref(lang, page, selection, "line_reading")}>{t("viewer.menu.report")}</Link>
        </nav>
      </div>
    </div>
  );
}
