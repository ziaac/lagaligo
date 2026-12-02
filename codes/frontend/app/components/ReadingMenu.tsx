import { useEffect, useId, useRef, type KeyboardEvent } from "react";
import { Link } from "react-router";
import { EdLatin } from "~/components/EdLatin";
import { InfoTip } from "~/components/InfoTip";
import { SoundControl } from "~/components/SoundControl";
import { SoundingText } from "~/components/SoundingText";
import { SelectionSkeleton, WordResult, useSelectionDecode } from "~/components/SelectionResult";
import { TierIcon } from "~/components/TierIcon";
import { VerseBox, VerseLine } from "~/components/VerseBox";
import { useLang, useT } from "~/i18n/context";
import {
  extendSelection,
  isMark,
  selectionFeedbackHref,
  readerHref,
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

/** A short reason ("derived from the edition, not checked") as a sentence for a tooltip. */
function sentence(text: string): string {
  return text ? `${text.charAt(0).toUpperCase()}${text.slice(1)}.` : text;
}
const FOCUSABLE = "a[href], button:not([disabled]), [tabindex]:not([tabindex='-1'])";
/** What answers its own click. A click on one of these never closes the menu, a click on empty space does. */
const OWN_CLICK = "button, a[href], input, select, textarea, label, summary, [role='button'], [role='radio']";

/**
 * The menu of a word, a phrase, or a line: the derived Lontara, the Latin of the edition, and the possible readings,
 * each with its own label, and the actions. Explanations sit in the tooltips: the marker of a word on the tier icon of its
 * Lontara, the order of the readings in the (i) of their label, the note about the sound on the speaker button. A side panel on wide screens, a sheet at the bottom on narrow ones.
 * Focus stays inside while it is open, and Escape closes it. The menu does not block the page behind it: the wheel, the touch
 * and a drag move the manuscript while the menu is open, and a click on empty space closes the menu.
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
  const reader = readerHref(lang, words);
  // The words with Lontara text, in the order of the line: what the play button of the menu sounds. A whole line plays every word.
  const playable = words.filter((w) => w.lontara).map((w) => ({ group: w.id, text: w.lontara ?? "" }));

  // The focus goes into the menu when it opens, and again when another word is shown while the focus is out on the page (the
  // page behind is not blocked, so a click on another word leaves the focus on that word, and Escape would not reach the menu).
  useEffect(() => {
    if (!panel.current?.contains(document.activeElement)) panel.current?.querySelector<HTMLElement>(".menu-close")?.focus();
  }, [selection]);
  // The wheel over the menu moves the menu and nothing behind it. At the end of the menu a browser may pass the wheel to the page
  // (Firefox does), so the wheel is stopped there.
  useEffect(() => {
    const element = panel.current;
    if (!element) return;
    const onWheel = (event: WheelEvent) => {
      const atTop = element.scrollTop <= 0;
      const atBottom = element.scrollTop + element.clientHeight >= element.scrollHeight - 1;
      if ((event.deltaY < 0 && atTop) || (event.deltaY > 0 && atBottom)) event.preventDefault();
    };
    element.addEventListener("wheel", onWheel, { passive: false });
    return () => element.removeEventListener("wheel", onWheel);
  }, []);
  // The backdrop only dims the page and lets every gesture through, so the click outside is caught here. A click on a control
  // (a word, a line number, a button) is that control's own business, so that a click on another word shows that word.
  useEffect(() => {
    const onDocumentClick = (event: MouseEvent) => {
      const target = event.target;
      if (!(target instanceof Element) || panel.current?.contains(target) || target.closest(OWN_CLICK)) return;
      onClose();
    };
    document.addEventListener("click", onDocumentClick);
    return () => document.removeEventListener("click", onDocumentClick);
  }, [onClose]);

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
    <div className="menu-backdrop is-passive">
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

        {playable.length > 0 ? (
          <div className="menu-sound">
            <SoundControl id={`selection:${words.map((w) => w.id).join("+")}`} parts={playable} />
          </div>
        ) : null}
        {words.length > 1 ? (
          <section className="menu-line" aria-label={t("viewer.menu.together")}>
            <span className="menu-line-words">
              {words
                .filter((w) => w.lontara)
                .map((w) => (
                  <SoundingText key={w.id} group={w.id} text={w.lontara ?? ""} large />
                ))}
            </span>
            <span className="latin-chip">{[...new Set(words.map((w) => w.edition_latin).filter(Boolean))].join(" ")}</span>
          </section>
        ) : null}

        {isWholeLine ? <VerseBox pageId={page.page_id} lineNumber={line.number} /> : null}
        {words.map((word) => {
          const decoded = state.kind === "ok" ? state.words.find((d) => d.input === word.reading?.decoded_text) : undefined;
          return (
          <section key={word.id} className="menu-word">
            {words.length > 1 ? <h3 className="menu-word-title">{t("viewer.menu.word", { n: line.words.indexOf(word) + 1 })}</h3> : null}
            <dl className="menu-facts">
              <dt className="field-label">
                {isMark(word) ? t("viewer.menu.mark") : t(`viewer.menu.lontara.${page.transcription.status}`)}
                {word.reading ? <TierIcon tier={word.reading.marker_tier} note={sentence(t(`viewer.reason.${word.reading.marker_reason}`))} /> : null}
              </dt>
              <dd>{word.lontara ? <SoundingText group={word.id} text={word.lontara} large /> : <span className="muted">{t("viewer.reason.not_transcribed")}</span>}</dd>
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
              <dt className="field-label">
                {t("viewer.menu.engine")}
                {decoded && !decoded.reason ? <InfoTip text={t(decoded.order_is_fixed_rule_only ? "decode.order.fixed" : "decode.order.evidence")} /> : null}
              </dt>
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
                {state.kind === "ok" ? <WordResult word={word} decoded={decoded} /> : null}
              </dd>
            </dl>
          </section>
          );
        })}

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
          {reader ? <Link to={reader}>{t("viewer.menu.reader")}</Link> : null}
          <Link to={selectionFeedbackHref(lang, page, selection)}>{t("viewer.menu.feedback")}</Link>
          <Link to={selectionFeedbackHref(lang, page, selection, "line_reading")}>{t("viewer.menu.report")}</Link>
        </nav>
      </div>
    </div>
  );
}
