import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent } from "react";
import { WordButton } from "~/components/WordButton";
import { useLang, useT } from "~/i18n/context";
import { useDragPan } from "~/lib/use-drag-pan";
import { boxStyle, orderedLines, type ViewerLine, type ViewerPage, type ViewerWord } from "~/lib/viewer";

export type ViewProps = {
  page: ViewerPage;
  showText: boolean;
  selectedIds: string[];
  activeId: string | undefined;
  onOpen: (word: ViewerWord) => void;
  onSelectLine: (line: ViewerLine) => void;
  onKeyDown: (event: KeyboardEvent<HTMLButtonElement>, word: ViewerWord) => void;
};

/**
 * The page image with every word placed on its box. Positions are percentages of the image, so the layer scales with
 * the zoom without a script. The frame scrolls inside itself, so the page never scrolls sideways.
 */
export function PageViewer({ page, imageUrl, zoom, onImageError, ...view }: ViewProps & { imageUrl: string; zoom: number; onImageError: () => void }) {
  const t = useT();
  const lang = useLang();
  const [loaded, setLoaded] = useState(false);
  const canvas = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLDivElement>(null);
  useDragPan(frame);
  // Fit every shown text into its box: measure it once the font is loaded and shrink it where it is wider. The size is
  // in units of the canvas width, so the same factor holds at every zoom level.
  useEffect(() => {
    if (!view.showText || !canvas.current) return;
    let cancelled = false;
    const root = canvas.current;
    const fit = () => {
      if (cancelled) return;
      for (const text of root.querySelectorAll<HTMLElement>(".word-box .word-text")) {
        text.style.setProperty("--fit", "1");
        const box = text.parentElement;
        if (!box) continue;
        const room = box.clientWidth - 2;
        const width = text.getBoundingClientRect().width;
        if (width > room && width > 0) text.style.setProperty("--fit", (room / width).toFixed(3));
      }
    };
    const fonts = typeof document !== "undefined" && "fonts" in document ? document.fonts.ready : Promise.resolve();
    fonts.then(() => requestAnimationFrame(fit)).catch((error: unknown) => console.error("the text could not be fitted", error));
    return () => {
      cancelled = true;
    };
  }, [view.showText, page]);
  const canvasStyle = { width: `${zoom}%`, aspectRatio: `${page.image.width} / ${page.image.height}` } as CSSProperties;
  return (
    <div ref={frame} className="ms-frame" role="group" tabIndex={0} aria-label={t("viewer.image.label")}>
      <div ref={canvas} className={["ms-canvas", loaded ? "" : "is-loading", view.showText ? "text-shown" : "text-hidden"].filter(Boolean).join(" ")} style={canvasStyle}>
        <img
          className="ms-image"
          src={imageUrl}
          alt={page.image.alt[lang]}
          width={page.image.width}
          height={page.image.height}
          decoding="async"
          draggable={false}
          onLoad={() => setLoaded(true)}
          onError={() => {
            console.error("the page image could not be loaded", imageUrl);
            onImageError();
          }}
        />
        {orderedLines(page).map((line) => (
          <div key={line.id} className="ms-line">
            <button
              type="button"
              className="line-button"
              tabIndex={-1}
              style={{ left: `${(line.box[0] / page.image.width) * 100}%`, top: `${((line.box[1] + line.box[3] / 2) / page.image.height) * 100}%` }}
              aria-label={t("viewer.line.select", { line: line.number })}
              onClick={() => view.onSelectLine(line)}
            >
              {line.number}
            </button>
            {line.words.map((word, index) => (
              <WordButton
                key={word.id}
                word={word}
                line={line}
                index={index}
                variant="box"
                style={boxStyle(word.box, page, word.lontara) as CSSProperties}
                showText={view.showText}
                focusable={view.activeId === word.id}
                selected={view.selectedIds.includes(word.id)}
                onOpen={view.onOpen}
                onKeyDown={view.onKeyDown}
              />
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}

/** The same lines and words as a list with large targets, for touch screens and small zoom levels. Same menu. */
export function ListView(view: ViewProps) {
  const t = useT();
  return (
    <ol className="ms-list" aria-label={t("viewer.list.label")}>
      {orderedLines(view.page).map((line) => (
        <li key={line.id} className="ms-list-line">
          <button type="button" className="line-button list-line-button" onClick={() => view.onSelectLine(line)} aria-label={t("viewer.line.select", { line: line.number })}>
            {line.number}
          </button>
          <div className="ms-list-words">
            {line.words.map((word, index) => (
              <WordButton
                key={word.id}
                word={word}
                line={line}
                index={index}
                variant="list"
                showText
                focusable={view.activeId === word.id}
                selected={view.selectedIds.includes(word.id)}
                onOpen={view.onOpen}
                onKeyDown={view.onKeyDown}
              />
            ))}
          </div>
        </li>
      ))}
    </ol>
  );
}
